# Security Policy / 安全策略

## Supported Versions / 支持的版本

| Version | Supported |
| --- | --- |
| `1.0.x` | Yes / 支持 |
| `< 1.0` | No / 不再维护 |

## Security Architecture / 安全设计概览

QuickKeys is designed as an offline-first Windows desktop utility with layered local protections:

- **Local-only storage**: Phrase libraries are stored locally under `Data/` and never uploaded to third-party servers.
- **Optional DPAPI encryption**: Users can enable Windows DPAPI encryption in Preferences to bind `Data/library.dat` and automatic backups to the current Windows user account.
- **Sensitive app auto-guard**: Enabled by default to pause text expansion inside common password managers and Windows credential prompts (`KeePass`, `KeePassXC`, `1Password`, `Bitwarden`, `Enpass`, `CredentialUIBroker`, `consent.exe`, `logonui.exe`, etc.).
- **Clipboard privacy isolation**: Clipboard writes set Windows `CanIncludeInClipboardHistory = 0` and `ExcludeClipboardContentFromMonitorProcessing` flags to avoid leaking expanded snippets to `Win+V` history or cloud sync.
- **Fail-closed auto-updater**: Enforces HTTPS with a strict GitHub Releases host allowlist and mandatory 64-hex SHA-256 verification against `SHA256SUMS.txt`.
- **OS hardening**: Uses `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` to prevent portable-directory DLL hijacking, declares an `asInvoker` manifest, and enforces a single-instance mutex.

## Reporting a Vulnerability / 报告安全漏洞

If you discover a security issue in QuickKeys:

1. **Do not** disclose exploit details or private data in a public issue.
2. Please use GitHub's **Security → Advisories → Report a vulnerability** page on this repository (`https://github.com/Joshliew33/QuickKeys/security/advisories/new`) to report privately.
3. Include the QuickKeys version, Windows version, reproduction steps, and impact assessment.

如果您发现了 QuickKeys 的安全漏洞，请勿在公开 Issue 中披露利用细节或个人数据。请优先通过本仓库的 [GitHub Security Advisories](https://github.com/Joshliew33/QuickKeys/security/advisories/new) 私密提交，并附上 QuickKeys 版本、Windows 版本与复现步骤。
