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

**QuickKeys** 是一款使用 Rust + 原生 Win32 API 构建的 Windows 10 / 11 x64 便携式效率工具，单文件极速启动、零冗余依赖。所有数据保存在程序同目录 `Data/` 中，支持一键迁移。

> 前往 [Releases](https://github.com/Joshliew33/QuickKeys/releases) 下载 `QuickKeys-*-windows-x64.zip`，解压后双击 `QuickKeys.exe` 即可运行。升级旧版时请先退出旧程序，保留 `Data/` 文件夹并替换 `QuickKeys.exe`。数据默认明文保存，请勿存放密码。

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
- **剪贴板自动恢复与聊天换行**：剪贴板粘贴模式支持「恢复剪贴板」，粘贴后自动还原原剪贴板文本；键盘键入模式支持「Shift+Enter」，避免在聊天应用中误发半句消息。
- **精准窗口 / 进程过滤与全局排除**：
  - 单条规则支持窗口标题关键词、进程名（`exe:notepad.exe` 或 `code.exe`）、`!` 排除前缀及逗号/分号多条件（例如 `exe:notepad.exe, !Admin`）。
  - 设置页支持配置**全局排除应用**（如 `keepass.exe, 1password.exe`），命中时静默跳过自动触发。
- **Spotlight 风格多屏快捷搜索**：默认 `Ctrl+Alt+Space` 唤出，自动在当前活动显示器居中弹出；支持多词分词匹配（名称、正文、触发串、路径/网址、分组）、置顶与常用频次优先排序，以及底部实时单行预览。
- **分组、置顶与优先级排序**：支持自定义分组筛选、置顶星标（★）以及菜单中一键上移/下移调整条目匹配顺序。
- **系统集成、版本与自动更新**：
  - 支持开机自启动与启动时静默收起到托盘（支持命令行 `--minimized`）。
  - 支持录制**全局暂停快捷键**，以及托盘菜单「暂停 5 分钟 / 暂停 15 分钟」自动恢复。
  - 设置页与托盘菜单可随时查看当前版本号，并支持**应用内检查更新**（自动校验 `SHA256SUMS.txt` 后热替换重启，完整保留 `Data/` 数据）。
- **现代原生界面与 4 套主题**：
  - 统一抗锯齿圆角渲染、Windows 11 原生弹窗圆角与边框、Per-Monitor V2 高 DPI 清晰适配、Keycap 等宽胶囊徽章、列表悬停高亮与非阻塞 Toast 轻提示。
  - 内置 **暮光紫（Dusk）**、**极光青（Tide）**、**晚霞粉（Rose）**、**清昼白（Daylight）** 4 套全色板主题，并支持跟随 Windows 系统深浅色。
  - 支持简体中文 / 繁體中文 / English 即时切换，以及 `Ctrl + +/-/0`（80%–140%）全局缩放。

### 主题一览

| 暮光紫（Dusk） | 极光青（Tide） | 晚霞粉（Rose） | 清昼白（Daylight） |
| :---: | :---: | :---: | :---: |
| ![Dusk](assets/dusk.svg) | ![Tide](assets/tide.svg) | ![Rose](assets/rose.svg) | ![Daylight](assets/daylight.svg) |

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

**QuickKeys** is a lightweight, native portable text expander and global hotkey launcher for Windows 10 / 11 x64 built with Rust and pure Win32 APIs. It launches instantly, requires zero runtime dependencies, and stores all data cleanly inside the local `Data/` directory for effortless portability.

> Download `QuickKeys-*-windows-x64.zip` from [Releases](https://github.com/Joshliew33/QuickKeys/releases), extract it, and double-click `QuickKeys.exe`. When upgrading, exit the old version first and keep your `Data/` folder. Data is stored unencrypted—do not store passwords.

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
- **Clipboard Auto-Restore & Chat-Safe Newlines**: Optional clipboard preservation restores your previous clipboard text after pasting; optional `Shift+Enter` newline mode prevents accidental message sends in chat apps.
- **Window / Process Filtering & Global Exclusions**:
  - Match rules by window title, executable name (`exe:notepad.exe` or `code.exe`), `!` exclusion prefix, and comma/semicolon-separated conditions (e.g. `exe:notepad.exe, !Admin`).
  - Configure a **global excluded apps list** in Preferences (e.g. `keepass.exe, 1password.exe`) to silently skip triggers in sensitive or full-screen apps.
- **Multi-Monitor Spotlight Quick Search**: Press `Ctrl+Alt+Space` anywhere to summon a centered popup on the active monitor. Supports multi-term search (name, body, trigger, path/URL, group), pinned & frequency-ranked results, and live single-line preview.
- **Groups, Pinning & Priority Reordering**: Organize snippets with custom groups, pin favorites (`★`), and move items up/down to control matching priority.
- **System Integration, Version & In-App Updates**:
  - Built-in **Launch at startup** and **Start minimized to tray** (`--minimized`) options.
  - Configurable **Global pause hotkey** plus tray menu **Pause for 5 / 15 min** with automatic resume.
  - View the current version in Preferences or the tray menu, and **check & install updates directly in-app** with SHA-256 verification and automatic restart while preserving `Data/`.
- **Refined Native UI & 4 Themes**:
  - Unified anti-aliased rounded rendering, native Windows 11 rounded popups & borders, Per-Monitor V2 High-DPI support, monospaced keycap badges, list hover states, and non-blocking toast notifications.
  - Four full-palette themes—**Dusk**, **Tide**, **Rose**, and **Daylight**—plus **Follow system theme**.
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
