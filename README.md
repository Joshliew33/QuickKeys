<div align="center">
  <img src="assets/icon.svg" alt="QuickKeys Logo" width="76" />
  <h1>QuickKeys 1.0 Portable</h1>
  <p>Windows 10 / 11 x64 原生便携式快捷短语展开与全局快捷键启动器<br/>Lightweight Native Portable Text Expander & Global Hotkey Launcher for Windows 10 / 11 x64</p>
  <p>
    <a href="#简体中文">简体中文</a> ·
    <a href="#english">English</a>
  </p>
  <p>
    <a href="https://github.com/Joshliew33/QuickKeys/actions/workflows/ci-release.yml">
      <img src="https://github.com/Joshliew33/QuickKeys/actions/workflows/ci-release.yml/badge.svg" alt="CI and Release" />
    </a>
    <a href="https://github.com/Joshliew33/QuickKeys/releases">
      <img src="https://img.shields.io/github/v/release/Joshliew33/QuickKeys?display_name=tag" alt="Latest Release" />
    </a>
  </p>
</div>

<p align="center">
  <img src="docs/preview.jpg" alt="QuickKeys UI Preview" width="100%" />
</p>

---

## 简体中文

**QuickKeys** 是一款使用 Rust + 原生 Win32 API 构建的 Windows 10 / 11 x64 便携式效率工具，单文件极速启动、零冗余依赖。所有数据保存在程序同目录 `Data/` 中，支持一键迁移，并内置多层桌面安全与隐私保护。

> 前往 [Releases](https://github.com/Joshliew33/QuickKeys/releases) 下载 `QuickKeys-*-windows-x64.zip`，解压后双击 `QuickKeys.exe` 即可运行。升级旧版时请先退出旧程序，保留 `Data/` 文件夹并替换 `QuickKeys.exe`。数据默认便携明文存储，也可在设置中开启 **本机加密短语库 (DPAPI)**。

### 核心特性

- **极速短语展开**：支持 1–64 个可见 ASCII 字符触发串，仅跟踪位掩码状态、不记录输入历史，并支持输入中途按 `Backspace` 回退修正；保存时自动检测重复触发串与立即触发前缀遮蔽。
- **丰富的动态模板变量**：
  | 变量 | 作用 |
  | --- | --- |
  | `{date}` | 当前日期（`YYYY-MM-DD`） |
  | `{time}` | 当前时间（`HH:MM`） |
  | `{time_sec}` | 当前时间含秒（`HH:MM:SS`） |
  | `{datetime}` | 日期与时间（`YYYY-MM-DD HH:MM`） |
  | `{weekday}` | 星期（随界面语言自动切换） |
  | `{date:YYYY/MM/DD}` | 自定义日期/时间格式（支持 `YYYY` `YY` `MM` `DD` `HH` `mm` `ss`） |
  | `{clipboard}` | 嵌入当前系统剪贴板文本 |
  | `{cursor}` | 展开后自动将光标移动回该标记位置 |
- **剪贴板自动恢复与隐私隔离**：剪贴板粘贴模式支持「恢复剪贴板」，粘贴后自动还原原剪贴板文本；写入剪贴板时自动附加 Windows 隐私排除标记，避免短语泄露到 `Win+V` 剪贴板历史或云同步；键盘键入模式支持「Shift+Enter」，避免在聊天应用中误发半句消息。
- **精准窗口 / 进程过滤与敏感应用保护**：
  - 单条规则支持窗口标题关键词、进程名（`exe:notepad.exe` 或 `code.exe`）、`!` 排除前缀及逗号/分号多条件（例如 `exe:notepad.exe, !Admin`）。
  - 默认开启 **敏感应用自动保护**，自动在常见密码管理器及系统凭据提示（KeePass / KeePassXC / 1Password / Bitwarden / Enpass / CredentialUIBroker 等）中静默跳过输入触发；同时支持在设置中自定义全局排除应用列表。
- **桌面安全与本地加密**：
  - 支持在设置中开启 **本机加密短语库 (DPAPI)**，使用 Windows DPAPI 对 `Data/library.dat` 及自动备份进行当前账户级本地加密（导出 `.qkeys` 时会提醒以明文导出以便跨机迁移）。
  - 恢复外部 `.qkeys` 备份时自动扫描并提示包含的可执行程序/脚本/外部协议规则；触发高风险「打开文件或网址」目标时弹出二次确认。
  - 启动时启用 `LOAD_LIBRARY_SEARCH_SYSTEM32` 防便携目录 DLL 劫持、声明 `asInvoker` 最小权限清单、使用命名 Mutex 保证单实例运行。
  - 应用内自动更新强制校验 GitHub 官方发布域名与 `SHA256SUMS.txt` 完整 64 位 SHA-256 哈希，校验通过后无临时批处理文件安全热替换并保留 `Data/`。
- **Spotlight 风格多屏快捷搜索**：默认 `Ctrl+Alt+Space` 唤出，自动在当前活动显示器居中弹出；支持多词分词匹配（名称、正文、触发串、路径/网址、分组）、置顶与常用频次优先排序，以及底部实时单行预览。
- **分组、置顶与优先级排序**：支持自定义分组筛选、置顶星标（★）以及菜单中一键上移/下移调整条目匹配顺序。
- **系统集成与定时暂停**：支持开机自启动、启动时静默收起到托盘（`--minimized`）、全局暂停快捷键、托盘定时暂停（5 / 15 分钟自动恢复）以及实时响应 Windows 深浅色切换与跨屏 DPI 变化。
- **现代原生界面与 4 套旗舰主题**：
  - 实时高 DPI 矢量极光头部、三层材质层级、浅色柔羽化卡片阴影与深色顶部 1px 镜面高光、输入框柔光 Focus Ring、玻璃质感等宽 Keycap 徽章、4px 自动隐藏悬浮滚动条、迷你窗口主题预览卡与独立圆角 Toast。
  - 内置 **曜石黑（Obsidian）**、**深海墨（Midnight）**、**暮霭金（Velvet）**、**云瓷白（Porcelain）** 4 套低饱和克制质感主题，并支持实时跟随 Windows 系统深浅色。
  - 支持简体中文 / 繁體中文 / English 即时切换，以及 `Ctrl + +/-/0`（80%–140%）全局缩放。

### 主题一览

| 曜石黑（Obsidian） | 深海墨（Midnight） | 暮霭金（Velvet） | 云瓷白（Porcelain） |
| :---: | :---: | :---: | :---: |
| ![Obsidian](assets/dusk.svg) | ![Midnight](assets/tide.svg) | ![Velvet](assets/rose.svg) | ![Porcelain](assets/daylight.svg) |

### 常用快捷键

- `Ctrl+Alt+Space`：在任意应用中唤出快捷搜索（可在设置中修改）
- `Ctrl+N` / `Ctrl+S` / `Ctrl+D` / `Ctrl+F`：新建短语 / 保存 / 创建副本 / 查找
- `Ctrl+,`：打开偏好设置
- `Ctrl + +` / `Ctrl + -` / `Ctrl + 0`（或 `Ctrl + 滚轮`）：调整全局字号（80%–140%）

### 本地构建

需要 Rust stable、Windows SDK（`rc.exe`）与 MSVC 构建工具：

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

---

## English

**QuickKeys** is a lightweight, native portable text expander and global hotkey launcher for Windows 10 / 11 x64 built with Rust and pure Win32 APIs. It launches instantly, requires zero runtime dependencies, stores all data locally under `Data/`, and includes layered desktop security and privacy protections.

> Download `QuickKeys-*-windows-x64.zip` from [Releases](https://github.com/Joshliew33/QuickKeys/releases), extract it, and double-click `QuickKeys.exe`. When upgrading, exit the previous version and keep your `Data/` folder. Data is stored in portable plaintext by default, with optional **Windows DPAPI local encryption** available in Preferences.

### Key Features

- **Fast Text Expansion**: Supports 1–64 printable ASCII trigger strings using bitmask matching (no typed keystroke history stored) with `Backspace` state recovery, plus duplicate and instant-trigger prefix overlap detection on save.
- **Dynamic Template Variables**:
  | Variable | Description |
  | --- | --- |
  | `{date}` | Current date (`YYYY-MM-DD`) |
  | `{time}` | Current time (`HH:MM`) |
  | `{time_sec}` | Current time with seconds (`HH:MM:SS`) |
  | `{datetime}` | Date and time (`YYYY-MM-DD HH:MM`) |
  | `{weekday}` | Localized day of the week |
  | `{date:YYYY/MM/DD}` | Custom date/time format (`YYYY`, `YY`, `MM`, `DD`, `HH`, `mm`, `ss`) |
  | `{clipboard}` | Inserts current clipboard text |
  | `{cursor}` | Repositions the caret back to this marker after expansion |
- **Clipboard Auto-Restore & Privacy Isolation**: Optional clipboard preservation restores your previous clipboard after pasting, while marking clipboard writes with Windows `CanIncludeInClipboardHistory = 0` and `ExcludeClipboardContentFromMonitorProcessing` to prevent leakage into `Win+V` history or cloud sync. Optional `Shift+Enter` mode keeps multi-line snippets safe in chat apps.
- **Window / Process Filtering & Sensitive App Guard**:
  - Match rules by window title, executable name (`exe:notepad.exe` or `code.exe`), `!` exclusion prefix, and comma/semicolon-separated conditions (e.g. `exe:notepad.exe, !Admin`).
  - Built-in **Auto-guard password apps** (enabled by default) automatically pauses text triggers inside common password managers and Windows credential prompts (KeePass, KeePassXC, 1Password, Bitwarden, Enpass, CredentialUIBroker, etc.), alongside a custom global excluded apps list.
- **Desktop Security & Local Vault Encryption**:
  - Optional **Encrypt library (DPAPI)** encrypts `Data/library.dat` and automatic backups to the current Windows user account (exporting `.qkeys` warns that exports are plaintext for cross-PC portability).
  - Restoring `.qkeys` files inspects and highlights any executable/script/external-protocol `open` rules; running high-risk `open` targets triggers an explicit confirmation dialog.
  - Hardened with `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` anti-DLL-hijacking, an explicit `asInvoker` manifest, and a named single-instance mutex.
  - Fail-closed in-app auto-updater enforces a strict GitHub Releases HTTPS host allowlist and mandatory 64-hex SHA-256 checksum verification (`SHA256SUMS.txt`) with env-parameterized self-replacement preserving `Data/`.
- **Multi-Monitor Spotlight Quick Search**: Press `Ctrl+Alt+Space` anywhere to summon a centered popup on the active monitor. Supports multi-term search (name, body, trigger, path/URL, group), pinned & frequency-ranked results, and live single-line preview.
- **Groups, Pinning & Priority Reordering**: Organize snippets with custom groups, pin favorites (`★`), and move items up/down to control matching priority.
- **System Integration**: Built-in **Launch at startup**, **Start minimized to tray** (`--minimized`), **Global pause hotkey**, tray **Pause for 5 / 15 min** auto-resume, live Windows Dark/Light theme tracking, and seamless mixed-DPI monitor switching.
- **Refined Native UI & 4 Flagship Themes**:
  - Procedural Retina-sharp aurora brand header, 3-tier surface hierarchy, soft feathered light-mode shadows & 1px dark-mode specular highlights, soft accent focus halos, translucent monospace keycap badges, auto-hiding 4px overlay scrollbars, live miniature-window theme cards, and rounded floating toasts.
  - Four curated low-saturation themes—**Obsidian**, **Midnight**, **Velvet**, and **Porcelain**—plus live **Follow system theme**.
  - Instant UI language switching (**简体中文 / 繁體中文 / English**) and 80%–140% live zoom.

### Main Window Shortcuts

- `Ctrl+Alt+Space`: Open Spotlight quick search from any app (customizable)
- `Ctrl+N` / `Ctrl+S` / `Ctrl+D` / `Ctrl+F`: New snippet / Save / Duplicate / Find
- `Ctrl+,`: Open Preferences
- `Ctrl + +` / `Ctrl + -` / `Ctrl + 0` (or `Ctrl + Wheel`): Zoom UI (80%–140%)

### Build from Source

Requires Rust stable, Windows SDK (`rc.exe`), and MSVC Build Tools:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```
