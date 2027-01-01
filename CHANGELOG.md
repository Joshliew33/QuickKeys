# Changelog / 更新日志

All notable changes to **QuickKeys** are documented in this file.

## [1.0.6] - 2027-01-01

### Fixed
- **Fixed hotkey recording canceling after 100ms**: Prevented the internal `WM_TIMER(94)` stats refresh timer, edit focus-change notifications (`EN_KILLFOCUS`), and background system events from canceling active hotkey capture; clicking the active hotkey button a second time now cleanly cancels recording.
- **Fixed "Add files…" not marking Send Files rules as unsaved**: Immediately refreshes dirty stats, sidebar indicator, and shows a save reminder toast after files are appended via the multi-select dialog.
- **Improved multi-file sequential sending stability**: Upgraded same-app window detection to use process IDs (`GetWindowThreadProcessId`) alongside process names, and tuned file paste/Enter intervals (`320ms / 350ms`) for smoother sending in WeChat and other chat apps.

### Added
- **Simpler hotkey setup & one-click `▾` picker**: Added real-time modifier key preview while holding `Ctrl` / `Alt` / `Shift` / `Win`, plain-language warnings when pressing unsupported keys (single letters/digits or `F12`), `Delete` key clearing, `Num0–Num9` combo support, and a compact `▾` dropdown beside the hotkey button to pick unused recommended keys (`F6–F9`, `Alt+1–4`, `Ctrl+Alt+1–3`, etc.) or clear with one click.
- **Categorized Preferences cards & hover tooltips**: Split the mixed settings card into three clear groups (**Window & Display / 界面与窗口**, **Input & System / 输入与系统**, **Privacy & Security / 隐私与安全**), and added native rounded hover tooltips explaining every settings switch, sidebar action button, and rule toggle in plain language.

## [1.0.5] - 2027-01-01

### Added
- **Send Files (`发送文件`) rule type**: Send one or more local files together with optional message text directly into chat apps (such as WeChat, QQ, DingTalk, Feishu, Telegram, and Teams) via Windows clipboard `CF_HDROP` (`Preferred DropEffect = DROPEFFECT_COPY`) instead of opening them.
  - Supports multi-file selection (`Add files…`), one file path per line plus optional message lines (with `{date}` / `{time}` / `{clipboard}` template support), step-by-step **Preview** with file-existence checks, and **Auto-Enter (`自动回车发送`)** (enabled by default for new Send Files rules to paste and send each file/message sequentially, or turn off to batch-paste without pressing Enter).
  - Respects sensitive/excluded app guards, handles chat confirmation dialogs within the same app process, and supports clipboard restoration (`恢复剪贴板`) and triple Windows clipboard privacy flags.
- **Configurable launch security confirmation**: Added **Confirm before launching apps (`启动程序前安全确认`)** toggle under **Preferences → Window, system & security** (enabled by default to keep the security baseline; users who launch trusted local apps/scripts frequently can now turn it off).

### Fixed
- **Fixed `Backup failed: The system cannot find the path specified (os error 3)`**: `vault::write_atomic()` and `save_ui()` now automatically recreate missing parent directories (such as `Data/Backups/`) before writing temp files and retry transient Windows rename locks, preventing save failures when `Data/Backups/` was cleared or missing.
- **Crisper Chinese typography (Microsoft YaHei)**: Switched UI fonts from `Microsoft YaHei UI` to standard `Microsoft YaHei` (`微软雅黑`) with native Regular (`400`) and Bold (`700`) weights instead of synthetic GDI Semibold (`600`), eliminating blurry headings and labels, and improved text contrast on the inactive Pin (`☆ 置顶`) button.

## [1.0.4] - 2026-12-27

### Fixed
- **Root-caused and eliminated rapid scroll-through into background apps**: Removed `WM_SETREDRAW(FALSE)` / `WM_SETREDRAW(TRUE)` calls on the top-level window inside `night::reflow()`. Because `DefWindowProc` clears `WS_VISIBLE` while `WM_SETREDRAW(FALSE)` is active, rapid wheel ticks arriving mid-reflow were hit-tested straight through QuickKeys into underlying windows (such as Chrome). Kept flicker-free repositioning via `BeginDeferWindowPos` + `SWP_NOREDRAW` + double-buffered `RedrawWindow`, and skipped redundant editor scrollbar refresh while in Settings.

## [1.0.3] - 2026-12-27

### Fixed
- **Prevented background window scroll-through**: Decoded exact cursor coordinates from `WM_MOUSEWHEEL` / `WM_MOUSEHWHEEL` `lParam`, verified window ownership via `GetAncestor(..., GA_ROOT) == owner`, handled wheel events over QuickKeys even when inactive or pinned on top, stopped retargeting external windows, and consumed horizontal wheel events across the main window, Spotlight, toast, and flyout.
- **Fixed settings toggle animation conflict**: Removed toggle switches `78` (Auto-guard password apps), `119` (DPAPI encryption), and `120` (Auto-check updates) from button `hover()` animation tracking so hovering no longer pulls knobs in the wrong direction; added unified `is_toggle_id()`, smooth `toggle_anim()` for all settings switches, and softer focus rings.

## [1.0.2] - 2026-12-27

### Added
- **Startup auto-update notification**: Performs a silent, anonymous check against GitHub Releases 5 seconds after launch (silent when up to date or offline). Notifies via a non-intrusive Windows tray balloon when running minimized to tray, or a confirmation prompt when visible; clicking the tray notification opens Preferences directly.
- **Opt-out Preferences toggle**: Added **Auto-check updates on startup (启动时自动检查更新)** under Preferences → About & Updates (enabled by default; toggle off anytime for 100% offline operation). Downloads never start without explicit user approval.

## [1.0.1] - 2026-12-27

### Security
- **Updater anti-hijacking & TOCTOU defense**: Locked updater PowerShell invocation to `%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe`, rejected URL path-traversal/encoded bypasses, validated final redirect host + PE `MZ` header + binary size bounds, and re-verified SHA-256 immediately before self-replacement.
- **Zero-touch sensitive app & hotkey guard**: Short-circuited `WH_KEYBOARD_LL` before `ToUnicodeEx` inside sensitive/excluded windows, extended `BUILTIN_SENSITIVE_APPS` (adding `KeePass2`, `ProtonPass`, `NordPass`, `Keeper`, `LockApp`), and enforced the same sensitive/excluded guard for global hotkeys and Spotlight text injection.
- **Triple clipboard privacy isolation**: Added `CanUploadToCloudClipboard = 0` alongside `CanIncludeInClipboardHistory = 0` and `ExcludeClipboardContentFromMonitorProcessing`.
- **Hardened `Action::Open` & `.qkeys` inspection**: Blocked control characters, detected bare shell/LOLBin names (`cmd`, `powershell`, `mshta`, `rundll32`, etc.), `%ENV%` expansions, trailing-dot/argument tricks, BiDi/RTLO spoofing, and extended Windows script/archive/shortcut extensions; listed risky targets directly in the `.qkeys` restore prompt.
- **DPAPI vault hardening**: Volatile-zeroized decrypted DPAPI buffers before `LocalFree`, enforced a 16 MB read cap, switched backups to atomic writes, and synced DPAPI encryption across `Data/Backups/before-restore.qkeys` and `Data/usage.dat`.
- **Supply-chain provenance**: Added GitHub Build Provenance Attestation (`actions/attest-build-provenance@v2`) to the release workflow and hardened autostart registry path validation.

### Documentation & Packaging
- Added `MIT` `LICENSE` (also bundled in portable release ZIPs), `SECURITY.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, Issue/PR templates, and updated `docs/preview.jpg` with a real Windows 11 `v1.0.0` UI capture.

## [1.0.0] - 2026-12-27

### Added
- **4 curated low-saturation themes**: **Obsidian (曜石黑)**, **Midnight (深海墨)**, **Velvet (暮霭金)**, and **Porcelain (云瓷白)**, plus live **Follow system theme** (`WM_SETTINGCHANGE`) and seamless mixed-DPI rescaling (`WM_DPICHANGED`).
- **Refined native Win32 UI**: Procedural high-DPI aurora brand header, miniature-window theme cards in Settings, feathered light-mode elevation shadows & 1px dark specular highlights, translucent accent focus halos, glass monospace keycaps, auto-hiding 4px overlay scrollbars, and rounded floating toasts.
- **Security & privacy hardening**:
  - Default-on **Sensitive app auto-guard** for common password managers and Windows credential prompts.
  - Opt-in **Windows DPAPI local encryption** (`src/desktop/vault.rs`) for `Data/library.dat` and automatic backups.
  - Windows Clipboard History (`Win+V`) and Cloud Sync exclusion flags on paste.
  - Risk inspection on `.qkeys` restore and confirmation dialog for high-risk `open` targets.
  - `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` anti-DLL-hijacking, `asInvoker` manifest, and named single-instance mutex.
- **Fail-closed in-app auto-updater**: Enforces GitHub Releases HTTPS host allowlist and mandatory 64-hex SHA-256 verification via `SHA256SUMS.txt`.
- **Productivity features**:
  - Template variables: `{cursor}`, `{clipboard}`, `{datetime}`, `{time_sec}`, `{weekday}`, and custom `{date:YYYY/MM/DD}`.
  - Clipboard auto-restore, chat-safe `Shift+Enter`, process filtering (`exe:` / `!` exclusions), Backspace recovery, and prefix conflict alerts.
  - Active-monitor Spotlight search with live single-line preview, pinning (`★`), frequency ranking, custom groups, and rule reordering.
  - Launch at startup, `--minimized`, global pause hotkey, and tray timed pause (5 / 15 min).

### Changed
- Replaced large legacy `.bgr` header images with procedural high-DPI rendering, reducing `QuickKeys.exe` size to ~846 KB.
- Improved atomic save temp-file cleanup and pre-restore backup handling.

## [0.9.0] - 2026-12-27

### Added
- Initial Rust + native Win32 portable release of QuickKeys with core text expansion, global hotkeys, quick search popup, and portable `Data/` storage.
