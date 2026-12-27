use super::*;
use std::{
    cell::RefCell,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};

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
    UpToDate(String),
    Available(ReleaseInfo),
    CheckFailed(String),
    ReadyToApply(PathBuf, String),
    InstallFailed(String),
}

static QUEUE: Mutex<Vec<UpdateEvent>> = Mutex::new(Vec::new());

thread_local! {
    static LATEST: RefCell<Option<ReleaseInfo>> = const { RefCell::new(None) };
    static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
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

pub fn check_async(owner: HWND) {
    if BUSY.replace(true) {
        return;
    }
    let owner_addr = owner as usize;
    std::thread::spawn(move || {
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
             $h=@{{'User-Agent'='QuickKeys/{VERSION}';'Accept'='application/vnd.github+json'}}; \
             $r=Invoke-RestMethod -Uri '{RELEASES_API}' -Headers $h -TimeoutSec 15; \
             $exe=($r.assets | Where-Object {{ $_.name -eq 'QuickKeys.exe' }} | Select-Object -First 1).browser_download_url; \
             $sha=($r.assets | Where-Object {{ $_.name -eq 'SHA256SUMS.txt' }} | Select-Object -First 1).browser_download_url; \
             Write-Output \"$($r.tag_name)`t$exe`t$sha`t$($r.html_url)\""
        );
        let result = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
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
                    UpdateEvent::CheckFailed(crate::lang::tr("无法解析版本信息").to_owned())
                } else if is_newer(&tag, VERSION) {
                    UpdateEvent::Available(ReleaseInfo {
                        tag,
                        exe_url,
                        sha_url,
                    })
                } else {
                    UpdateEvent::UpToDate(tag)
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
                UpdateEvent::CheckFailed(msg)
            }
            Err(e) => UpdateEvent::CheckFailed(e.to_string()),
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
        let exe_path = match std::env::current_exe() {
            Ok(p) => p,
            Err(e) => {
                push_event(owner_addr as HWND, UpdateEvent::InstallFailed(e.to_string()));
                return;
            }
        };
        if info.exe_url.is_empty() || !info.exe_url.starts_with("https://") {
            push_event(
                owner_addr as HWND,
                UpdateEvent::InstallFailed(crate::lang::tr("未找到可下载的更新文件").to_owned()),
            );
            return;
        }
        let stage_path = exe_path.with_file_name("QuickKeys.update.exe");
        let stage_str = stage_path.to_string_lossy().replace('\'', "''");
        let exe_url = info.exe_url.replace('\'', "''");
        let sha_url = info.sha_url.replace('\'', "''");
        let script = format!(
            "$ErrorActionPreference='Stop'; \
             [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; \
             $dst='{stage_str}'; \
             Invoke-WebRequest -Uri '{exe_url}' -OutFile $dst -TimeoutSec 60; \
             if ('{sha_url}' -ne '') {{ \
               $sums=(Invoke-WebRequest -Uri '{sha_url}' -TimeoutSec 20).Content; \
               $line=($sums -split \"`r?`n\" | Where-Object {{ $_ -match '\\bQuickKeys\\.exe$' }} | Select-Object -First 1); \
               if ($line) {{ \
                 $expected=($line.Trim() -split '\\s+')[0].ToLowerInvariant(); \
                 $actual=(Get-FileHash -Path $dst -Algorithm SHA256).Hash.ToLowerInvariant(); \
                 if ($actual -ne $expected) {{ Remove-Item -Force $dst -ErrorAction SilentlyContinue; throw 'SHA-256 verification failed'; }} \
               }} \
             }} \
             Write-Output 'OK'"
        );
        let result = Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", &script])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let ev = match result {
            Ok(out) if out.status.success() && stage_path.is_file() => {
                UpdateEvent::ReadyToApply(stage_path, info.tag)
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

pub fn launch_self_replace(stage_path: &Path) -> Result<(), String> {
    let current = std::env::current_exe().map_err(|e| e.to_string())?;
    let bat = std::env::temp_dir().join(format!("quickkeys_update_{}.cmd", std::process::id()));
    let cur_s = current.to_string_lossy();
    let stg_s = stage_path.to_string_lossy();
    let script = format!(
        "@echo off\r\n\
         setlocal\r\n\
         set \"CUR={cur_s}\"\r\n\
         set \"STG={stg_s}\"\r\n\
         for /L %%i in (1,1,20) do (\r\n\
           move /Y \"%STG%\" \"%CUR%\" >nul 2>nul && goto done\r\n\
           ping 127.0.0.1 -n 2 >nul\r\n\
         )\r\n\
         exit /b 1\r\n\
         :done\r\n\
         start \"\" \"%CUR%\"\r\n\
         del /F /Q \"%~f0\" >nul 2>nul\r\n"
    );
    std::fs::write(&bat, script).map_err(|e| e.to_string())?;
    Command::new("cmd.exe")
        .args(["/C", &bat.to_string_lossy()])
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
}
