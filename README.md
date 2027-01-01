<div align="center">
  <img src="assets/icon.svg" alt="QuickKeys Logo" width="76" />
  <h1>QuickKeys 1.0 Portable</h1>
  <p>Windows 10 / 11 x64 原生便携式快捷短语展开与全局快捷键启动器<br/>Lightweight Native Portable Text Expander & Global Hotkey Launcher for Windows 10 / 11 x64</p>
  <p>
    <a href="#简体中文">简体中文</a> ·
    <a href="#english">English</a> ·
    <a href="CHANGELOG.md">Changelog</a> ·
    <a href="SECURITY.md">Security</a> ·
    <a href="LICENSE">MIT License</a>
  </p>
  <p>
    <a href="https://github.com/Joshliew33/QuickKeys/actions/workflows/ci-release.yml">
      <img src="https://github.com/Joshliew33/QuickKeys/actions/workflows/ci-release.yml/badge.svg" alt="CI and Release" />
    </a>
    <a href="https://github.com/Joshliew33/QuickKeys/releases">
      <img src="https://img.shields.io/github/v/release/Joshliew33/QuickKeys?display_name=tag" alt="Latest Release" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/github/license/Joshliew33/QuickKeys" alt="MIT License" />
    </a>
    <img src="https://img.shields.io/badge/platform-Windows%2010%2F11%20x64-0078D4" alt="Windows 10/11 x64" />
    <a href="https://github.com/Joshliew33/QuickKeys/releases">
      <img src="https://img.shields.io/github/downloads/Joshliew33/QuickKeys/total" alt="Downloads" />
    </a>
  </p>
</div>

<p align="center">
  <img src="docs/preview.jpg" alt="QuickKeys v1.0.0 Windows 11 UI Preview" width="100%" />
</p>

---

## 简体中文

**QuickKeys** 是一款使用 Rust + 原生 Win32 API 构建的 Windows 10 / 11 x64 便携式效率工具，单文件极速启动、零冗余依赖。所有数据保存在程序同目录 `Data/` 中，支持一键迁移，并内置多层桌面安全与隐私保护。

### 核心特性

- **极速短语展开**：支持 1–64 个可见 ASCII 字符触发串，仅跟踪位掩码状态、不记录输入历史，并支持输入中途按 `Backspace` 回退修正；保存时自动检测重复触发串与立即触发前缀遮蔽。
- **一键发送文件（支持文件 + 文字组合）**：新增「发送文件」规则，通过 Windows 剪贴板 `CF_HDROP` 直接向微信、QQ、钉钉、飞书、Telegram 等聊天窗口发送一个或多个本地文件及附带文字（支持多选添加、模板变量、步骤预览与「自动回车发送」逐条粘贴回车，关闭时可一次性批量粘贴）。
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
- **剪贴板自动恢复与三重隐私隔离**：剪贴板粘贴模式支持「恢复剪贴板」，粘贴后自动还原原剪贴板文本；写入剪贴板时自动附加 Windows 全部三项隐私排除标记（`ExcludeClipboardContentFromMonitorProcessing`、`CanIncludeInClipboardHistory = 0`、`CanUploadToCloudClipboard = 0`），防止短语泄露到第三方监听工具、`Win+V` 剪贴板历史或云剪贴板同步；键盘键入模式支持「Shift+Enter」，避免在聊天应用中误发半句消息。
- **精准窗口 / 进程过滤与敏感应用零触碰保护**：
  - 单条规则支持窗口标题关键词、进程名（`exe:notepad.exe` 或 `code.exe`）、`!` 排除前缀及逗号/分号多条件（例如 `exe:notepad.exe, !Admin`）。
  - 默认开启 **敏感应用自动保护**，焦点进入常见密码管理器、锁屏及系统凭据提示（KeePass / KeePassXC / 1Password / Bitwarden / Enpass / ProtonPass / NordPass / Keeper / CredentialUIBroker / LockApp 等）或自定义排除应用时，键盘钩子直接提前跳过、零触碰按键状态，全局快捷键与 Spotlight 亦拒绝向其注入文本。
- **桌面纵深安全与防跳板加固**：
  - **极简零第三方依赖**：仅依赖微软官方 `windows-sys`，无遥测、零数据上报（默认启动后 5 秒静默检查一次 GitHub Releases 并在有新版本时提醒，可在设置中一键关闭实现完全离线）。
  - 支持在设置中开启 **本机加密短语库 (DPAPI)**，使用 Windows DPAPI 对 `Data/library.dat`、自动备份及 `usage.dat` 进行当前账户级本地加密，并在释放原生解密缓冲前执行内存清零（导出 `.qkeys` 时会提醒以明文导出以便跨机迁移）。
  - 恢复外部 `.qkeys` 备份时自动扫描并明文列出高风险可执行程序/脚本/外部协议规则；触发高风险「打开文件或网址」目标（涵盖裸命令名如 `cmd`/`powershell`、`%COMSPEC%` 环境变量、UNC 路径、非常规协议、RTLO 伪装字符与脚本/镜像扩展名）时默认二次确认（可在「设置 → 窗口与安全」中按需开关）。
  - 启动时启用 `LOAD_LIBRARY_SEARCH_SYSTEM32` 防便携目录 DLL 劫持、声明 `asInvoker` 最小权限清单、使用命名 Mutex 保证单实例运行。
  - 应用内自动更新锁定 `System32` 绝对路径 `powershell.exe`、强制校验 GitHub 官方发布域名与重定向目标、校验 PE 头与 `SHA256SUMS.txt` 完整 64 位 SHA-256，并在替换前二次校验哈希防止本地 TOCTOU 篡改。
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

### 安装、校验与升级

1. 前往 [GitHub Releases](https://github.com/Joshliew33/QuickKeys/releases) 下载 `QuickKeys-*-windows-x64.zip`（或单独的 `QuickKeys.exe`）以及 `SHA256SUMS.txt`。
2. （推荐）使用 PowerShell 核验下载文件的 SHA-256 哈希是否与 `SHA256SUMS.txt` 一致：
   ```powershell
   Get-FileHash .\QuickKeys.exe -Algorithm SHA256
   Get-Content .\SHA256SUMS.txt
   ```
3. 将压缩包解压至任意可写目录，双击 `QuickKeys.exe` 即可运行。
4. **关于 Windows SmartScreen 提示**：由于开源便携版尚未购买商业 Authenticode 代码签名证书，首次运行时 Windows Defender SmartScreen 可能弹出「Windows 已保护你的电脑」提示。确认 `SHA256SUMS.txt` 校验一致后，点击「更多信息」→「仍要运行」即可。
5. **目录结构与升级**：
   - `Data/library.dat`：短语与规则库（默认便携明文，开启 DPAPI 后自动加密）
   - `Data/library.ui`：界面主题、语言、缩放与窗口位置配置
   - `Data/Backups/`：自动备份与恢复前快照
   - **手动升级**时先退出旧版本，保留 `Data/` 文件夹并替换 `QuickKeys.exe`；也可直接在应用内「设置 → 检查更新」一键校验并升级。

### 常用快捷键

- `Ctrl+Alt+Space`：在任意应用中唤出快捷搜索（可在设置中修改）
- `Ctrl+N` / `Ctrl+S` / `Ctrl+D` / `Ctrl+F`：新建短语 / 保存 / 创建副本 / 查找
- `Ctrl+,`：打开偏好设置
- `Ctrl + +` / `Ctrl + -` / `Ctrl + 0`（或 `Ctrl + 滚轮`）：调整全局字号（80%–140%）

### 常见问题（FAQ）

- **为什么在密码管理器或系统密码弹窗中无法触发短语？**
  QuickKeys 默认开启「敏感应用自动保护」，避免在 KeePass / 1Password / Bitwarden / Windows 凭据框中误展开或接触敏感输入。如需调整，可在「设置」中修改。
- **开启「本机加密短语库 (DPAPI)」后如何迁移到另一台电脑？**
  DPAPI 密文绑定当前 Windows 账户，直接复制加密后的 `Data/library.dat` 到新设备将无法解密。换机前请使用「操作 → 导出备份 (`.qkeys`)」（明文便携格式）或临时关闭本机加密后再迁移。
- **如何彻底卸载 QuickKeys？**
  先在设置中关闭「开机自启动」，退出程序后直接删除 QuickKeys 所在文件夹即可，不会在系统留下冗余文件。

### 本地构建

需要 Rust stable、Windows SDK（`rc.exe`）与 MSVC 构建工具：

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

### 安全、反馈与开源协议

- **版本记录**：查看 [CHANGELOG.md](CHANGELOG.md)
- **问题反馈与建议**：前往 [GitHub Issues](https://github.com/Joshliew33/QuickKeys/issues)
- **安全漏洞披露**：请勿公开提交敏感细节，参阅 [SECURITY.md](SECURITY.md)
- **参与贡献**：参阅 [CONTRIBUTING.md](CONTRIBUTING.md)
- **开源协议**：本项目基于 [MIT License](LICENSE) 开源

---

## English

**QuickKeys** is a lightweight, native portable text expander and global hotkey launcher for Windows 10 / 11 x64 built with Rust and pure Win32 APIs. It launches instantly, requires zero runtime dependencies, stores all data locally under `Data/`, and includes layered desktop security and privacy protections.

### Key Features

- **Fast Text Expansion**: Supports 1–64 printable ASCII trigger strings using bitmask matching (no typed keystroke history stored) with `Backspace` state recovery, plus duplicate and instant-trigger prefix overlap detection on save.
- **One-Key Send Files (Files + Message Combo)**: Dedicated **Send files** rule type pastes one or more local files and optional message text directly into chat apps (WeChat, QQ, Teams, Telegram, etc.) via Windows `CF_HDROP`, with multi-file selection, step preview, and optional **Auto-Enter** sequential sending.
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
- **Clipboard Auto-Restore & Triple Privacy Isolation**: Optional clipboard preservation restores your previous clipboard after pasting, while marking clipboard writes with Windows `ExcludeClipboardContentFromMonitorProcessing`, `CanIncludeInClipboardHistory = 0`, and `CanUploadToCloudClipboard = 0` to prevent leakage into clipboard monitors, `Win+V` history, or cloud sync. Optional `Shift+Enter` mode keeps multi-line snippets safe in chat apps.
- **Window / Process Filtering & Zero-Touch Sensitive App Guard**:
  - Match rules by window title, executable name (`exe:notepad.exe` or `code.exe`), `!` exclusion prefix, and comma/semicolon-separated conditions (e.g. `exe:notepad.exe, !Admin`).
  - Built-in **Auto-guard password apps** (enabled by default) short-circuits the keyboard hook before `ToUnicodeEx` and blocks hotkey/Spotlight text injection inside common password managers and Windows credential/lock prompts (KeePass, KeePass2, KeePassXC, 1Password, Bitwarden, Enpass, ProtonPass, NordPass, Keeper, CredentialUIBroker, LockApp, etc.), alongside a custom global excluded apps list.
- **Defense-in-Depth Security & Local Vault Encryption**:
  - **Minimal attack surface**: Only depends on Microsoft's `windows-sys` crate—no telemetry and zero user data sent (an optional startup check queries GitHub Releases after 5s to notify you of new versions, never downloads automatically, and can be toggled off in Preferences for 100% offline use).
  - Optional **Encrypt library (DPAPI)** encrypts `Data/library.dat`, automatic backups, and `Data/usage.dat` to the current Windows user account, volatile-zeroizing decrypted DPAPI buffers before freeing memory (exporting `.qkeys` warns that exports are plaintext for cross-PC portability).
  - Restoring `.qkeys` files inspects and lists risky executable/script/external-protocol `open` targets before import; executing high-risk `open` targets (including bare commands like `cmd`/`powershell`, `%ENV%` expansions, UNC paths, non-standard URI schemes, BiDi/RTLO spoofing, and script/image extensions) asks for confirmation by default (toggleable under **Preferences → Window, system & security**).
  - Hardened with `SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32)` anti-DLL-hijacking, an explicit `asInvoker` manifest, and a named single-instance mutex.
  - Fail-closed in-app auto-updater invokes PowerShell strictly from `System32`, enforces a strict GitHub Releases HTTPS host & redirect allowlist, verifies PE header, binary size bounds, and mandatory 64-hex SHA-256 checksums (`SHA256SUMS.txt`), and re-verifies SHA-256 right before self-replacement to prevent local TOCTOU tampering.
- **Multi-Monitor Spotlight Quick Search**: Press `Ctrl+Alt+Space` anywhere to summon a centered popup on the active monitor. Supports multi-term search (name, body, trigger, path/URL, group), pinned & frequency-ranked results, and live single-line preview.
- **Groups, Pinning & Priority Reordering**: Organize snippets with custom groups, pin favorites (`★`), and move items up/down to control matching priority.
- **System Integration**: Built-in **Launch at startup**, **Start minimized to tray** (`--minimized`), **Global pause hotkey**, tray **Pause for 5 / 15 min** auto-resume, live Windows Dark/Light theme tracking, and seamless mixed-DPI monitor switching.
- **Refined Native UI & 4 Flagship Themes**:
  - Procedural Retina-sharp aurora brand header, 3-tier surface hierarchy, soft feathered light-mode shadows & 1px dark-mode specular highlights, soft accent focus halos, translucent monospace keycap badges, auto-hiding 4px overlay scrollbars, live miniature-window theme cards, and rounded floating toasts.
  - Four curated low-saturation themes—**Obsidian**, **Midnight**, **Velvet**, and **Porcelain**—plus live **Follow system theme**.
  - Instant UI language switching (**简体中文 / 繁體中文 / English**) and 80%–140% live zoom.

### Themes

| Obsidian | Midnight | Velvet | Porcelain |
| :---: | :---: | :---: | :---: |
| ![Obsidian](assets/dusk.svg) | ![Midnight](assets/tide.svg) | ![Velvet](assets/rose.svg) | ![Porcelain](assets/daylight.svg) |

### Installation, Verification & Upgrade

1. Download `QuickKeys-*-windows-x64.zip` (or standalone `QuickKeys.exe`) and `SHA256SUMS.txt` from [GitHub Releases](https://github.com/Joshliew33/QuickKeys/releases).
2. *(Recommended)* Verify the SHA-256 checksum in PowerShell:
   ```powershell
   Get-FileHash .\QuickKeys.exe -Algorithm SHA256
   Get-Content .\SHA256SUMS.txt
   ```
3. Extract to any writable folder and double-click `QuickKeys.exe`.
4. **Windows SmartScreen notice**: Because the open-source binary is not signed with a commercial Authenticode certificate yet, Windows SmartScreen may prompt on first launch. After verifying the SHA-256 hash, choose **More info → Run anyway**.
5. **Data layout & upgrading**:
   - `Data/library.dat` — snippet & hotkey library (plaintext by default; encrypted when DPAPI is enabled)
   - `Data/library.ui` — theme, language, zoom, and window preferences
   - `Data/Backups/` — automatic backups and pre-restore snapshots
   - To upgrade manually, exit the running instance, keep your `Data/` folder, and replace `QuickKeys.exe`—or use the built-in updater in **Preferences → Check for Updates**.

### Main Window Shortcuts

- `Ctrl+Alt+Space`: Open Spotlight quick search from any app (customizable)
- `Ctrl+N` / `Ctrl+S` / `Ctrl+D` / `Ctrl+F`: New snippet / Save / Duplicate / Find
- `Ctrl+,`: Open Preferences
- `Ctrl + +` / `Ctrl + -` / `Ctrl + 0` (or `Ctrl + Wheel`): Zoom UI (80%–140%)

### FAQ

- **Why don't snippets trigger inside my password manager?**
  **Auto-guard password apps** is enabled by default to avoid interfering with KeePass, 1Password, Bitwarden, and Windows credential prompts. You can adjust this in Preferences.
- **How do I migrate to a new PC if DPAPI encryption is enabled?**
  DPAPI-encrypted files are bound to the current Windows user account. Before moving to another PC, export a portable `.qkeys` backup (or temporarily disable DPAPI encryption in Preferences).
- **How do I completely uninstall QuickKeys?**
  Disable **Launch at startup** in Preferences, exit QuickKeys, and delete the folder.

### Build from Source

Requires Rust stable, Windows SDK (`rc.exe`), and MSVC Build Tools:

```powershell
cargo test
cargo clippy --all-targets -- -D warnings
cargo build --release
```

### Security, Feedback & License

- **Changelog**: See [CHANGELOG.md](CHANGELOG.md)
- **Bug reports & feature requests**: Open an issue on [GitHub Issues](https://github.com/Joshliew33/QuickKeys/issues)
- **Security disclosures**: Please follow [SECURITY.md](SECURITY.md) instead of posting details publicly
- **Contributing**: See [CONTRIBUTING.md](CONTRIBUTING.md)
- **License**: Released under the [MIT License](LICENSE)
