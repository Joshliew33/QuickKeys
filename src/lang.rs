thread_local! {
    static LANG: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub fn index() -> usize {
    LANG.get()
}

#[cfg(any(windows, test))]
pub fn select(n: usize) {
    LANG.set(if n < 3 { n } else { 0 });
}

pub fn tr(s: &'static str) -> &'static str {
    let pair = match s {
        "无法启用输入触发串" => ["無法啟用輸入觸發串", "Cannot enable text triggers."],
        "语言 / Language" => ["語言 / Language", "Language / 语言"],
        "偏好设置" => ["偏好設置", "Preferences"],
        "外观主题" => ["外觀主題", "Theme"],
        "全局字号" => ["全局字號", "Text size"],
        "菜单、列表、标题和正文" => [
            "菜單、列表、標題和正文",
            "Menus, lists, headings and text",
        ],
        "窗口与输入" => ["窗口與輸入", "Window and input"],
        "窗口与系统" => ["窗口與系統", "Window and system"],
        "窗口与安全" => ["窗口與安全", "Window, system & security"],
        "全局快捷键与排除应用" => [
            "全局快捷鍵與排除應用",
            "Global hotkeys & excluded apps",
        ],
        "排除应用（进程名逗号分隔）" => [
            "排除應用（進程名逗號分隔）",
            "Excluded apps (comma-separated)",
        ],
        "排除应用（进程名逗号分隔，如 keepass.exe, 1password.exe）" => [
            "排除應用（進程名逗號分隔，如 keepass.exe, 1password.exe）",
            "Excluded apps (comma-separated, e.g. keepass.exe, 1password.exe)",
        ],
        "例如 keepass.exe, 1password.exe" => [
            "例如 keepass.exe, 1password.exe",
            "e.g. keepass.exe, 1password.exe",
        ],
        "例如 ==" => ["例如 ==", "e.g. =="],
        "留空不限，支持 exe:进程" => [
            "留空不限，支持 exe:進程",
            "Optional, supports exe:app",
        ],
        "如 工作 / 代码" => ["如 工作 / 代碼", "e.g. Work / Code"],
        "关于与更新" => ["關於與更新", "About & updates"],
        "便携版" => ["便攜版", "Portable"],
        "检查更新" => ["檢查更新", "Check updates"],
        "立即更新" => ["立即更新", "Update to"],
        "发布页" => ["發布頁", "Releases"],
        "正在检查或下载更新…" => ["正在檢查或下載更新…", "Update already in progress…"],
        "正在检查更新…" => ["正在檢查更新…", "Checking for updates…"],
        "正在下载更新并校验…" => ["正在下載更新並校驗…", "Downloading & verifying…"],
        "正在下载更新并校验 SHA-256…" => [
            "正在下載更新並校驗 SHA-256…",
            "Downloading & verifying SHA-256…",
        ],
        "已是最新版本" => ["已是最新版本", "Up to date"],
        "当前已是最新版本。" => ["當前已是最新版本。", "You are on the latest version."],
        "发现新版本" => ["發現新版本", "Update available"],
        "检查更新失败" => ["檢查更新失敗", "Update check failed"],
        "下载更新失败" => ["下載更新失敗", "Update download failed"],
        "安装更新失败" => ["安裝更新失敗", "Failed to apply update"],
        "正在应用更新" => ["正在應用更新", "Applying update"],
        "无法解析版本信息" => ["無法解析版本信息", "Cannot parse release info"],
        "未找到可下载的更新文件" => ["未找到可下載的更新文件", "No downloadable asset found"],
        "发布文件地址或校验文件未通过安全校验" => [
            "發布檔案地址或校驗檔案未通過安全校驗",
            "Release URL or checksum failed security validation",
        ],
        "本机加密失败，请检查系统安全服务状态。" => [
            "本機加密失敗，請檢查系統安全服務狀態。",
            "Local encryption failed. Check Windows security services.",
        ],
        "无法解密短语库：该文件由其他 Windows 账户加密或已损坏。" => [
            "無法解密短語庫：該檔案由其他 Windows 帳戶加密或已損壞。",
            "Cannot decrypt library: encrypted by another Windows account or corrupted.",
        ],
        "解密后的短语库编码无效。" => [
            "解密後的短語庫編碼無效。",
            "Decrypted library contains invalid UTF-8.",
        ],
        "短语库文件不是有效的 UTF-8 编码。" => [
            "短語庫檔案不是有效的 UTF-8 編碼。",
            "Library file is not valid UTF-8.",
        ],
        "点击录制搜索快捷键" => ["點擊錄製搜索快捷鍵", "Click to record"],
        "短语库" => ["短語庫", "Library"],
        "描述" => ["描述", "Description"],
        "快捷键" => ["快捷鍵", "Hotkey"],
        "触发串" => ["觸發串", "Trigger"],
        "窗口标题 · 留空不限" => ["窗口標題 · 留空不限", "Window title (optional)"],
        "窗口 / exe:进程 · !排除" => [
            "窗口 / exe:進程 · !排除",
            "Window / exe:app · !exclude",
        ],
        "分组（可选）" => ["分組（可選）", "Group (optional)"],
        "分组" => ["分組", "Group"],
        "分组 ▾" => ["分組 ▾", "Group ▾"],
        "分组筛选" => ["分組篩選", "Filter by group"],
        "全部分组" => ["全部分組", "All groups"],
        "仅显示置顶" => ["僅顯示置頂", "Pinned only"],
        "置顶" => ["置頂", "Pin"],
        "★ 置顶" => ["★ 置頂", "★ Pinned"],
        "☆ 置顶" => ["☆ 置頂", "☆ Pin"],
        "置顶 / 取消置顶" => ["置頂 / 取消置頂", "Pin / Unpin"],
        "上移条目" => ["上移條目", "Move up"],
        "下移条目" => ["下移條目", "Move down"],
        "已调整顺序。" => ["已調整順序。", "Order updated."],
        "已到边界" => ["已到邊界", "Already at boundary."],
        "发送预览" => ["發送預覽", "Preview"],
        "只读" => ["只讀", "Read only"],
        "QuickKeys   ·   快捷短语" => ["QuickKeys   ·   快捷短語", "QuickKeys   ·   Snippets"],
        "QuickKeys 便携版" => ["QuickKeys 便攜版", "QuickKeys Portable"],
        "检测到旧版 QuickKeys。将本机短语、快捷键及界面设置复制到便携文件夹吗？原文件将保留。选否使用示例，取消退出。" => [
            "檢測到舊版 QuickKeys。將本機短語、快捷鍵及界面設置複製到便攜文件夾嗎？原文件將保留。選否使用示例，取消退出。",
            "Existing QuickKeys data found. Copy your snippets, hotkeys, and UI settings into this portable folder? Original files remain untouched.",
        ],
        "暮光紫" => ["暮光紫", "Dusk"],
        "极光青" => ["極光青", "Tide"],
        "晚霞粉" => ["晚霞粉", "Rose"],
        "清昼白" => ["清晝白", "Daylight"],
        "曜石黑" => ["曜石黑", "Obsidian"],
        "深海墨" => ["深海墨", "Midnight"],
        "暮霭金" => ["暮靄金", "Velvet"],
        "云瓷白" => ["雲瓷白", "Porcelain"],
        "返回" => ["返回", "Back"],
        "重置" => ["重置", "Std"],
        "编辑" => ["編輯", "Edit"],
        "界面动画" => ["界面動畫", "Animations"],
        "记住窗口大小" => ["記住窗口大小", "Remember size"],
        "窗口置顶" => ["窗口置頂", "Always on top"],
        "额外放大正文" => ["額外放大正文", "Larger editor text"],
        "默认剪贴板粘贴" => ["默認剪貼板粘貼", "Paste by default"],
        "粘贴后默认恢复剪贴板" => [
            "粘貼後默認恢復剪貼板",
            "Restore clipboard by default",
        ],
        "跟随系统深浅色" => ["跟隨系統深淺色", "Follow system theme"],
        "启动时收起到托盘" => ["啓動時收起到托盤", "Start minimized to tray"],
        "开机自启动" => ["開機自啓動", "Launch at startup"],
        "敏感应用自动保护" => ["敏感應用自動保護", "Auto-guard password apps"],
        "本机加密短语库 (DPAPI)" => ["本機加密短語庫 (DPAPI)", "Encrypt library (DPAPI)"],
        "已启用敏感应用自动保护。" => [
            "已啓用敏感應用自動保護。",
            "Sensitive app protection enabled.",
        ],
        "已关闭敏感应用自动保护。" => [
            "已關閉敏感應用自動保護。",
            "Sensitive app protection disabled.",
        ],
        "已启用本机 DPAPI 加密保护。" => [
            "已啓用本機 DPAPI 加密保護。",
            "Local DPAPI encryption enabled.",
        ],
        "已切换为便携明文存储。" => [
            "已切換爲便攜明文存儲。",
            "Switched to portable plaintext storage.",
        ],
        "无法修改开机自启动设置" => [
            "無法修改開機自啓動設置",
            "Cannot update startup setting.",
        ],
        "已启用开机自启动。" => ["已啓用開機自啓動。", "Startup enabled."],
        "已关闭开机自启动。" => ["已關閉開機自啓動。", "Startup disabled."],
        "应用排除" => ["應用排除", "Save list"],
        "排除应用列表已保存。" => [
            "排除應用列表已保存。",
            "Excluded apps saved.",
        ],
        "还原窗口大小" => ["還原窗口大小", "Reset window"],
        "复制全文" => ["複製全文", "Copy all"],
        "已复制全文。" => ["已複製全文。", "Full text copied."],
        "设置" => ["設置", "Setup"],
        "操作" => ["操作", "Menu"],
        "搜索快捷键" => ["搜索快捷鍵", "Search key"],
        "暂停快捷键" => ["暫停快捷鍵", "Pause key"],
        "设置暂停快捷键" => ["設置暫停快捷鍵", "Set pause hotkey"],
        "搜索快捷键已更新。" => ["搜索快捷鍵已更新。", "Search hotkey updated."],
        "暂停快捷键已更新。" => ["暫停快捷鍵已更新。", "Pause hotkey updated."],
        "启用" => ["啓用", "On"],
        "运行" => ["運行", "Active"],
        "暂停" => ["暫停", "Paused"],
        "停用" => ["停用", "Off"],
        "托盘" => ["托盤", "Tray"],
        "退出" => ["退出", "Exit"],
        "新建短语" => ["新建短語", "New text"],
        "文件或网址" => ["文件或網址", "File / URL"],
        "全部" => ["全部", "All"],
        "短语" => ["短語", "Text"],
        "文件" => ["文件", "Files"],
        "搜索短语库" => ["搜索短語庫", "Search library"],
        "没有匹配的条目" => ["沒有匹配的條目", "No matching items"],
        "没有匹配的条目。\r\n试试其他关键词或切换分类。" => [
            "沒有匹配的條目。\r\n試試其他關鍵詞或切換分類。",
            "No matches.\r\nTry another search or category.",
        ],
        "未设置" => ["未設置", "None"],
        "启用此条" => ["啓用此條", "Enabled"],
        "收起选项  −" => ["收起選項  −", "Less  −"],
        "更多选项 ▾" => ["更多選項 ▾", "More options ▾"],
        "收起选项 ▴" => ["收起選項 ▴", "Less options ▴"],
        "发送" => ["發送", "Send"],
        "立即触发" => ["立即觸發", "Instant"],
        "区分大小写" => ["區分大小寫", "Match case"],
        "手动确认" => ["手動確認", "Confirm"],
        "删除结束符" => ["刪除結束符", "Drop end"],
        "词内触发" => ["詞內觸發", "In words"],
        "剪贴板粘贴" => ["剪貼板粘貼", "Paste"],
        "保留触发串" => ["保留觸發串", "Keep trigger"],
        "原样发送" => ["原樣發送", "Raw text"],
        "恢复剪贴板" => ["恢復剪貼板", "Restore clip"],
        "Shift+Enter" => ["Shift+Enter", "Shift+Enter"],
        "日期" => ["日期", "Date"],
        "时间" => ["時間", "Time"],
        "光标" => ["光標", "Cursor"],
        "剪贴板" => ["剪貼板", "Clipboard"],
        "选择文件…" => ["選擇文件…", "Browse…"],
        "预览" => ["預覽", "View"],
        "更多" => ["更多", "More"],
        "取消修改" => ["取消修改", "Revert"],
        "删除" => ["刪除", "Del"],
        "保存" => ["保存", "Save"],
        "录制快捷键" => ["錄製快捷鍵", "Set hotkey"],
        "已启用" => ["已啓用", "Active"],
        "已暂停" => ["已暫停", "Paused"],
        "QuickKeys 已恢复运行。" => ["QuickKeys 已恢復運行。", "QuickKeys resumed."],
        "QuickKeys 已暂停。" => ["QuickKeys 已暫停。", "QuickKeys paused."],
        "暂停 5 分钟" => ["暫停 5 分鐘", "Pause for 5 min"],
        "暂停 15 分钟" => ["暫停 15 分鐘", "Pause for 15 min"],
        "已临时暂停 5 分钟。" => ["已臨時暫停 5 分鐘。", "Paused for 5 minutes."],
        "已临时暂停 15 分钟。" => ["已臨時暫停 15 分鐘。", "Paused for 15 minutes."],
        "临时暂停结束，已自动恢复。" => [
            "臨時暫停結束，已自動恢復。",
            "Temporary pause ended. QuickKeys resumed.",
        ],
        "该组合键已在使用，请换一个。" => [
            "該組合鍵已在使用，請換一個。",
            "This hotkey is already taken.",
        ],
        "搜索快捷键不能为空" => ["搜索快捷鍵不能爲空", "A search hotkey is required."],
        "点击保存后生效。" => ["點擊保存後生效。", "Save to apply."],
        "有未保存的修改。放弃这些修改吗？" => [
            "有未保存的修改。放棄這些修改嗎？",
            "Discard unsaved changes?",
        ],
        "快捷短语" => ["快捷短語", "Snippet"],
        "选择文件或粘贴网址，然后保存。" => [
            "選擇文件或粘貼網址，然後保存。",
            "Choose a file or paste a URL, then save.",
        ],
        "描述留空时，自动使用正文首行。" => [
            "描述留空時，自動使用正文首行。",
            "Leave blank to use the first line.",
        ],
        "请先填写内容" => ["請先填寫內容", "Enter some content."],
        "请只填写一个路径或网址" => [
            "請只填寫一個路徑或網址",
            "Enter a single path or URL.",
        ],
        "请填写不含 | 的名称" => [
            "請填寫不含 | 的名稱",
            "Enter a name without a vertical bar.",
        ],
        "触发串请使用最多 64 个英文、数字或半角符号，不含空格。" => [
            "觸發串請使用最多 64 個英文、數字或半角符號，不含空格。",
            "Use up to 64 printable ASCII characters without spaces.",
        ],
        "输入触发串仅适用于短语。" => [
            "輸入觸發串僅適用於短語。",
            "Only snippets support text triggers.",
        ],
        "未保存" => ["未保存", "Edited"],
        "已保存" => ["已保存", "Saved"],
        "新建" => ["新建", "New"],
        "设置已保存。" => ["設置已保存。", "Settings saved."],
        "请先选择一个条目。" => ["請先選擇一個條目。", "Select an item first."],
        "请先保存新条目。" => ["請先保存新條目。", "Save the new item first."],
        "副本已清除快捷键和触发串，保存后新增。" => [
            "副本已清除快捷鍵和觸發串，保存後新增。",
            "Hotkey and trigger cleared. Save to add the copy.",
        ],
        "复制失败" => ["複製失敗", "Copy failed."],
        "已复制正文。" => ["已複製正文。", "Text copied."],
        "请按组合键…" => ["請按組合鍵…", "Press keys…"],
        "按组合键或 F1–F11，Esc 取消，退格清除。" => [
            "按組合鍵或 F1–F11，Esc 取消，退格清除。",
            "Press a shortcut or F1–F11. Esc cancels, Backspace clears.",
        ],
        "勾选「恢复剪贴板」可在粘贴后还原原剪贴板内容。" => [
            "勾選「恢復剪貼板」可在粘貼後還原原剪貼板內容。",
            "Enable 'Restore clip' to preserve your previous clipboard after pasting.",
        ],
        "展开选项  ＋" => ["展開選項  ＋", "More  +"],
        "发送方式已更改，点击保存后生效。" => [
            "發送方式已更改，點擊保存後生效。",
            "Send mode changed. Save to apply.",
        ],
        "已复制" => ["已複製", "Copied"],
        "剪贴板忙，请重试。" => ["剪貼板忙，請重試。", "Clipboard busy. Try again."],
        "无法复制" => ["無法複製", "Cannot copy."],
        "请选择 UTF-8 编码的文本文件" => [
            "請選擇 UTF-8 編碼的文本文件",
            "Choose a UTF-8 text file.",
        ],
        "请选择小于 900 KB 的纯文本文件" => [
            "請選擇小於 900 KB 的純文本文件",
            "Choose a text file under 900 KB.",
        ],
        "确定删除这条规则？" => ["確定刪除這條規則？", "Delete this rule?"],
        "请检查快捷键是否已被其他规则使用，以及名称和内容是否有效。" => [
            "請檢查快捷鍵是否已被其他規則使用，以及名稱和內容是否有效。",
            "Check for duplicate hotkeys or invalid names and content.",
        ],
        "相同窗口下已有这个触发串，请更换或停用旧条目。" => [
            "相同窗口下已有這個觸發串，請更換或停用舊條目。",
            "Trigger already used in this window. Change it or disable the other rule.",
        ],
        "已保存，但触发串与已有立即触发条目存在前缀重叠。" => [
            "已保存，但觸發串與已有立即觸發條目存在前綴重疊。",
            "Saved, but this trigger overlaps an instant trigger prefix.",
        ],
        "已保存，立即生效。" => ["已保存，立即生效。", "Saved and applied."],
        "已删除。" => ["已刪除。", "Deleted."],
        "请使用 .qkeys 文件" => ["請使用 .qkeys 文件", "Choose a .qkeys file."],
        "已导出已保存的短语库。" => [
            "已導出已保存的短語庫。",
            "Saved library exported.",
        ],
        "恢复短语库" => ["恢復短語庫", "Restore library"],
        "短语库已恢复。" => ["短語庫已恢復。", "Library restored."],
        "打开文件或网址" => ["打開文件或網址", "Open file or URL"],
        "编辑工具" => ["編輯工具", "Tools"],
        "发送方式" => ["發送方式", "Send mode"],
        "快捷操作" => ["快捷操作", "Actions"],
        "新建短语\tCtrl+N" => ["新建短語\tCtrl+N", "New text\tCtrl+N"],
        "保存\tCtrl+S" => ["保存\tCtrl+S", "Save\tCtrl+S"],
        "创建副本\tCtrl+D" => ["創建副本\tCtrl+D", "Duplicate\tCtrl+D"],
        "复制正文" => ["複製正文", "Copy text"],
        "查找\tCtrl+F" => ["查找\tCtrl+F", "Find\tCtrl+F"],
        "清空搜索" => ["清空搜索", "Clear search"],
        "导出短语库" => ["導出短語庫", "Export library"],
        "插入日期时间 {datetime}" => [
            "插入日期時間 {datetime}",
            "Insert {datetime}",
        ],
        "插入星期 {weekday}" => ["插入星期 {weekday}", "Insert {weekday}"],
        "插入换行" => ["插入換行", "New line"],
        "插入制表符" => ["插入製表符", "Insert tab"],
        "插入文本文件" => ["插入文本文件", "Insert text file"],
        "全选正文" => ["全選正文", "Select all"],
        "撤销输入" => ["撤銷輸入", "Undo"],
        "键盘输入" => ["鍵盤輸入", "Type"],
        "原样键入" => ["原樣鍵入", "Type raw text"],
        "原样粘贴" => ["原樣粘貼", "Paste raw text"],
        "打开 QuickKeys" => ["打開 QuickKeys", "Open QuickKeys"],
        "暂停全部快捷键" => ["暫停全部快捷鍵", "Pause hotkeys"],
        "启用全部快捷键" => ["啓用全部快捷鍵", "Enable hotkeys"],
        "退出 QuickKeys" => ["退出 QuickKeys", "Exit QuickKeys"],
        "QuickKeys · 已启用" => ["QuickKeys · 已啓用", "QuickKeys · Active"],
        "QuickKeys · 已暂停" => ["QuickKeys · 已暫停", "QuickKeys · Paused"],
        "焦点已改变或按键未松开，取消输入" => [
            "焦點已改變或按鍵未鬆開，取消輸入",
            "Input cancelled. Focus changed or keys are still held.",
        ],
        "输入失败或不完整" => ["輸入失敗或不完整", "Input failed or incomplete."],
        "↑ ↓ 选择      Enter 执行      Esc 取消" => [
            "↑ ↓ 選擇      Enter 執行      Esc 取消",
            "↑ ↓ Select      Enter Run      Esc Cancel",
        ],
        "托盘暂不可用，关闭时会最小化。" => [
            "托盤暫不可用，關閉時會最小化。",
            "Tray unavailable. Closing will minimize the window.",
        ],
        "请先切换到要输入文字的应用，例如记事本。" => [
            "請先切換到要輸入文字的應用，例如記事本。",
            "Switch to the target app first.",
        ],
        "空格" => ["空格", "Space"],
        "没有可用规则" => ["沒有可用規則", "No rules available."],
        "规则已变化" => ["規則已變化", "Rules changed."],
        "请选择要删除的规则" => ["請選擇要刪除的規則", "Select a rule to delete."],
        "短语库文件过大，已取消读取。" => [
            "短語庫檔案過大，已取消讀取。",
            "Library file is too large to load.",
        ],
        "目标路径包含非法控制字符，已阻止打开。" => [
            "目標路徑包含非法控制字元，已阻止打開。",
            "Target path contains invalid control characters and was blocked.",
        ],
        "启动时自动检查更新" => [
            "啓動時自動檢查更新",
            "Auto-check updates on startup",
        ],
        "已启用启动时自动检查更新。" => [
            "已啓用啓動時自動檢查更新。",
            "Startup update check enabled.",
        ],
        "已关闭启动时自动检查更新。" => [
            "已關閉啓動時自動檢查更新。",
            "Startup update check disabled.",
        ],
        "启动程序前安全确认" => [
            "啓動程式前安全確認",
            "Confirm before launching apps",
        ],
        "已启用启动程序前安全确认。" => [
            "已啓用啓動程式前安全確認。",
            "Security confirmation before launching apps enabled.",
        ],
        "已关闭启动程序前安全确认。" => [
            "已關閉啓動程式前安全確認。",
            "Security confirmation before launching apps disabled.",
        ],
        "发送文件" => ["傳送檔案", "Send files"],
        "自动回车发送" => ["自動回車傳送", "Auto-Enter"],
        "添加文件…" => ["新增檔案…", "Add files…"],
        "每行一个文件路径，可附带文字行；按快捷键依次发送。" => [
            "每行一個檔案路徑，可附帶文字行；按快捷鍵依序傳送。",
            "One file path per line plus optional message lines; hotkey sends them in order.",
        ],
        "请至少添加一个文件路径（可点击「添加文件…」）" => [
            "請至少新增一個檔案路徑（可點擊「新增檔案…」）",
            "Add at least one file path (click 'Add files…').",
        ],
        "输入触发串仅适用于短语或发送文件。" => [
            "輸入觸發串僅適用於短語或傳送檔案。",
            "Only snippets and send-file rules support text triggers.",
        ],
        "请先添加文件路径或附带文字。" => [
            "請先新增檔案路徑或附帶文字。",
            "Add file paths or message text first.",
        ],
        "文字" => ["文字", "Text"],
        "点击设置快捷键" => ["點擊設置快捷鍵", "Click to set hotkey"],
        "点击设置暂停键" => ["點擊設置暫停鍵", "Click to set pause key"],
        "请直接按键…" => ["請直接按鍵…", "Press a key…"],
        "请直接按下快捷键（支持 F1–F11 或 Ctrl/Alt/Shift + 字母/数字）；Esc 取消，退格/Del 清除" => [
            "請直接按下快捷鍵（支援 F1–F11 或 Ctrl/Alt/Shift + 字母/數字）；Esc 取消，退格/Del 清除",
            "Press F1–F11 or Ctrl/Alt/Shift + key. Esc cancels, Backspace/Del clears.",
        ],
        "已取消快捷键设置。" => ["已取消快捷鍵設置。", "Hotkey recording cancelled."],
        "已清除快捷键，点击「保存」生效。" => [
            "已清除快捷鍵，點擊「保存」生效。",
            "Hotkey cleared. Click Save to apply.",
        ],
        "已清除暂停快捷键。" => ["已清除暫停快捷鍵。", "Pause hotkey cleared."],
        "F12 为 Windows 系统保留键，请改用 F1–F11 或组合键。" => [
            "F12 為 Windows 系統保留鍵，請改用 F1–F11 或組合鍵。",
            "F12 is reserved by Windows. Use F1–F11 or a modifier combo.",
        ],
        "单个按键容易误触，请搭配 Ctrl / Alt / Shift（如 Alt+1），或直接按 F1–F11。" => [
            "單個按鍵容易誤觸，請搭配 Ctrl / Alt / Shift（如 Alt+1），或直接按 F1–F11。",
            "Single keys trigger accidentally. Combine with Ctrl/Alt/Shift (e.g. Alt+1) or press F1–F11.",
        ],
        "暂不支持该按键，请使用 F1–F11 或 Ctrl / Alt / Shift + 字母/数字/空格。" => [
            "暫不支援該按鍵，請使用 F1–F11 或 Ctrl / Alt / Shift + 字母/數字/空格。",
            "Key not supported. Use F1–F11 or Ctrl/Alt/Shift + letter/number/Space.",
        ],
        "快速选择快捷键" => ["快速選擇快捷鍵", "Quick pick hotkey"],
        "键盘按一下设置…" => ["鍵盤按一下設置…", "Press a key on keyboard…"],
        "单键直按" => ["單鍵直按", "Single key"],
        "清除快捷键" => ["清除快捷鍵", "Clear hotkey"],
        "「文件或网址」仅支持单个路径；如需发送多个文件和文字，请点击左侧纸飞机图标新建「发送文件」。" => [
            "「文件或網址」僅支援單個路徑；如需傳送多個檔案和文字，請點擊左側紙飛機圖示新建「傳送檔案」。",
            "File / URL only supports a single path. Click the paper-plane icon to create a 'Send files' rule for multiple files + text.",
        ],
        "可继续添加文件或换行写附带文字，点击「保存」生效。" => [
            "可繼續新增檔案或換行寫附帶文字，點擊「保存」生效。",
            "Add more files or type message lines below, then click Save.",
        ],
        "界面与窗口" => ["介面與視窗", "Window & Display"],
        "输入与系统" => ["輸入與系統", "Input & System"],
        "隐私与安全" => ["隱私與安全", "Privacy & Security"],
        "开启开关滑动、按钮悬停等流畅过渡动画；关闭后界面切换更直接省资源。" => [
            "開啟開關滑動、按鈕懸停等流暢過渡動畫；關閉後介面切換更直接省資源。",
            "Enable smooth toggle and hover animations. Disable for instant transitions.",
        ],
        "自动跟随 Windows 系统的浅色 / 深色模式切换主题。" => [
            "自動跟隨 Windows 系統的淺色 / 深色模式切換主題。",
            "Automatically switch theme to match Windows Light / Dark mode.",
        ],
        "单独加大正文输入框的字号，编辑较长内容时更清晰。" => [
            "單獨加大正文輸入框的字號，編輯較長內容時更清晰。",
            "Use a larger font size in the editor body for easier reading.",
        ],
        "让 QuickKeys 主窗口始终显示在其他软件窗口最前面。" => [
            "讓 QuickKeys 主視窗始終顯示在其他軟體視窗最前面。",
            "Keep the QuickKeys window floating above other windows.",
        ],
        "下次打开主窗口时自动恢复上次调整好的窗口大小。" => [
            "下次打開主視窗時自動恢復上次調整好的視窗大小。",
            "Restore your last resized window dimensions on next launch.",
        ],
        "一键将主窗口尺寸恢复为默认大小。" => [
            "一鍵將主視窗尺寸恢復為預設大小。",
            "Reset the main window back to its default size.",
        ],
        "新建短语时默认采用「剪贴板粘贴」方式发送，速度快且不易受输入法影响。" => [
            "新建短語時預設採用「剪貼板貼上」方式傳送，速度快且不易受輸入法影響。",
            "Default new snippets to paste via clipboard—faster and unaffected by IMEs.",
        ],
        "新建短语或发送文件时默认开启：粘贴发送后自动还原你原来剪贴板里的文字。" => [
            "新建短語或傳送檔案時預設開啟：貼上傳送後自動還原你原來剪貼板裡的文字。",
            "Default new rules to restore your previous clipboard text after pasting.",
        ],
        "启动 QuickKeys 时直接收起到右下角系统托盘，不主动弹出主窗口。" => [
            "啟動 QuickKeys 時直接收起到右下角系統托盤，不主動彈出主視窗。",
            "Start hidden in the system tray without opening the main window.",
        ],
        "登录 Windows 时自动在后台启动 QuickKeys。" => [
            "登入 Windows 時自動在背景啟動 QuickKeys。",
            "Automatically launch QuickKeys in the background when Windows starts.",
        ],
        "进入密码管理器（如 KeePass、1Password、Bitwarden）或系统密码框时自动暂停监控与输入。" => [
            "進入密碼管理器（如 KeePass、1Password、Bitwarden）或系統密碼框時自動暫停監控與輸入。",
            "Pause typing triggers and text injection inside password managers and Windows credential prompts.",
        ],
        "使用当前 Windows 账户加密本地短语库与自动备份，其他账户或电脑无法直接查看。" => [
            "使用目前 Windows 帳戶加密本機短語庫與自動備份，其他帳戶或電腦無法直接查看。",
            "Encrypt your local library and backups to your current Windows account using DPAPI.",
        ],
        "通过快捷键启动 .exe、脚本或外部协议前弹窗二次确认；关闭后直接启动。" => [
            "透過快捷鍵啟動 .exe、腳本或外部協議前彈窗二次確認；關閉後直接啟動。",
            "Ask for confirmation before launching executables, scripts, or external protocols.",
        ],
        "启动 5 秒后静默检查一次新版本并提醒（不会自动下载）；关闭后完全离线运行。" => [
            "啟動 5 秒後靜默檢查一次新版本並提醒（不會自動下載）；關閉後完全離線運行。",
            "Silently check GitHub Releases 5s after launch and notify you (never downloads automatically).",
        ],
        "新建快捷短语：设置快捷键或触发串，一键输出常用文字。" => [
            "新建快捷短語：設定快捷鍵或觸發串，一鍵輸出常用文字。",
            "New text snippet: output frequent text via hotkey or text trigger.",
        ],
        "新建「发送文件」：按快捷键向微信、QQ 等聊天窗口依次发送多个文件和文字。" => [
            "新建「傳送檔案」：按快捷鍵向微信、QQ 等聊天視窗依序傳送多個檔案和文字。",
            "New Send Files rule: paste & send multiple local files and text into chat apps.",
        ],
        "新建「文件或网址」：按快捷键直接打开单个本地文件、软件或网页。" => [
            "新建「文件或網址」：按快捷鍵直接打開單個本機檔案、軟體或網頁。",
            "New File / URL rule: launch a local file, app, or webpage via hotkey.",
        ],
        "快速挑选未占用的常用快捷键，或一键清除当前快捷键。" => [
            "快速挑選未佔用的常用快捷鍵，或一鍵清除目前快捷鍵。",
            "Quickly pick an unused common hotkey or clear the current one.",
        ],
        "发送文件和文字时，每粘贴一项后自动按回车发送；关闭则只粘贴不回车。" => [
            "傳送檔案和文字時，每貼上一項後自動按回車傳送；關閉則只貼上不回車。",
            "Automatically press Enter after each pasted file/message; turn off to paste without sending.",
        ],
        "输完触发串最后一个字符立刻展开，不需要再按空格或回车。" => [
            "輸完觸發串最後一個字元立刻展開，不需要再按空格或回車。",
            "Expand immediately after the last trigger character without pressing Space or Enter.",
        ],
        "触发串严格区分英文字母大小写。" => [
            "觸發串嚴格區分英文字母大小寫。",
            "Match uppercase and lowercase letters strictly.",
        ],
        "执行前先弹窗询问，点「是」后才会发送或打开。" => [
            "執行前先彈窗詢問，點「是」後才會傳送或打開。",
            "Ask for confirmation before running this rule.",
        ],
        "非立即触发时，展开后自动删掉触发末尾输入的空格或标点。" => [
            "非立即觸發時，展開後自動刪掉觸發末尾輸入的空格或標點。",
            "Remove the trailing Space/punctuation that triggered expansion.",
        ],
        "紧跟在其他字母或数字后面输入触发串也能生效，无需前面留空格。" => [
            "緊跟在其他字母或數字後面輸入觸發串也能生效，無需前面留空格。",
            "Trigger even inside a word without a leading space.",
        ],
        "通过剪贴板 Ctrl+V 粘贴发送，适合长文本或防输入法错乱。" => [
            "透過剪貼板 Ctrl+V 貼上傳送，適合長文字或防輸入法錯亂。",
            "Send via Ctrl+V clipboard paste—fast and IME-safe.",
        ],
        "展开短语时保留刚输入的触发串，不自动退格删除。" => [
            "展開短語時保留剛輸入的觸發串，不自動退格刪除。",
            "Keep the typed trigger characters instead of backspacing them.",
        ],
        "不解析 {date}、{time}、{clipboard} 等变量，按原文原样发送。" => [
            "不解析 {date}、{time}、{clipboard} 等變數，按原文原樣傳送。",
            "Send text literally without expanding {date}, {time}, or {clipboard} variables.",
        ],
        "粘贴发送完成后，自动把剪贴板恢复成你原本复制的内容。" => [
            "貼上傳送完成後，自動把剪貼板恢復成你原本複製的內容。",
            "Restore your original clipboard content after pasting.",
        ],
        "键盘输入换行时改发 Shift+Enter，避免在聊天软件里提前发出去。" => [
            "鍵盤輸入換行時改發 Shift+Enter，避免在聊天軟體裡提前發出去。",
            "Use Shift+Enter for line breaks when typing so chat apps don't send early.",
        ],
        "点击设置全局快捷搜索（Spotlight）的唤出快捷键。" => [
            "點擊設定全域快捷搜尋（Spotlight）的喚出快捷鍵。",
            "Click to set the global Spotlight quick-search hotkey.",
        ],
        "点击设置一键暂停或恢复全部快捷键的全局组合键。" => [
            "點擊設定一鍵暫停或恢復全部快捷鍵的全域組合鍵。",
            "Click to set a global hotkey that pauses or resumes all rules.",
        ],
        "保存上方排除应用列表，在这些软件中将自动禁用触发串与文本输入。" => [
            "儲存上方排除應用清單，在這些軟體中將自動停用觸發串與文字輸入。",
            "Save the excluded apps list above to disable triggers inside those apps.",
        ],
        "立即检查 GitHub Releases 是否有新版本。" => [
            "立即檢查 GitHub Releases 是否有新版本。",
            "Check GitHub Releases for a newer version now.",
        ],
        "打开发布页，或在发现新版本时一键校验 SHA-256 并热升级。" => [
            "打開發布頁，或在發現新版本時一鍵校驗 SHA-256 並熱升級。",
            "Open GitHub Releases, or download and apply an available SHA-256 verified update.",
        ],
        "显示全部规则（短语、发送文件和打开文件/网址）。" => [
            "顯示全部規則（短語、傳送檔案和打開檔案/網址）。",
            "Show all rules (snippets, send files, and open file/URL).",
        ],
        "只显示文字快捷短语规则。" => [
            "只顯示文字快捷短語規則。",
            "Show text snippet rules only.",
        ],
        "只显示「发送文件」和「文件或网址」规则。" => [
            "只顯示「傳送檔案」和「檔案或網址」規則。",
            "Show Send Files and File / URL rules only.",
        ],
        "按自定义分组或置顶状态筛选列表。" => [
            "按自訂分組或置頂狀態篩選清單。",
            "Filter rules by custom group or pinned status.",
        ],
        "打开偏好设置：调整主题、语言、字号、安全选项与检查更新（Ctrl+,）。" => [
            "打開偏好設定：調整主題、語言、字號、安全選項與檢查更新（Ctrl+,）。",
            "Open Preferences: theme, language, text size, security & updates (Ctrl+,).",
        ],
        "打开快捷操作菜单：调整顺序、创建副本、导出或恢复短语库。" => [
            "打開快捷操作選單：調整順序、建立副本、匯出或恢復短語庫。",
            "Open Actions menu: reorder, duplicate, export, or restore your library.",
        ],
        "隐藏主窗口到右下角系统托盘，继续在后台响应快捷键。" => [
            "隱藏主視窗到右下角系統托盤，繼續在背景回應快捷鍵。",
            "Minimize to the system tray and keep running in the background.",
        ],
        "完全退出 QuickKeys，停止后台快捷键与触发串监听。" => [
            "完全退出 QuickKeys，停止背景快捷鍵與觸發串監聽。",
            "Exit QuickKeys completely and stop all hotkeys and text triggers.",
        ],
        "置顶后在快捷搜索和置顶筛选中优先显示。" => [
            "置頂後在快捷搜尋和置頂篩選中優先顯示。",
            "Pin this rule so it ranks first in Spotlight search and Pinned filter.",
        ],
        "一键暂停或恢复全部全局快捷键与输入触发串。" => [
            "一鍵暫停或恢復全部全域快捷鍵與輸入觸發串。",
            "Pause or resume all global hotkeys and text triggers.",
        ],
        "点击后直接按键盘设置快捷键（支持 F1–F11 或组合键）；再点一次或按 Esc 取消。" => [
            "點擊後直接按鍵盤設定快捷鍵（支援 F1–F11 或組合鍵）；再點一次或按 Esc 取消。",
            "Click then press F1–F11 or a modifier combo to assign; click again or press Esc to cancel.",
        ],
        "在光标处插入 {date}，发送时自动替换为当天日期。" => [
            "在游標處插入 {date}，傳送時自動替換為當天日期。",
            "Insert {date} to automatically expand to today's date.",
        ],
        "在光标处插入 {time}，发送时自动替换为当前时间。" => [
            "在游標處插入 {time}，傳送時自動替換為目前時間。",
            "Insert {time} to automatically expand to the current time.",
        ],
        "在光标处插入 {cursor}，展开后光标会自动移回这个位置方便继续输入。" => [
            "在游標處插入 {cursor}，展開後游標會自動移回這個位置方便繼續輸入。",
            "Insert {cursor} to reposition the caret back here after expansion.",
        ],
        "在光标处插入 {clipboard}，发送时自动嵌入当前剪贴板里的文字。" => [
            "在游標處插入 {clipboard}，傳送時自動嵌入目前剪貼板裡的文字。",
            "Insert {clipboard} to include your current clipboard text on send.",
        ],
        "切换发送方式：键盘输入、剪贴板粘贴、原样键入或原样粘贴。" => [
            "切換傳送方式：鍵盤輸入、剪貼板貼上、原樣鍵入或原樣貼上。",
            "Choose how this snippet is sent: type, paste, raw type, or raw paste.",
        ],
        "查看实际发送效果（解析日期时间变量，或预览「发送文件」的分步顺序与文件状态）。" => [
            "檢視實際傳送效果（解析日期時間變數，或預覽「傳送檔案」的分步順序與檔案狀態）。",
            "Preview the expanded output or the step-by-step Send Files sequence and file status.",
        ],
        "更多编辑工具：插入日期时间、星期、换行、制表符、读取文本文件等。" => [
            "更多編輯工具：插入日期時間、星期、換行、製表符、讀取文字檔等。",
            "More editor tools: insert datetime, weekday, newline, tab, or load a text file.",
        ],
        "可按住 Ctrl 一次多选多个文件加入发送列表，下方可直接换行写附带文字。" => [
            "可按住 Ctrl 一次多選多個檔案加入傳送清單，下方可直接換行寫附帶文字。",
            "Hold Ctrl to pick multiple files at once; type optional message lines below.",
        ],
        "选择一个本地文件或程序，按快捷键即可快速打开。" => [
            "選擇一個本機檔案或程式，按快捷鍵即可快速打開。",
            "Choose a local file or app to launch with this hotkey.",
        ],
        "展开或收起更多高级触发与发送选项。" => [
            "展開或收起更多進階觸發與傳送選項。",
            "Expand or collapse advanced trigger and send options.",
        ],
        "控制这条规则是否生效；关闭后保留内容但不会触发。" => [
            "控制這條規則是否生效；關閉後保留內容但不會觸發。",
            "Enable or disable this rule without deleting it.",
        ],
        "删除当前选中的这条规则（删除前会弹窗确认）。" => [
            "刪除目前選中的這條規則（刪除前會彈窗確認）。",
            "Delete the selected rule (asks for confirmation first).",
        ],
        "放弃本次未保存的改动，还原为上次保存的内容。" => [
            "放棄本次未儲存的改動，還原為上次儲存的內容。",
            "Discard unsaved edits and revert to the last saved version.",
        ],
        "保存当前规则修改并立即生效（Ctrl+S）。" => [
            "儲存目前規則修改並立即生效（Ctrl+S）。",
            "Save changes and apply immediately (Ctrl+S).",
        ],
        _ => return s,
    };
    match index() {
        0 => s,
        i => pair[i - 1],
    }
}

#[cfg(any(windows, test))]
pub fn saved(data: &str) -> usize {
    data.split_whitespace()
        .nth(3)
        .and_then(|n| n.parse().ok())
        .filter(|n: &usize| *n < 3)
        .unwrap_or(0)
}

#[test]
fn languages() {
    assert_eq!(saved("3 800 600"), 0);
    assert_eq!(saved("3 800 600 9"), 0);
    select(saved("3 800 600 1"));
    assert_eq!(tr("设置"), "設置");
    select(2);
    assert_eq!(tr("设置"), "Setup");
    assert_eq!(tr("云瓷白"), "Porcelain");
    assert_eq!(tr("曜石黑"), "Obsidian");
    select(0);
    assert_eq!(tr("设置"), "设置");
}
