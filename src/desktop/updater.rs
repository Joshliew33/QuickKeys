use super::*;
use std::{
    cell::RefCell,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const UPDATE_MSG: u32 = WM_APP + 7;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RELEASES_API: &str = "https://api.github.com/repos/Joshliew33/QuickKeys/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/Joshliew33/QuickKeys/releases";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag: String,
    pub exe_url: String,
    pub sha_url: String,
}

#[derive(Debug, Clone)]
pub enum UpdateEvent {
    UpToDate(String, bool),
    Available(ReleaseInfo, bool),
    CheckFailed(String, bool),
    ReadyToApply(PathBuf, String, String),
    InstallFailed(String),
}

static QUEUE: Mutex<Vec<UpdateEvent>> = Mutex::new(Vec::new());

thread_local! {
    static LATEST: RefCell<Option<ReleaseInfo>> = const { RefCell::new(None) };
    static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn system_powershell() -> Result<PathBuf, String> {
    unsafe {
        let mut buf = [0u16; 512];
        let len = GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) as usize;
        if len == 0 || len >= buf.len() {
            return Err("Unable to locate System32 directory".to_owned());
        }
        let sys32 = PathBuf::from(String::from_utf16_lossy(&buf[..len]));
        let ps = sys32
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");
        if ps.is_file() {
            Ok(ps)
        } else {
            Err("Windows PowerShell not found in System32".to_owned())
        }
    }
}

fn push_event(owner: HWND, ev: UpdateEvent) {
    if let Ok(mut q) = QUEUE.lock() {
        q.push(ev);
    }
    unsafe {
        PostMessageW(owner, UPDATE_MSG, 0, 0);
    }
}

pub fn drain_events() -> Vec<UpdateEvent> {
    QUEUE
        .lock()
        .map(|mut q| std::mem::take(&mut *q))
        .unwrap_or_default()
}

pub fn cached_release() -> Option<ReleaseInfo> {
    LATEST.with(|c| c.borrow().clone())
}

pub fn set_cached_release(info: Option<ReleaseInfo>) {
    LATEST.with(|c| *c.borrow_mut() = info);
}

pub fn set_busy(v: bool) {
    BUSY.set(v);
}

pub fn is_busy() -> bool {
    BUSY.get()
}

pub fn parse_semver(tag: &str) -> Option<(u32, u32, u32)> {
    let clean = tag.trim().trim_start_matches(['v', 'V']);
    let core = clean.split('-').next().unwrap_or(clean);
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().unwrap_or("0").parse().ok()?;
    let patch = parts.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(latest_tag: &str, current: &str) -> bool {
    match (parse_semver(latest_tag), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

pub fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_trusted_release_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if rest.is_empty()
        || rest.chars().any(|c| {
            c.is_control()
                || c.is_whitespace()
                || matches!(c, '\'' | '"' | '`' | ';' | '\\' | '#')
        })
    {
        return false;
    }
    let Some(slash) = rest.find('/') else {
        return false;
    };
    let host = rest[..slash].to_ascii_lowercase();
    let path_and_query = &rest[slash..];
    let path_only = path_and_query
        .split('?')
        .next()
        .unwrap_or(path_and_query);
    if host.contains('@') || host.contains(':') {
        return false;
    }
    let path_low = path_only.to_ascii_lowercase();
    if path_low.contains("..")
        || path_low.contains("%2e")
        || path_low.contains("%2f")
        || path_low.contains("%5c")
    {
        return false;
    }
    match host.as_str() {
        "github.com" => {
            path_only.starts_with("/Joshliew33/QuickKeys/releases/download/")
                && path_only.len() > "/Joshliew33/QuickKeys/releases/download/".len()
        }
        "objects.githubusercontent.com" | "release-assets.githubusercontent.com" => {
            path_only.len() > 1
        }
        _ => false,
    }
}

pub fn check_async(owner: HWND, silent: bool) {
    if BUSY.replace(true) {
        return;
    }
    let owner_addr = owner as usize;
    std::thread::spawn(move || {
        let ps = match system_powershell() {
            Ok(p) => p,
            Err(e) => {
                push_event(owner_addr as HWND, UpdateEvent::CheckFailed(e, silent));
                return;
            }
        };
        const SCRIPT: &str = "\
            $ErrorActionPreference='Stop'; \
            [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
            $h=@{'User-Agent'=$env:QK_UA;'Accept'='application/vnd.github+json'}; \
            $r=Invoke-RestMethod -Uri $env:QK_API -Headers $h -TimeoutSec 15; \
            $exe=($r.assets | Where-Object { $_.name -eq 'QuickKeys.exe' } | Select-Object -First 1).browser_download_url; \
            $sha=($r.assets | Where-Object { $_.name -eq 'SHA256SUMS.txt' } | Select-Object -First 1).browser_download_url; \
            Write-Output \"$($r.tag_name)`t$exe`t$sha\"";
        let result = Command::new(&ps)
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .env("QK_API", RELEASES_API)
            .env("QK_UA", format!("QuickKeys/{VERSION}"))
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let ev = match result {
            Ok(out) if out.status.success() => {
                let line = String::from_utf8_lossy(&out.stdout).trim().to_owned();
                let mut parts = line.split('\t');
                let tag = parts.next().unwrap_or("").trim().to_owned();
                let exe_url = parts.next().unwrap_or("").trim().to_owned();
                let sha_url = parts.next().unwrap_or("").trim().to_owned();
                if tag.is_empty() {
                    UpdateEvent::CheckFailed(
                        crate::lang::tr("无法解析版本信息").to_owned(),
                        silent,
                    )
                } else if is_newer(&tag, VERSION) {
                    if !is_trusted_release_url(&exe_url) || !is_trusted_release_url(&sha_url) {
                        UpdateEvent::CheckFailed(
                            crate::lang::tr("发布文件地址或校验文件未通过安全校验").to_owned(),
                            silent,
                        )
                    } else {
                        UpdateEvent::Available(
                            ReleaseInfo {
                                tag,
                                exe_url,
                                sha_url,
                            },
                            silent,
                        )
                    }
                } else {
                    UpdateEvent::UpToDate(tag, silent)
                }
            }
            Ok(out) => {
                let err = String::from_utf8_lossy(&out.stderr);
                let msg = err
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("Network error")
                    .chars()
                    .take(80)
                    .collect();
                UpdateEvent::CheckFailed(msg, silent)
            }
            Err(e) => UpdateEvent::CheckFailed(e.to_string(), silent),
        };
        push_event(owner_addr as HWND, ev);
    });
}

pub fn download_async(owner: HWND, info: ReleaseInfo) {
    if BUSY.replace(true) {
        return;
    }
    let owner_addr = owner as usize;
    std::thread::spawn(move || {
        let ps = match system_powershell() {
            Ok(p) => p,
            Err(e) => {
                push_event(owner_addr as HWND, UpdateEvent::InstallFailed(e));
                return;
            }
        };
        let exe_path = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                push_event(owner_addr as HWND, UpdateEvent::InstallFailed(e.to_string()));
                return;
            }
        };
        if !is_trusted_release_url(&info.exe_url) || !is_trusted_release_url(&info.sha_url) {
            push_event(
                owner_addr as HWND,
                UpdateEvent::InstallFailed(
                    crate::lang::tr("发布文件地址或校验文件未通过安全校验").to_owned(),
                ),
            );
            return;
        }
        let stage_path = exe_path.with_file_name("QuickKeys.update.exe");
        const SCRIPT: &str = "\
            $ErrorActionPreference='Stop'; \
            [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
            $dst=$env:QK_DST; \
            $h=@{'User-Agent'=$env:QK_UA}; \
            $allowed=@('github.com','objects.githubusercontent.com','release-assets.githubusercontent.com'); \
            $resp=Invoke-WebRequest -UseBasicParsing -Uri $env:QK_EXE_URL -Headers $h -OutFile $dst -PassThru -TimeoutSec 60; \
            $finalHost=$resp.BaseResponse.ResponseUri.Host.ToLowerInvariant(); \
            if ($allowed -notcontains $finalHost) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Untrusted download redirect host'; } \
            $fi=Get-Item -LiteralPath $dst; \
            if ($fi.Length -lt 65536 -or $fi.Length -gt 52428800) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Unexpected binary size'; } \
            $hdr=New-Object byte[] 2; \
            $fs=[IO.File]::OpenRead($dst); try { [void]$fs.Read($hdr,0,2) } finally { $fs.Dispose() }; \
            if ($hdr[0] -ne 0x4D -or $hdr[1] -ne 0x5A) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Invalid PE executable header'; } \
            $shaResp=Invoke-WebRequest -UseBasicParsing -Uri $env:QK_SHA_URL -Headers $h -TimeoutSec 20; \
            $shaHost=$shaResp.BaseResponse.ResponseUri.Host.ToLowerInvariant(); \
            if ($allowed -notcontains $shaHost) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Untrusted checksum redirect host'; } \
            $sums=$shaResp.Content; \
            if ($sums -is [byte[]]) { $sums=[Text.Encoding]::UTF8.GetString($sums) }; \
            $line=($sums -split \"`r?`n\" | Where-Object { $_ -match '(^|\\s)QuickKeys\\.exe$' } | Select-Object -First 1); \
            if (-not $line) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Missing SHA-256 entry for QuickKeys.exe'; } \
            $expected=($line.Trim() -split '\\s+')[0].ToLowerInvariant(); \
            if ($expected -notmatch '^[0-9a-f]{64}$') { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'Invalid SHA-256 format'; } \
            $actual=(Get-FileHash -LiteralPath $dst -Algorithm SHA256).Hash.ToLowerInvariant(); \
            if ($actual -ne $expected) { Remove-Item -Force -LiteralPath $dst -ErrorAction SilentlyContinue; throw 'SHA-256 verification failed'; } \
            Write-Output $actual";
        let result = Command::new(&ps)
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .env("QK_DST", &stage_path)
            .env("QK_EXE_URL", &info.exe_url)
            .env("QK_SHA_URL", &info.sha_url)
            .env("QK_UA", format!("QuickKeys/{VERSION}"))
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let ev = match result {
            Ok(out) if out.status.success() && stage_path.is_file() => {
                let verified_sha = String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .to_ascii_lowercase();
                if is_valid_sha256_hex(&verified_sha) {
                    UpdateEvent::ReadyToApply(stage_path, info.tag, verified_sha)
                } else {
                    let _ = std::fs::remove_file(&stage_path);
                    UpdateEvent::InstallFailed("Invalid verified SHA-256 output".to_owned())
                }
            }
            Ok(out) => {
                let _ = std::fs::remove_file(&stage_path);
                let err = String::from_utf8_lossy(&out.stderr);
                let msg = err
                    .lines()
                    .find(|l| !l.trim().is_empty())
                    .unwrap_or("Download failed")
                    .chars()
                    .take(80)
                    .collect();
                UpdateEvent::InstallFailed(msg)
            }
            Err(e) => {
                let _ = std::fs::remove_file(&stage_path);
                UpdateEvent::InstallFailed(e.to_string())
            }
        };
        push_event(owner_addr as HWND, ev);
    });
}

pub fn launch_self_replace(stage_path: &Path, expected_sha256: &str) -> Result<(), String> {
    if !is_valid_sha256_hex(expected_sha256) {
        return Err("Invalid SHA-256 digest".to_owned());
    }
    let ps = system_powershell()?;
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    if stage_path.parent() != current.parent() {
        return Err("Update staging path mismatch".to_owned());
    }
    const SCRIPT: &str = "\
        $ErrorActionPreference='SilentlyContinue'; \
        $parentId=[int]$env:QK_PID; \
        for ($i=0; $i -lt 30; $i++) { \
          if (-not (Get-Process -Id $parentId -ErrorAction SilentlyContinue)) { break } \
          Start-Sleep -Milliseconds 250; \
        } \
        $actual=(Get-FileHash -LiteralPath $env:QK_STG -Algorithm SHA256).Hash.ToLowerInvariant(); \
        if ($actual -ne $env:QK_SHA) { \
          Remove-Item -Force -LiteralPath $env:QK_STG -ErrorAction SilentlyContinue; \
          exit 2; \
        } \
        for ($i=0; $i -lt 20; $i++) { \
          try { \
            Move-Item -LiteralPath $env:QK_STG -Destination $env:QK_CUR -Force -ErrorAction Stop; \
            Start-Process -FilePath $env:QK_CUR; \
            exit 0; \
          } catch { \
            Start-Sleep -Milliseconds 300; \
          } \
        } \
        exit 1";
    Command::new(&ps)
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("QK_CUR", &current)
        .env("QK_STG", stage_path)
        .env("QK_SHA", expected_sha256)
        .env("QK_PID", std::process::id().to_string())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_compare() {
        assert!(is_newer("v1.0.1", "1.0.0"));
        assert!(is_newer("v1.10.0", "1.2.9"));
        assert!(!is_newer("v1.0.0", "1.0.0"));
        assert!(!is_newer("v0.9.9", "1.0.0"));
    }

    #[test]
    fn trusted_release_urls() {
        assert!(is_trusted_release_url(
            "https://github.com/Joshliew33/QuickKeys/releases/download/v1.0.0/QuickKeys.exe"
        ));
        assert!(is_trusted_release_url(
            "https://objects.githubusercontent.com/github-production-release-asset-2e65be/QuickKeys.exe"
        ));
        assert!(is_trusted_release_url(
            "https://release-assets.githubusercontent.com/github-production-release-asset/QuickKeys.exe?sig=abc"
        ));
        assert!(!is_trusted_release_url(
            "http://github.com/Joshliew33/QuickKeys/releases/download/v1.0.0/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com/other/repo/releases/download/v1.0.0/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com/Joshliew33/QuickKeys/releases/download/../../../other/repo/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com/Joshliew33/QuickKeys/releases/download/%2e%2e/evil.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com:443/Joshliew33/QuickKeys/releases/download/v1.0.0/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://evil.example.com/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(
            "https://github.com@evil.example.com/Joshliew33/QuickKeys/releases/download/v1/QuickKeys.exe"
        ));
        assert!(!is_trusted_release_url(""));
    }

    #[test]
    fn sha256_hex_validation() {
        assert!(is_valid_sha256_hex(
            "649295d9354097a050177ff59da339471e0c4d12f43409dc23b91a2a60d8afa3"
        ));
        assert!(!is_valid_sha256_hex("649295d9"));
        assert!(!is_valid_sha256_hex(
            "649295D9354097A050177FF59DA339471E0C4D12F43409DC23B91A2A60D8AFA3"
        ));
        assert!(!is_valid_sha256_hex(
            "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"
        ));
    }
}
