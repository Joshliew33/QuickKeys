# Security Policy / 安全策略

## Supported Versions / 支持的版本

| Version | Supported |
| --- | --- |
| `1.0.x` | Yes / 支持 |
| `< 1.0` | No / 不再维护 |

## Security Architecture / 纵深安全架构

QuickKeys is built to be auditable, minimal-dependency, offline-first, and resistant to both **data leakage** and **abuse as a local execution / lateral pivot**:

### 1. Minimal Attack Surface & Verifiable Builds / 极简攻击面与可验证构建
- **Single direct dependency**: Only Microsoft's `windows-sys` crate is used—no third-party networking frameworks, browser engines, or background telemetry SDKs.
- **Transparent update check (opt-out)**: On startup (after a 5-second delay), QuickKeys performs a single anonymous `GET` request to GitHub's `releases/latest` API (sending only `User-Agent: QuickKeys/<version>`, zero telemetry or user data) and notifies you if a newer version exists. Downloads never happen automatically without explicit confirmation, and you can disable **Auto-check updates on startup** in Preferences for 100% offline operation.
- **Verifiable releases**: Every GitHub Release publishes `SHA256SUMS.txt` and (from upcoming releases onward) GitHub Build Provenance Attestations so downloaded binaries can be cryptographically tied back to this public repository's GitHub Actions build.

### 2. Anti-Leakage Protections / 防资料泄露
- **Zero-touch sensitive app guard (enabled by default)**: When focus enters password managers or Windows credential/lock prompts (`KeePass`, `KeePass2`, `KeePassXC`, `1Password`, `Bitwarden`, `Enpass`, `RoboForm`, `LastPass`, `Dashlane`, `ProtonPass`, `NordPass`, `Keeper`, `CredentialUIBroker`, `consent.exe`, `logonui.exe`, `lockapp.exe`) or user-excluded apps, the keyboard hook short-circuits before calling `ToUnicodeEx` or updating matcher bitmasks, and global hotkeys / Spotlight also refuse text injection into those windows.
- **No keystroke history**: Text trigger matching uses prefix bitmasks only—typed characters are never logged to memory or disk.
- **Triple Windows clipboard privacy isolation**: Clipboard writes set `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory = 0`, and `CanUploadToCloudClipboard = 0` to keep pasted snippets out of third-party clipboard monitors, `Win+V` history, and cloud sync.
- **Opt-in Windows DPAPI encryption + memory zeroization**: Enabling DPAPI encrypts `Data/library.dat`, automatic backups (`previous.qkeys`, `before-restore.qkeys`), and `Data/usage.dat` to the current Windows user account. Decrypted native DPAPI buffers are volatile-zeroized before `LocalFree`, and library reads enforce a 16 MB size cap.

### 3. Anti-Pivot & Anti-Hijacking Protections / 防漏洞利用与跳板攻击
- **Hardened `Action::Open` & `.qkeys` restore**: Blocks control characters; detects and forces explicit confirmation for UNC paths, non-`http`/`https`/`mailto` URI schemes, environment variable expansions (`%COMSPEC%`), bare Windows shell/LOLBin names (`cmd`, `powershell`, `pwsh`, `mshta`, `rundll32`, `certutil`, etc.), trailing-dot/argument tricks, Unicode BiDi/RTLO spoofing characters, and executable/script/container extensions. Restoring external `.qkeys` files explicitly previews risky `open` targets before import.
- **Fail-closed auto-updater with TOCTOU protection**:
  - Invokes PowerShell strictly via `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe` (immune to portable-folder `powershell.exe` hijacking).
  - Enforces TLS 1.2, strict GitHub Releases HTTPS host allowlist, path-traversal/encoding rejection, redirect final-host verification, PE (`MZ`) header & binary size bounds, and mandatory 64-hex SHA-256 verification against `SHA256SUMS.txt`.
  - Re-verifies the staged binary's SHA-256 digest immediately before self-replacement to prevent local TOCTOU tampering.
- **OS hardening**: `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` prevents portable-folder DLL hijacking; manifest declares least-privilege `asInvoker`; named mutex `Local\QuickKeys_SingleInstance_v1` isolates single-instance locking to the current user session; autostart registry entries quote the executable path and reject quote/control-character injection.

## Reporting a Vulnerability / 报告安全漏洞

If you discover a security issue in QuickKeys:

1. **Do not** disclose exploit details or private data in a public issue.
2. Please use GitHub's **Security → Advisories → Report a vulnerability** page on this repository (`https://github.com/Joshliew33/QuickKeys/security/advisories/new`) to report privately.
3. Include the QuickKeys version, Windows version, reproduction steps, and impact assessment.

如果您发现了 QuickKeys 的安全漏洞，请勿在公开 Issue 中披露利用细节或个人数据。请优先通过本仓库的 [GitHub Security Advisories](https://github.com/Joshliew33/QuickKeys/security/advisories/new) 私密提交，并附上 QuickKeys 版本、Windows 版本与复现步骤。
