# Changelog / 更新日志

All notable changes to **QuickKeys** are documented in this file.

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
