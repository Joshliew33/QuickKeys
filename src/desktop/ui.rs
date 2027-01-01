use super::*;
use std::{fs, path::PathBuf};
use windows_sys::Win32::{
    System::{LibraryLoader::GetModuleHandleW, Registry::*},
    UI::Controls::Dialogs::*,
};

pub static RESTART: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub const RECREATE: u32 = WM_APP + 4;
pub const EVENT: u32 = WM_APP + 1;

const RUN_SUBKEY: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: *const u16 = w!("QuickKeys");

fn autostart_enabled() -> bool {
    unsafe {
        let mut key: HKEY = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut key) != 0 {
            return false;
        }
        let mut size: u32 = 0;
        let ok = RegQueryValueExW(
            key,
            RUN_VALUE,
            null_mut(),
            null_mut(),
            null_mut(),
            &mut size,
        ) == 0;
        RegCloseKey(key);
        ok && size > 2
    }
}

fn set_autostart(enable: bool) -> Result<(), String> {
    unsafe {
        let mut key: HKEY = null_mut();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            RUN_SUBKEY,
            0,
            null(),
            0,
            KEY_WRITE,
            null(),
            &mut key,
            null_mut(),
        ) != 0
        {
            return Err(crate::lang::tr("无法修改开机自启动设置").into());
        }
        let res = if enable {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let exe_str = exe.to_string_lossy();
            if exe_str.contains('"') || exe_str.chars().any(char::is_control) {
                RegCloseKey(key);
                return Err(crate::lang::tr("无法修改开机自启动设置").into());
            }
            let cmd = format!("\"{exe_str}\" --minimized");
            let buf = wide(&cmd);
            RegSetValueExW(
                key,
                RUN_VALUE,
                0,
                REG_SZ,
                buf.as_ptr().cast(),
                (buf.len() * 2) as u32,
            )
        } else {
            let code = RegDeleteValueW(key, RUN_VALUE);
            if code == 2 { 0 } else { code }
        };
        RegCloseKey(key);
        if res == 0 {
            Ok(())
        } else {
            Err(crate::lang::tr("无法修改开机自启动设置").into())
        }
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        if m != 0 && m == RESTART.load(std::sync::atomic::Ordering::Relaxed) {
            PostMessageW(h, RECREATE, 0, 0);
            return 0;
        }
        if m == WM_ACTIVATEAPP && w == 0 {
            night::hide_tip(h);
            PostMessageW(h, WM_APP + 5, 0, 0);
        }
        if let Some(v) = night::paint(h, m, w, l, false) {
            return v;
        }
        if m == WM_TIMER && w == 94 {
            KillTimer(h, 94);
            PostMessageW(h, EVENT, 94, 0);
            return 0;
        }
        if m == WM_TIMER && w == 95 {
            KillTimer(h, 95);
            PostMessageW(h, EVENT, 123, 0);
            return 0;
        }
        if m == WM_TIMER && w == 97 {
            KillTimer(h, 97);
            PostMessageW(h, EVENT, 127, 0);
            return 0;
        }
        match m {
            WM_SETTINGCHANGE => {
                PostMessageW(h, EVENT, 125, 0);
                0
            }
            WM_DPICHANGED => {
                let suggested = &*(l as *const RECT);
                SetWindowPos(
                    h,
                    null_mut(),
                    suggested.left,
                    suggested.top,
                    suggested.right - suggested.left,
                    suggested.bottom - suggested.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
                night::sync_dpi(h);
                PostMessageW(h, EVENT, 126, 0);
                0
            }
            WM_GETMINMAXINFO => {
                let mut a = RECT {
                    left: 0,
                    top: 0,
                    right: layout::MIN[0],
                    bottom: layout::MIN[1],
                };
                AdjustWindowRect(&mut a, WS_OVERLAPPEDWINDOW, 0);
                (*(l as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                    x: a.right - a.left,
                    y: a.bottom - a.top,
                };
                0
            }
            WM_VSCROLL => {
                night::page_scroll(h, w & 65535);
                0
            }
            WM_MOUSEWHEEL => {
                night::page_scroll(h, usize::from(((w >> 16) as i16) < 0));
                0
            }
            WM_MOUSEHWHEEL => 0,
            WM_SIZE => {
                if w != SIZE_MINIMIZED as usize {
                    night::reflow(h);
                }
                0
            }
            tray::CALLBACK => {
                match l as u32 {
                    WM_LBUTTONUP => {
                        PostMessageW(h, EVENT, 18, 0);
                    }
                    WM_RBUTTONUP => {
                        PostMessageW(h, EVENT, 19, 0);
                    }
                    0x0405 => {
                        // NIN_BALLOONUSERCLICK: open settings page to show the update action
                        PostMessageW(h, EVENT, 18, 0);
                        PostMessageW(h, EVENT, 50, 0);
                    }
                    _ => {}
                }
                0
            }
            WM_COMMAND => {
                PostMessageW(h, EVENT, w, l);
                0
            }
            WM_EXITSIZEMOVE => {
                PostMessageW(h, EVENT, 59, 0);
                0
            }
            WM_CLOSE => {
                PostMessageW(h, EVENT, 13, 0);
                0
            }
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RuleKind {
    Text,
    Open,
    SendFile,
}

impl RuleKind {
    fn from_action(a: &Action) -> Self {
        match a {
            Action::Text(_) => Self::Text,
            Action::Open(_) => Self::Open,
            Action::SendFile(_) => Self::SendFile,
        }
    }

    fn view_mode(self) -> u8 {
        match self {
            Self::Text => 0,
            Self::Open => 1,
            Self::SendFile => 2,
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Text => "快捷短语",
            Self::Open => "文件或网址",
            Self::SendFile => "发送文件",
        }
    }
}

pub struct Panel {
    pub win: HWND,
    filter: HWND,
    list: HWND,
    name: HWND,
    key: HWND,
    shortcut: Option<u16>,
    pub on: bool,
    pub launcher: u16,
    pub pause_key: Option<u16>,
    pub excludes: Vec<String>,
    pub capture: usize,
    body: HWND,
    status: HWND,
    kind: HWND,
    mode: RuleKind,
    baseline: (String, String, Option<u16>, bool, trigger::Options),
    hits: Vec<usize>,
    index: Option<usize>,
    group_filter: String,
    cached_groups: Vec<String>,
    cached_hotkeys: Vec<u16>,
    data: String,
    path: PathBuf,
    labels: Vec<(HWND, &'static str)>,
    prefs: u32,
    pub encrypted: bool,
}

fn set(h: HWND, s: &str) {
    unsafe {
        SetWindowTextW(h, wide(s).as_ptr());
    }
}

pub fn alert(h: HWND, s: &str) {
    unsafe {
        MessageBoxW(h, wide(s).as_ptr(), w!("QuickKeys"), MB_ICONWARNING);
    }
}

impl Panel {
    pub fn list_hwnd(&self) -> HWND {
        self.list
    }

    pub fn sensitive_guard(&self) -> bool {
        self.prefs & (1 << 18) == 0
    }

    pub fn auto_update_check(&self) -> bool {
        self.prefs & (1 << 19) == 0
    }

    pub fn confirm_risky_open(&self) -> bool {
        self.prefs & (1 << 20) == 0
    }

    pub fn new(
        data: String,
        path: PathBuf,
        rules: &[Rule],
        cli_minimized: bool,
        encrypted: bool,
    ) -> Self {
        unsafe {
            let instance = GetModuleHandleW(null());
            let class = w!("QuickKeysPanel");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(proc),
                hIcon: night::icon(),
                hInstance: instance,
                lpszClassName: class,
                hbrBackground: null_mut(),
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                ..Default::default()
            };
            RegisterClassW(&wc);
            let style = WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN;
            let mut area = RECT {
                left: 0,
                top: 0,
                right: 1140,
                bottom: 760,
            };
            AdjustWindowRect(&mut area, style, 0);
            let win = CreateWindowExW(
                0,
                class,
                wide(crate::lang::tr("QuickKeys   ·   快捷短语")).as_ptr(),
                style,
                CW_USEDEFAULT,
                CW_USEDEFAULT,
                area.right - area.left,
                area.bottom - area.top,
                null_mut(),
                null_mut(),
                instance,
                null(),
            );
            assert!(!win.is_null());
            night::sync_dpi(win);
            night::title(win);

            let labels = std::cell::RefCell::new(Vec::new());
            let add = |id: usize, c, t: &'static str, x, y, width, height, style: u32| {
                let h = CreateWindowExW(
                    0,
                    c,
                    wide(crate::lang::tr(t)).as_ptr(),
                    WS_CHILD | WS_VISIBLE | style,
                    x,
                    y,
                    width,
                    height,
                    win,
                    id as _,
                    instance,
                    null(),
                );
                assert!(!h.is_null());
                if !t.is_empty() {
                    labels.borrow_mut().push((h, t));
                }
                SendMessageW(
                    h,
                    WM_SETFONT,
                    night::font(match id {
                        99 => 22,
                        98 => 13,
                        _ => 15,
                    }) as usize,
                    1,
                );
                h
            };
            let button = |id, t: &'static str, x, y, width| {
                add(
                    id,
                    w!("BUTTON"),
                    t,
                    x,
                    y,
                    width,
                    36,
                    WS_TABSTOP | BS_OWNERDRAW as u32,
                )
            };
            let field = |id, x, y, width| {
                add(
                    id,
                    w!("EDIT"),
                    "",
                    x,
                    y,
                    width,
                    22,
                    WS_TABSTOP | ES_AUTOHSCROLL as u32,
                )
            };

            for (id, label) in [
                (91, "简体中文"),
                (92, "繁體中文"),
                (93, "English"),
                (80, "曜石黑"),
                (81, "深海墨"),
                (82, "暮霭金"),
                (79, "云瓷白"),
                (83, "返回"),
                (84, "－"),
                (85, "100%"),
                (86, "＋"),
                (87, "重置"),
                (88, "短语库"),
                (89, "编辑"),
                (52, "界面动画"),
                (53, "记住窗口大小"),
                (54, "窗口置顶"),
                (55, "额外放大正文"),
                (56, "默认剪贴板粘贴"),
                (58, "粘贴后默认恢复剪贴板"),
                (66, "跟随系统深浅色"),
                (67, "启动时收起到托盘"),
                (68, "开机自启动"),
                (78, "敏感应用自动保护"),
                (119, "本机加密短语库 (DPAPI)"),
                (128, "启动程序前安全确认"),
                (120, "启动时自动检查更新"),
                (57, "还原窗口大小"),
                (69, "暂停快捷键"),
                (74, "应用排除"),
                (48, "检查更新"),
                (49, "发布页"),
            ] {
                button(id, label, 0, 0, 100);
            }
            let ver_ctrl = add(25, w!("STATIC"), "", 0, 0, 200, 36, 0x4200);
            set(
                ver_ctrl,
                &format!(
                    "QuickKeys v{}  (Windows x64)  ·  {}",
                    updater::VERSION,
                    crate::lang::tr("便携版")
                ),
            );
            let exclude_field = field(24, 0, 0, 200);
            SendMessageW(
                exclude_field,
                0x1501,
                0,
                wide(crate::lang::tr("例如 keepass.exe, 1password.exe")).as_ptr() as isize,
            );
            button(90, "复制全文", 0, 0, 120);
            let preview = add(
                95,
                w!("EDIT"),
                "",
                0,
                0,
                100,
                100,
                WS_TABSTOP | WS_VSCROLL | (ES_READONLY | ES_MULTILINE | ES_AUTOVSCROLL) as u32,
            );
            button(50, "设置", 235, 19, 71);
            button(51, "操作", 164, 19, 64);
            button(15, "搜索快捷键", 540, 21, 238);
            button(16, "启用", 790, 21, 174);
            button(17, "置顶", 680, 21, 74);
            button(13, "托盘", 22, 614, 150);
            button(14, "退出", 184, 614, 122);
            button(1, "新建短语", 18, 160, 142);
            button(129, "发送文件", 92, 160, 142);
            button(2, "文件或网址", 168, 160, 142);
            for (i, t) in ["全部", "短语", "文件", "分组"].iter().enumerate() {
                button(70 + i, t, 18 + i as i32 * 74, 205, 72);
            }
            let filter = field(3, 52, 119, 195);
            SendMessageW(
                filter,
                0x1501,
                0,
                wide(crate::lang::tr("搜索短语库")).as_ptr() as isize,
            );
            let list = add(
                4,
                w!("LISTBOX"),
                "",
                22,
                166,
                284,
                432,
                WS_TABSTOP
                    | (LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | LBS_HASSTRINGS | LBS_OWNERDRAWFIXED)
                        as u32,
            );
            add(
                96,
                w!("STATIC"),
                "没有匹配的条目。\r\n试试其他关键词或切换分类。",
                24,
                290,
                280,
                68,
                1,
            );
            let kind = add(99, w!("STATIC"), "", 360, 22, 160, 36, 0);
            let name = field(5, 372, 120, 318);
            let key = button(6, "未设置", 724, 113, 200);
            button(27, "▾", 930, 113, 34);
            button(20, "启用此条", 844, 471, 120);
            button(26, "自动回车发送", 360, 512, 118);
            let f_trig = field(21, 372, 424, 188);
            let f_win = field(22, 660, 424, 292);
            let f_grp = field(23, 660, 424, 160);
            SendMessageW(
                f_trig,
                0x1501,
                0,
                wide(crate::lang::tr("例如 ==")).as_ptr() as isize,
            );
            SendMessageW(
                f_win,
                0x1501,
                0,
                wide(crate::lang::tr("留空不限，支持 exe:进程")).as_ptr() as isize,
            );
            SendMessageW(
                f_grp,
                0x1501,
                0,
                wide(crate::lang::tr("如 工作 / 代码")).as_ptr() as isize,
            );
            button(44, "更多选项 ▾", 490, 471, 102);
            button(45, "发送", 614, 342, 122);
            for (i, t) in [
                "立即触发",
                "区分大小写",
                "手动确认",
                "删除结束符",
                "词内触发",
                "剪贴板粘贴",
                "保留触发串",
                "原样发送",
                "恢复剪贴板",
                "Shift+Enter",
            ]
            .iter()
            .enumerate()
            {
                button(
                    30 + i,
                    t,
                    360 + (i % 5) as i32 * 120,
                    512 + (i / 5) as i32 * 38,
                    118,
                );
            }
            let body = add(
                7,
                w!("EDIT"),
                "",
                374,
                182,
                576,
                142,
                WS_TABSTOP | WS_VSCROLL | (ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN) as u32,
            );
            SendMessageW(body, 0xc5, 1_000_000, 0);
            let mgn = ((night::px(6) as usize) << 16) | (night::px(6) as usize);
            SendMessageW(body, 0x00d3, 3, mgn as isize);
            SendMessageW(preview, 0x00d3, 3, mgn as isize);
            button(8, "日期", 360, 342, 86);
            button(9, "时间", 456, 342, 86);
            button(46, "光标", 552, 342, 86);
            button(47, "剪贴板", 648, 342, 86);
            button(10, "选择文件…", 360, 342, 160);
            button(40, "预览", 746, 342, 86);
            button(41, "更多", 842, 342, 86);
            button(42, "取消修改", 728, 614, 102);
            button(11, "删除", 654, 614, 68);
            button(12, "保存", 840, 614, 124);
            add(97, w!("STATIC"), "", 360, 610, 286, 21, 0);
            let status = add(98, w!("STATIC"), "", 360, 610, 286, 56, 0);

            let (on, launcher, pause_key) = keys::settings_ext(&data);
            let excludes = keys::excludes(&data);
            set(exclude_field, &excludes.join(", "));
            let saved = fs::read_to_string(path.with_extension("ui")).unwrap_or_default();
            let mut vals = saved
                .split_whitespace()
                .filter_map(|s| s.parse::<u32>().ok());
            let prefs = vals.next().unwrap_or(3 | 128);
            let mut p = Self {
                labels: labels.into_inner(),
                prefs,
                encrypted,
                win,
                filter,
                list,
                name,
                key,
                shortcut: None,
                on,
                launcher,
                pause_key,
                excludes,
                capture: 0,
                body,
                status,
                kind,
                mode: RuleKind::Text,
                baseline: Default::default(),
                hits: vec![],
                index: None,
                group_filter: String::new(),
                cached_groups: Vec::new(),
                cached_hotkeys: Vec::new(),
                data,
                path,
            };
            night::reflow(win);
            p.apply();
            night::scroll(preview);
            night::scroll(body);
            night::scroll(list);
            if prefs & 2 != 0
                && let (Some(w), Some(h)) = (vals.next(), vals.next())
            {
                p.resize(w as i32, h as i32);
            } else {
                p.resize(night::px(1140), night::px(760));
            }
            p.buttons();
            p.refresh(rules);
            let first = rules.first().map(|r| (0, r));
            p.load(
                first,
                first.map_or(RuleKind::Text, |(_, r)| RuleKind::from_action(&r.action)),
            );
            let start_hidden = cli_minimized || (prefs & (1 << 17) != 0);
            if !start_hidden {
                ShowWindow(win, SW_SHOW);
                night::reflow(win);
                SetFocus(if rules.is_empty() || night::narrow(win) {
                    body
                } else {
                    list
                });
            }
            p
        }
    }

    fn collect_groups(rules: &[Rule]) -> Vec<String> {
        let mut out = Vec::new();
        for r in rules {
            let g = r.opts.group.trim();
            if !g.is_empty() && !out.iter().any(|x: &String| x.eq_ignore_ascii_case(g)) {
                out.push(g.to_owned());
            }
        }
        out
    }

    fn is_dirty(&self) -> bool {
        self.snapshot() != self.baseline
    }

    fn refresh(&mut self, rules: &[Rule]) {
        let dirty_idx = if self.is_dirty() { self.index } else { None };
        let gf = if self.group_filter.is_empty() {
            None
        } else {
            Some(self.group_filter.as_str())
        };
        self.hits = refresh(rules, &query(self.filter), self.list, None, gf, dirty_idx);
        unsafe {
            night::update(self.win, |v| v.empty = self.hits.is_empty(), false);
            let selected = GetWindowLongPtrW(self.list, GWLP_USERDATA);
            let hits = search(rules, &query(self.filter));
            let files = hits
                .iter()
                .filter(|&&i| matches!(rules[i].action, Action::Open(_) | Action::SendFile(_)))
                .count();
            let counts = [hits.len(), hits.len() - files, files];
            for i in 0..3 {
                let h = self.ctrl(70 + i);
                set(
                    h,
                    &format!(
                        "{} {}",
                        [
                            crate::lang::tr("全部"),
                            crate::lang::tr("短语"),
                            crate::lang::tr("文件")
                        ][i as usize],
                        counts[i as usize]
                    ),
                );
                SetWindowLongPtrW(
                    h,
                    GWLP_USERDATA,
                    (i as isize == selected && self.group_filter.is_empty()) as isize,
                );
                windows_sys::Win32::Graphics::Gdi::InvalidateRect(h, null(), 0);
            }
            let grp_btn = self.ctrl(73);
            let grp_label = if !self.group_filter.is_empty() {
                format!("#{}", self.group_filter)
            } else if selected == 3 {
                crate::lang::tr("★ 置顶").to_owned()
            } else {
                crate::lang::tr("分组 ▾").to_owned()
            };
            set(grp_btn, &grp_label);
            SetWindowLongPtrW(
                grp_btn,
                GWLP_USERDATA,
                (selected == 3 || !self.group_filter.is_empty()) as isize,
            );
            windows_sys::Win32::Graphics::Gdi::InvalidateRect(grp_btn, null(), 0);
            SendMessageW(
                self.list,
                LB_SETCURSEL,
                self.hits
                    .iter()
                    .position(|i| Some(*i) == self.index)
                    .unwrap_or(usize::MAX),
                0,
            );
        }
    }

    fn ctrl(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(self.win, id) }
    }

    fn checked(&self, id: i32) -> bool {
        unsafe { GetWindowLongPtrW(self.ctrl(id), GWLP_USERDATA) != 0 }
    }

    fn options(&self) -> trigger::Options {
        let mut flags: u16 = 0;
        for i in 0..10 {
            if self.checked(30 + i) {
                flags |= 1 << i;
            }
        }
        if self.checked(17) {
            flags |= trigger::FLAG_PINNED;
        }
        if self.checked(26) {
            flags |= trigger::FLAG_AUTO_ENTER;
        }
        trigger::Options {
            flags,
            string: query(self.ctrl(21)),
            window: query(self.ctrl(22)),
            group: query(self.ctrl(23)).trim().to_owned(),
        }
    }

    fn snapshot(&self) -> (String, String, Option<u16>, bool, trigger::Options) {
        (
            query(self.name),
            query(self.body),
            self.shortcut,
            self.checked(20),
            self.options(),
        )
    }

    pub fn buttons(&self) {
        set(
            self.key,
            &self
                .shortcut
                .map(keys::label)
                .unwrap_or(crate::lang::tr("点击设置快捷键").into()),
        );
        set(
            self.ctrl(15),
            &match crate::lang::index() {
                1 => format!("搜索   {}", keys::label(self.launcher)),
                2 => format!("Search  {}", keys::label(self.launcher)),
                _ => format!("搜索   {}", keys::label(self.launcher)),
            },
        );
        set(
            self.ctrl(69),
            &match self.pause_key {
                Some(k) => match crate::lang::index() {
                    1 => format!("暫停鍵   {}", keys::label(k)),
                    2 => format!("Pause   {}", keys::label(k)),
                    _ => format!("暂停键   {}", keys::label(k)),
                },
                None => crate::lang::tr("点击设置暂停键").to_owned(),
            },
        );
        set(
            self.ctrl(16),
            if self.on {
                crate::lang::tr("已启用")
            } else {
                crate::lang::tr("已暂停")
            },
        );
        set(
            self.ctrl(17),
            if self.checked(17) {
                crate::lang::tr("★ 置顶")
            } else {
                crate::lang::tr("☆ 置顶")
            },
        );
    }

    fn persist(&mut self, data: String) -> Result<(), String> {
        let backup = self.path.with_file_name("Backups").join("previous.qkeys");
        vault::write_backup(&backup, &self.data, self.encrypted).map_err(|e| {
            match crate::lang::index() {
                1 => format!("備份失敗：{e}"),
                2 => format!("Backup failed. {e}"),
                _ => format!("备份失败：{e}"),
            }
        })?;
        vault::write_atomic(&self.path, &data, self.encrypted).map_err(|e| {
            match crate::lang::index() {
                1 => format!("無法保存。{e}"),
                2 => format!("Save failed. {e}"),
                _ => format!("无法保存。{e}"),
            }
        })?;
        self.data = data;
        Ok(())
    }

    pub fn show_capture_preview(&self, mods: u16) {
        if self.capture == 0 {
            return;
        }
        let text = if mods == 0 {
            crate::lang::tr("请直接按键…").to_owned()
        } else {
            format!("{}…", keys::modifier_prefix(mods))
        };
        let ctrl = self.ctrl(self.capture as i32);
        set(ctrl, &text);
        unsafe {
            InvalidateRect(ctrl, null(), 0);
        }
    }

    fn recommended_hotkeys(&self, rules: &[Rule]) -> Vec<u16> {
        let is_available = |k: u16| -> bool {
            k != self.launcher
                && self.pause_key != Some(k)
                && !rules
                    .iter()
                    .enumerate()
                    .any(|(i, r)| Some(i) != self.index && r.key == Some(k))
        };
        const SINGLE_KEYS: [u16; 6] = [0x0075, 0x0076, 0x0077, 0x0078, 0x0071, 0x0073];
        const COMBO_KEYS: [u16; 10] = [
            0x0131, 0x0132, 0x0133, 0x0134, 0x0151, 0x0331, 0x0332, 0x0333, 0x0351, 0x0357,
        ];
        let mut out: Vec<u16> = SINGLE_KEYS
            .into_iter()
            .filter(|&k| is_available(k))
            .take(4)
            .collect();
        out.extend(
            COMBO_KEYS
                .into_iter()
                .filter(|&k| is_available(k))
                .take(4),
        );
        out
    }

    pub fn record(&mut self, k: Option<u16>, rules: &[Rule]) -> Result<(), String> {
        let mode = std::mem::take(&mut self.capture);
        night::set_capture(0);
        self.buttons();
        set(self.status, "");
        if let Some(key) = k {
            let rule_dup = rules
                .iter()
                .enumerate()
                .any(|(i, r)| r.key == k && (mode != 6 || Some(i) != self.index));
            let global_dup = (mode == 6 && (key == self.launcher || Some(key) == self.pause_key))
                || (mode == 15 && Some(key) == self.pause_key)
                || (mode == 69 && key == self.launcher);
            if rule_dup || global_dup {
                return Err(crate::lang::tr("该组合键已在使用，请换一个。").into());
            }
        }
        if mode == 15 {
            let key = k.ok_or(crate::lang::tr("搜索快捷键不能为空"))?;
            self.persist(keys::update_ext(&self.data, self.on, key, self.pause_key))?;
            self.launcher = key;
            night::toast(self.win, crate::lang::tr("搜索快捷键已更新。"), false);
        } else if mode == 69 {
            self.persist(keys::update_ext(&self.data, self.on, self.launcher, k))?;
            self.pause_key = k;
            night::toast(
                self.win,
                if k.is_some() {
                    crate::lang::tr("暂停快捷键已更新。")
                } else {
                    crate::lang::tr("已清除暂停快捷键。")
                },
                false,
            );
        } else {
            self.shortcut = k;
            self.stats();
            set(self.status, crate::lang::tr("点击保存后生效。"));
            if let Some(key) = k {
                night::toast(
                    self.win,
                    &match crate::lang::index() {
                        1 => format!("已設為 {}，點擊「保存」生效。", keys::label(key)),
                        2 => format!("Hotkey set to {}. Click Save to apply.", keys::label(key)),
                        _ => format!("已设为 {}，点击「保存」生效。", keys::label(key)),
                    },
                    false,
                );
            } else {
                night::toast(self.win, crate::lang::tr("已清除快捷键，点击「保存」生效。"), false);
            }
        }
        self.buttons();
        Ok(())
    }

    fn discard(&self) -> bool {
        !self.is_dirty()
            || unsafe {
                MessageBoxW(
                    self.win,
                    wide(crate::lang::tr("有未保存的修改。放弃这些修改吗？")).as_ptr(),
                    w!("QuickKeys"),
                    MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
                ) == IDYES
            }
    }

    fn load(&mut self, item: Option<(usize, &Rule)>, mode: RuleKind) {
        self.index = item.map(|v| v.0);
        self.mode = mode;
        self.shortcut = item.and_then(|(_, r)| r.key);
        let mut opts = item.map(|(_, r)| r.opts.clone()).unwrap_or_default();
        if item.is_none() {
            match mode {
                RuleKind::Text => {
                    if self.prefs & 16 != 0 {
                        opts.flags |= trigger::FLAG_PASTE;
                    }
                    if self.prefs & 128 != 0 {
                        opts.flags |= trigger::FLAG_RESTORE_CLIP;
                    }
                }
                RuleKind::SendFile => {
                    opts.flags |= trigger::FLAG_AUTO_ENTER;
                    if self.prefs & 128 != 0 {
                        opts.flags |= trigger::FLAG_RESTORE_CLIP;
                    }
                }
                RuleKind::Open => {}
            }
        }
        set(self.ctrl(21), &opts.string);
        set(self.ctrl(22), &opts.window);
        set(self.ctrl(23), &opts.group);
        night::toggle(self.ctrl(20), item.is_none_or(|(_, r)| r.enabled));
        night::toggle(self.ctrl(17), opts.flags & trigger::FLAG_PINNED != 0);
        night::toggle(self.ctrl(26), opts.flags & trigger::FLAG_AUTO_ENTER != 0);
        for i in 0..10 {
            night::toggle(self.ctrl(30 + i), opts.flags & (1 << i) != 0);
        }
        self.buttons();
        let mut name = "";
        let mut body = "";
        if let Some((_, r)) = item {
            name = &r.name;
            body = match &r.action {
                Action::Open(s) | Action::Text(s) | Action::SendFile(s) => s,
            };
        }
        set(self.name, name);
        set(self.body, &body.replace('\n', "\r\n"));
        set(self.kind, crate::lang::tr(mode.title()));
        set(
            self.ctrl(10),
            if mode == RuleKind::SendFile {
                crate::lang::tr("添加文件…")
            } else {
                crate::lang::tr("选择文件…")
            },
        );
        unsafe {
            SendMessageW(
                self.list,
                LB_SETCURSEL,
                self.hits
                    .iter()
                    .position(|i| Some(*i) == self.index)
                    .unwrap_or(usize::MAX),
                0,
            );
            night::update(
                self.win,
                |v| {
                    v.mode = mode.view_mode();
                    v.library = false;
                    v.settings = false
                },
                true,
            );
            EnableWindow(GetDlgItem(self.win, 11), item.is_some() as i32);
        }
        self.baseline = self.snapshot();
        self.stats();
        set(
            self.status,
            match mode {
                RuleKind::Open => crate::lang::tr("选择文件或粘贴网址，然后保存。"),
                RuleKind::SendFile => {
                    crate::lang::tr("每行一个文件路径，可附带文字行；按快捷键依次发送。")
                }
                RuleKind::Text if self.index.is_some() => "",
                RuleKind::Text => crate::lang::tr("描述留空时，自动使用正文首行。"),
            },
        );
    }

    fn line(&self) -> Result<String, String> {
        let body = query(self.body).replace("\r\n", "\n");
        if body.trim().is_empty() {
            return Err(crate::lang::tr("请先填写内容").into());
        }
        if self.mode == RuleKind::Open && body.contains('\n') {
            return Err(crate::lang::tr(
                "「文件或网址」仅支持单个路径；如需发送多个文件和文字，请点击左侧纸飞机图标新建「发送文件」。",
            )
            .into());
        }
        if self.mode == RuleKind::SendFile {
            let steps = trigger::parse_sendfile_steps(&body);
            if !steps
                .iter()
                .any(|s| matches!(s, trigger::SendStep::File(_)))
            {
                return Err(
                    crate::lang::tr("请至少添加一个文件路径（可点击「添加文件…」）").into(),
                );
            }
        }
        let mut name = query(self.name);
        if name.trim().is_empty() {
            let first_line = body.trim().lines().next().unwrap_or("");
            let suggested = if self.mode == RuleKind::SendFile
                && let Some(p) = trigger::looks_like_file_path(first_line)
            {
                Path::new(&p)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(first_line)
                    .to_owned()
            } else {
                first_line.to_owned()
            };
            name = suggested.replace('|', " ").chars().take(28).collect();
        }
        if name.contains('|') || name.trim().is_empty() {
            return Err(crate::lang::tr("请填写不含 | 的名称").into());
        }
        let k = format!(
            "{}{}",
            if self.checked(20) { "" } else { "!" },
            self.shortcut.map(|v| format!("@{v}")).unwrap_or("-".into())
        );
        let opts = self.options();
        if trigger::Options::read(&opts.store()).is_none() {
            return Err(
                crate::lang::tr("触发串请使用最多 64 个英文、数字或半角符号，不含空格。").into(),
            );
        }
        if self.mode == RuleKind::Open && !opts.string.is_empty() {
            return Err(crate::lang::tr("输入触发串仅适用于短语或发送文件。").into());
        }
        let (kind, value) = match self.mode {
            RuleKind::Open => ("open", body),
            RuleKind::SendFile => ("sendfile", encode(&body)),
            RuleKind::Text => ("phrase", encode(&body)),
        };
        Ok(format!("{k}|{name}|{kind}:{}|{value}", opts.store()))
    }

    fn stats(&self) {
        let snap = self.snapshot();
        let n = snap.1.chars().filter(|c| !matches!(c, '\r' | '\n')).count();
        let status = if snap != self.baseline {
            crate::lang::tr("未保存")
        } else if self.index.is_some() {
            crate::lang::tr("已保存")
        } else {
            crate::lang::tr("新建")
        };
        set(
            self.ctrl(97),
            &match crate::lang::index() {
                1 => format!(
                    "{status}   ·   {n} 字符   ·   {} 行",
                    snap.1.split('\n').count()
                ),
                2 => format!(
                    "{status} · {n} chars · {} lines",
                    snap.1.split('\n').count()
                ),
                _ => format!(
                    "{status}   ·   {n} 字符   ·   {} 行",
                    snap.1.split('\n').count()
                ),
            },
        );
    }

    fn apply_pause(&mut self, on: bool, timer_ms: Option<u32>) -> Result<bool, String> {
        unsafe {
            KillTimer(self.win, 95);
        }
        self.persist(keys::update_ext(
            &self.data,
            on,
            self.launcher,
            self.pause_key,
        ))?;
        self.on = on;
        self.buttons();
        if let Some(ms) = timer_ms {
            unsafe {
                SetTimer(self.win, 95, ms, None);
            }
        }
        Ok(true)
    }

    pub fn event(&mut self, w: usize, rules: &mut Vec<Rule>) -> Result<bool, String> {
        let id = w & 65535;
        let code = w >> 16;
        if id == 94 {
            self.stats();
            return Ok(false);
        }
        if matches!(
            id,
            1 | 2
                | 4
                | 5
                | 7..=12
                | 17
                | 20..=23
                | 26
                | 30..=39
                | 42
                | 45..=47
                | 61
                | 64
                | 129
                | 261..=290
        ) || code == EN_CHANGE as usize
        {
            unsafe {
                SetTimer(self.win, 94, 100, None);
            }
        }
        unsafe {
            match id {
                91..=93 => {
                    use crate::lang::{index, select, tr};
                    let mode = self.mode;
                    let expanded = query(self.ctrl(44)) == tr("收起选项 ▴");
                    let old = index();
                    select(id - 91);
                    if let Err(e) = self.save_ui() {
                        select(old);
                        return Err(e);
                    }
                    for &(h, label) in &self.labels {
                        set(h, tr(label));
                    }
                    if expanded {
                        set(self.ctrl(44), tr("收起选项 ▴"));
                    }
                    set(self.kind, tr(mode.title()));
                    set(
                        self.ctrl(10),
                        if mode == RuleKind::SendFile {
                            tr("添加文件…")
                        } else {
                            tr("选择文件…")
                        },
                    );
                    set(self.win, tr("QuickKeys   ·   快捷短语"));
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  (Windows x64)  ·  {}",
                            updater::VERSION,
                            tr("便携版")
                        ),
                    );
                    if let Some(info) = updater::cached_release() {
                        set(
                            self.ctrl(49),
                            &format!("{} {}", tr("立即更新"), info.tag),
                        );
                    }
                    for (cid, hint) in [
                        (3, "搜索短语库"),
                        (21, "例如 =="),
                        (22, "留空不限，支持 exe:进程"),
                        (23, "如 工作 / 代码"),
                        (24, "例如 keepass.exe, 1password.exe"),
                    ] {
                        SendMessageW(
                            self.ctrl(cid),
                            0x1501,
                            0,
                            wide(tr(hint)).as_ptr() as isize,
                        );
                    }
                    self.buttons();
                    self.stats();
                    self.refresh(rules);
                    night::toast(self.win, tr("设置已保存。"), false);
                    night::reflow(self.win);
                }
                50 => {
                    night::update(
                        self.win,
                        |v| {
                            v.preview = false;
                            v.settings = true;
                        },
                        true,
                    );
                    SetFocus(self.ctrl(83));
                }
                83 => {
                    night::update(
                        self.win,
                        |v| {
                            v.settings = false;
                            v.preview = false;
                        },
                        true,
                    );
                    SetFocus(self.win);
                }
                84..=87 => {
                    let z = match id {
                        84 => night::zoom() - 10,
                        86 => night::zoom() + 10,
                        _ => 100,
                    }
                    .clamp(80, 140);
                    self.prefs = (self.prefs & !0xff00) | ((z as u32) << 8);
                    self.apply();
                    self.save_ui()?;
                }
                88 | 89 => {
                    night::update(self.win, |v| v.library = id == 88, true);
                    SetFocus(if id == 88 { self.list } else { self.body });
                }
                41 | 45 | 51 => {
                    let selected = 111 + self.checked(35) as usize + 2 * self.checked(37) as usize;
                    night::flyout::show(self.win, id as i32, selected, self.index.is_some());
                }
                79..=82 => {
                    let theme_idx = if id == 79 { 3u32 } else { (id - 80) as u32 };
                    self.prefs = (self.prefs & !96) | (theme_idx << 5);
                    self.prefs &= !(1 << 16); // Manual pick turns off auto system theme
                    self.apply();
                    self.save_ui()?;
                }
                52..=56 | 58 | 66 | 67 => {
                    let bit = match id {
                        52 => 1 << 0,
                        53 => 1 << 1,
                        54 => 1 << 2,
                        55 => 1 << 3,
                        56 => 1 << 4,
                        58 => 1 << 7,
                        66 => 1 << 16,
                        67 => 1 << 17,
                        _ => 0,
                    };
                    self.prefs ^= bit;
                    self.apply();
                    night::toggle_anim(self.win, self.ctrl(id as i32), self.prefs & bit != 0);
                    self.save_ui()?;
                    night::toast(self.win, crate::lang::tr("设置已保存。"), false);
                }
                68 => {
                    let next = !autostart_enabled();
                    set_autostart(next)?;
                    night::toggle_anim(self.win, self.ctrl(68), next);
                    night::toast(
                        self.win,
                        if next {
                            crate::lang::tr("已启用开机自启动。")
                        } else {
                            crate::lang::tr("已关闭开机自启动。")
                        },
                        false,
                    );
                }
                78 => {
                    self.prefs ^= 1 << 18;
                    self.apply();
                    night::toggle_anim(self.win, self.ctrl(78), self.sensitive_guard());
                    self.save_ui()?;
                    night::toast(
                        self.win,
                        if self.sensitive_guard() {
                            crate::lang::tr("已启用敏感应用自动保护。")
                        } else {
                            crate::lang::tr("已关闭敏感应用自动保护。")
                        },
                        !self.sensitive_guard(),
                    );
                    return Ok(true);
                }
                119 => {
                    let next = !self.encrypted;
                    if next {
                        let prompt = match crate::lang::index() {
                            1 => "啟用本機加密保護（Windows DPAPI）後，Data/library.dat 與自動備份將僅限當前 Windows 帳戶解密。\r\n\r\n如需跨電腦遷移，請使用「匯出短語庫」產生通用備份。確定啟用嗎？",
                            2 => "Enable local Windows DPAPI encryption? Data/library.dat and automatic backups will only be readable by your current Windows user account.\r\n\r\nUse 'Export library' for portable cross-PC backups. Continue?",
                            _ => "启用本机加密保护（Windows DPAPI）后，Data/library.dat 与自动备份将仅限当前 Windows 账户解密。\r\n\r\n如需跨电脑迁移，请使用「导出短语库」生成通用备份。确定启用吗？",
                        };
                        if MessageBoxW(
                            self.win,
                            wide(prompt).as_ptr(),
                            w!("QuickKeys"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) != IDYES
                        {
                            return Ok(false);
                        }
                    }
                    let prev = self.encrypted;
                    self.encrypted = next;
                    if let Err(e) = self.persist(self.data.clone()) {
                        self.encrypted = prev;
                        return Err(e);
                    }
                    // Keep auxiliary backup and usage files in sync with encryption mode
                    // so enabling DPAPI leaves no stale plaintext copies behind.
                    vault::sync_backup_encryption(
                        &self
                            .path
                            .with_file_name("Backups")
                            .join("before-restore.qkeys"),
                        self.encrypted,
                    );
                    vault::sync_backup_encryption(
                        &self.path.with_file_name("usage.dat"),
                        self.encrypted,
                    );
                    night::toggle_anim(self.win, self.ctrl(119), self.encrypted);
                    night::toast(
                        self.win,
                        if self.encrypted {
                            crate::lang::tr("已启用本机 DPAPI 加密保护。")
                        } else {
                            crate::lang::tr("已切换为便携明文存储。")
                        },
                        false,
                    );
                }
                120 => {
                    self.prefs ^= 1 << 19;
                    self.apply();
                    night::toggle_anim(self.win, self.ctrl(120), self.auto_update_check());
                    self.save_ui()?;
                    night::toast(
                        self.win,
                        if self.auto_update_check() {
                            crate::lang::tr("已启用启动时自动检查更新。")
                        } else {
                            crate::lang::tr("已关闭启动时自动检查更新。")
                        },
                        false,
                    );
                }
                128 => {
                    self.prefs ^= 1 << 20;
                    self.apply();
                    night::toggle_anim(self.win, self.ctrl(128), self.confirm_risky_open());
                    self.save_ui()?;
                    night::toast(
                        self.win,
                        if self.confirm_risky_open() {
                            crate::lang::tr("已启用启动程序前安全确认。")
                        } else {
                            crate::lang::tr("已关闭启动程序前安全确认。")
                        },
                        !self.confirm_risky_open(),
                    );
                }
                127 => {
                    if self.auto_update_check() && !updater::is_busy() {
                        updater::check_async(self.win, true);
                    }
                }
                125 => {
                    if self.prefs & (1 << 16) != 0 {
                        night::theme(self.win, self.prefs);
                    }
                }
                126 => {
                    self.apply();
                }
                74 => {
                    let raw = query(self.ctrl(24));
                    let next_data = keys::update_excludes(&self.data, &raw);
                    self.persist(next_data)?;
                    self.excludes = keys::excludes(&self.data);
                    set(self.ctrl(24), &self.excludes.join(", "));
                    night::toast(self.win, crate::lang::tr("排除应用列表已保存。"), false);
                    return Ok(true);
                }
                48 | 124 => {
                    if updater::is_busy() {
                        night::toast(self.win, crate::lang::tr("正在检查或下载更新…"), false);
                        return Ok(false);
                    }
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  ·  {}",
                            updater::VERSION,
                            crate::lang::tr("正在检查更新…")
                        ),
                    );
                    night::toast(self.win, crate::lang::tr("正在检查更新…"), false);
                    updater::check_async(self.win, false);
                }
                49 => {
                    if updater::is_busy() {
                        night::toast(self.win, crate::lang::tr("正在检查或下载更新…"), false);
                        return Ok(false);
                    }
                    if let Some(info) = updater::cached_release() {
                        let prompt = match crate::lang::index() {
                            1 => format!(
                                "下載並更新至 {} 嗎？完成後將自動重啟，Data 文件夾會完整保留。",
                                info.tag
                            ),
                            2 => format!(
                                "Download and install {}? QuickKeys will restart automatically and keep your Data folder.",
                                info.tag
                            ),
                            _ => format!(
                                "下载并更新至 {} 吗？完成后将自动重启，Data 文件夹会完整保留。",
                                info.tag
                            ),
                        };
                        if MessageBoxW(
                            self.win,
                            wide(&prompt).as_ptr(),
                            w!("QuickKeys"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) == IDYES
                        {
                            set(
                                self.ctrl(25),
                                &format!(
                                    "QuickKeys v{}  ·  {}",
                                    updater::VERSION,
                                    crate::lang::tr("正在下载更新并校验…")
                                ),
                            );
                            night::toast(
                                self.win,
                                crate::lang::tr("正在下载更新并校验 SHA-256…"),
                                false,
                            );
                            updater::download_async(self.win, info);
                        }
                    } else {
                        ShellExecuteW(
                            null_mut(),
                            w!("open"),
                            wide(updater::RELEASES_PAGE).as_ptr(),
                            null(),
                            null(),
                            SW_SHOWNORMAL,
                        );
                    }
                }
                57 => {
                    ShowWindow(self.win, SW_RESTORE);
                    self.resize(night::px(1140), night::px(760));
                    night::page_scroll(self.win, 6);
                    self.save_ui()?;
                }
                59 => self.save_ui()?,
                60 => {
                    night::update(
                        self.win,
                        |v| {
                            v.settings = false;
                            v.library = true;
                        },
                        true,
                    );
                    SetFocus(self.filter);
                    SendMessageW(self.filter, 0xb1, 0, -1);
                }
                61 => {
                    if query(self.body).is_empty() {
                        return Err(crate::lang::tr("请先选择一个条目。").into());
                    }
                    if !self.discard() {
                        return Ok(false);
                    }
                    let Some(i) = self.index else {
                        return Err(crate::lang::tr("请先保存新条目。").into());
                    };
                    self.load(
                        Some((i, &rules[i])),
                        RuleKind::from_action(&rules[i].action),
                    );
                    self.index = None;
                    self.shortcut = None;
                    self.buttons();
                    set(self.ctrl(21), "");
                    set(
                        self.name,
                        &match crate::lang::index() {
                            1 => format!("{} 副本", rules[i].name),
                            2 => format!("{} copy", rules[i].name),
                            _ => format!("{} 副本", rules[i].name),
                        },
                    );
                    SendMessageW(self.list, LB_SETCURSEL, usize::MAX, 0);
                    EnableWindow(self.ctrl(11), 0);
                    SetFocus(self.name);
                    night::toast(
                        self.win,
                        crate::lang::tr("副本已清除快捷键和触发串，保存后新增。"),
                        false,
                    );
                }
                62 => {
                    if !typing::clipboard(self.win, &query(self.body).replace("\r\n", "\n")) {
                        return Err(crate::lang::tr("复制失败").into());
                    }
                    night::toast(self.win, crate::lang::tr("已复制正文。"), false);
                }
                63 | 64 => return self.backup(id == 63, rules),
                65 => {
                    set(self.filter, "");
                    self.group_filter.clear();
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
                    night::update(
                        self.win,
                        |v| {
                            v.settings = false;
                            v.library = true;
                        },
                        true,
                    );
                    self.refresh(rules);
                    SetFocus(self.filter);
                }
                70..=72 => {
                    self.group_filter.clear();
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, (id - 70) as isize);
                    self.refresh(rules);
                }
                73 => {
                    self.cached_groups = Self::collect_groups(rules);
                    let cur_cat = GetWindowLongPtrW(self.list, GWLP_USERDATA);
                    let mut items = vec![
                        (
                            130,
                            0,
                            crate::lang::tr("全部分组").to_owned(),
                            self.group_filter.is_empty() && cur_cat != 3,
                            false,
                        ),
                        (
                            131,
                            12,
                            crate::lang::tr("仅显示置顶").to_owned(),
                            self.group_filter.is_empty() && cur_cat == 3,
                            false,
                        ),
                    ];
                    if !self.cached_groups.is_empty() {
                        items.push((0, 0, String::new(), false, false));
                        for (idx, g) in self.cached_groups.iter().enumerate() {
                            items.push((
                                132 + idx,
                                15,
                                format!("#{g}"),
                                self.group_filter.eq_ignore_ascii_case(g),
                                false,
                            ));
                        }
                    }
                    night::flyout::show_custom(
                        self.win,
                        73,
                        crate::lang::tr("分组筛选"),
                        items,
                    );
                }
                130 => {
                    self.group_filter.clear();
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
                    self.refresh(rules);
                }
                131 => {
                    self.group_filter.clear();
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, 3);
                    self.refresh(rules);
                }
                132..=250 => {
                    if let Some(g) = self.cached_groups.get(id - 132).cloned() {
                        self.group_filter = g;
                        SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
                        self.refresh(rules);
                    }
                }
                17 => {
                    let next = !self.checked(17);
                    night::toggle(self.ctrl(17), next);
                    self.buttons();
                }
                75 | 76 => {
                    let Some(i) = self.index else {
                        return Err(crate::lang::tr("请先选择一个条目。").into());
                    };
                    if !self.discard() {
                        return Ok(false);
                    }
                    let delta = if id == 75 { -1 } else { 1 };
                    let (data, next, new_idx) = reorder(&self.data, i, delta)?;
                    self.persist(data)?;
                    *rules = next;
                    self.index = Some(new_idx);
                    self.refresh(rules);
                    self.load(
                        Some((new_idx, &rules[new_idx])),
                        RuleKind::from_action(&rules[new_idx].action),
                    );
                    night::toast(self.win, crate::lang::tr("已调整顺序。"), false);
                    return Ok(true);
                }
                77 => {
                    let next = !self.checked(17);
                    night::toggle(self.ctrl(17), next);
                    self.buttons();
                    if self.index.is_some() {
                        return self.event(12, rules);
                    }
                }
                27 => {
                    self.cached_hotkeys = self.recommended_hotkeys(rules);
                    let mut items = vec![
                        (
                            260,
                            8,
                            crate::lang::tr("键盘按一下设置…").to_owned(),
                            false,
                            false,
                        ),
                        (0, 0, String::new(), false, false),
                    ];
                    for (idx, &k) in self.cached_hotkeys.iter().enumerate() {
                        let label = if (k >> 8) == 0 {
                            format!("{}  ·  {}", keys::label(k), crate::lang::tr("单键直按"))
                        } else {
                            keys::label(k)
                        };
                        items.push((262 + idx, 8, label, self.shortcut == Some(k), false));
                    }
                    items.push((0, 0, String::new(), false, false));
                    items.push((
                        261,
                        13,
                        crate::lang::tr("清除快捷键").to_owned(),
                        false,
                        self.shortcut.is_none(),
                    ));
                    night::flyout::show_custom(
                        self.win,
                        27,
                        crate::lang::tr("快速选择快捷键"),
                        items,
                    );
                }
                260 => return self.event(6, rules),
                261 => {
                    self.shortcut = None;
                    self.buttons();
                    self.stats();
                    set(self.status, crate::lang::tr("点击保存后生效。"));
                    night::toast(
                        self.win,
                        crate::lang::tr("已清除快捷键，点击「保存」生效。"),
                        false,
                    );
                }
                262..=290 => {
                    if let Some(&k) = self.cached_hotkeys.get(id - 262) {
                        self.shortcut = Some(k);
                        self.buttons();
                        self.stats();
                        set(self.status, crate::lang::tr("点击保存后生效。"));
                        night::toast(
                            self.win,
                            &match crate::lang::index() {
                                1 => format!("已設為 {}，點擊「保存」生效。", keys::label(k)),
                                2 => format!("Hotkey set to {}. Click Save to apply.", keys::label(k)),
                                _ => format!("已设为 {}，点击「保存」生效。", keys::label(k)),
                            },
                            false,
                        );
                    }
                }
                6 | 15 | 69 => {
                    if id == 15 || id == 69 {
                        night::page_scroll(self.win, 7);
                    }
                    self.capture = id;
                    night::set_capture(id);
                    set(self.ctrl(id as i32), crate::lang::tr("请直接按键…"));
                    let guide = crate::lang::tr(
                        "请直接按下快捷键（支持 F1–F11 或 Ctrl/Alt/Shift + 字母/数字）；Esc 取消，退格/Del 清除",
                    );
                    set(self.status, guide);
                    night::toast(self.win, guide, false);
                    InvalidateRect(self.ctrl(id as i32), null(), 1);
                    return Ok(true);
                }
                16 => {
                    let next = !self.on;
                    self.apply_pause(next, None)?;
                    night::toast(
                        self.win,
                        if next {
                            crate::lang::tr("QuickKeys 已恢复运行。")
                        } else {
                            crate::lang::tr("QuickKeys 已暂停。")
                        },
                        !next,
                    );
                    return Ok(true);
                }
                121 | 122 => {
                    let mins = if id == 121 { 5 } else { 15 };
                    self.apply_pause(false, Some(mins * 60 * 1000))?;
                    night::toast(
                        self.win,
                        if id == 121 {
                            crate::lang::tr("已临时暂停 5 分钟。")
                        } else {
                            crate::lang::tr("已临时暂停 15 分钟。")
                        },
                        true,
                    );
                    return Ok(true);
                }
                123 => {
                    if !self.on {
                        self.apply_pause(true, None)?;
                        night::toast(self.win, crate::lang::tr("临时暂停结束，已自动恢复。"), false);
                        return Ok(true);
                    }
                }
                18 => tray::show(self.win),
                19 => tray::menu(self.win, self.on),
                14 => {
                    if self.discard() {
                        let _ = self.save_ui();
                        PostQuitMessage(0);
                    }
                }
                1 | 2 | 129 => {
                    if !self.discard() {
                        return Ok(false);
                    }
                    let mode = match id {
                        2 => RuleKind::Open,
                        129 => RuleKind::SendFile,
                        _ => RuleKind::Text,
                    };
                    self.load(None, mode);
                    SetFocus(self.body);
                }
                7 if code == EN_CHANGE as usize => night::scroll(self.body),
                3 if code == EN_CHANGE as usize => self.refresh(rules),
                4 if code == LBN_SELCHANGE as usize || code == LBN_DBLCLK as usize => {
                    let pos = SendMessageW(self.list, LB_GETCURSEL, 0, 0) as usize;
                    if let Some(&i) = self.hits.get(pos) {
                        if self.index == Some(i) {
                            night::update(self.win, |v| v.library = false, true);
                            return Ok(false);
                        }
                        if !self.discard() {
                            self.refresh(rules);
                            return Ok(false);
                        }
                        self.load(
                            Some((i, &rules[i])),
                            RuleKind::from_action(&rules[i].action),
                        );
                    }
                }
                35 if self.checked(35) => set(
                    self.status,
                    crate::lang::tr("勾选「恢复剪贴板」可在粘贴后还原原剪贴板内容。"),
                ),
                44 => {
                    let expand = IsWindowVisible(self.ctrl(31)) == 0;
                    night::update(self.win, |v| v.fold = !expand, false);
                    set(
                        self.ctrl(44),
                        if expand {
                            crate::lang::tr("收起选项 ▴")
                        } else {
                            crate::lang::tr("更多选项 ▾")
                        },
                    );
                }
                111..=114 => {
                    let cmd = id - 110;
                    if cmd > 0 {
                        for (cid, mask) in [(35, 1), (37, 2)] {
                            night::toggle(self.ctrl(cid), (cmd - 1) & mask != 0);
                        }
                        night::toast(
                            self.win,
                            crate::lang::tr("发送方式已更改，点击保存后生效。"),
                            false,
                        );
                    }
                }
                40 => {
                    let text = if self.mode == RuleKind::SendFile {
                        let raw = self.checked(37);
                        let auto_enter = self.checked(26);
                        let steps = trigger::parse_sendfile_steps(&query(self.body));
                        if steps.is_empty() {
                            crate::lang::tr("请先添加文件路径或附带文字。").to_owned()
                        } else {
                            let mut lines = Vec::new();
                            let enter_tag = if auto_enter {
                                match crate::lang::index() {
                                    1 | 2 => " → Enter",
                                    _ => " → 回车发送",
                                }
                            } else {
                                ""
                            };
                            for (idx, step) in steps.iter().enumerate() {
                                let n = idx + 1;
                                match step {
                                    trigger::SendStep::File(p) => {
                                        let ok = if Path::new(p).exists() {
                                            "✓"
                                        } else {
                                            match crate::lang::index() {
                                                1 => "✗ 找不到檔案",
                                                2 => "✗ not found",
                                                _ => "✗ 找不到文件",
                                            }
                                        };
                                        lines.push(format!(
                                            "{n}. [{} {ok}] {p}{enter_tag}",
                                            crate::lang::tr("文件")
                                        ));
                                    }
                                    trigger::SendStep::Text(t) => {
                                        let rendered = render(t, raw);
                                        lines.push(format!(
                                            "{n}. [{}] {rendered}{enter_tag}",
                                            crate::lang::tr("文字")
                                        ));
                                    }
                                }
                            }
                            lines.join("\r\n")
                        }
                    } else {
                        render(&query(self.body), self.checked(37))
                    };
                    set(self.ctrl(95), &text);
                    set(self.ctrl(90), crate::lang::tr("复制全文"));
                    night::update(self.win, |v| v.preview = true, true);
                    SetFocus(self.ctrl(95));
                    SendMessageW(self.ctrl(95), 0xb1, 0, 0);
                }
                90 => {
                    if typing::clipboard(self.win, &query(self.ctrl(95)).replace("\r\n", "\n")) {
                        set(self.ctrl(90), crate::lang::tr("已复制"));
                        night::toast(self.win, crate::lang::tr("已复制全文。"), false);
                    } else {
                        return Err(crate::lang::tr("剪贴板忙，请重试。").into());
                    }
                }
                101..=108 => {
                    let cmd = id - 100;
                    match cmd {
                        1 => {
                            SendMessageW(self.body, 0xc2, 1, w!("\r\n") as isize);
                        }
                        2 => {
                            SendMessageW(self.body, 0xc2, 1, w!("\t") as isize);
                        }
                        3 => {
                            PostMessageW(self.win, EVENT, 43, 0);
                        }
                        4 => {
                            if !typing::clipboard(self.win, &query(self.body).replace("\r\n", "\n"))
                            {
                                return Err(crate::lang::tr("无法复制").into());
                            }
                            night::toast(self.win, crate::lang::tr("已复制正文。"), false);
                        }
                        5 => {
                            SendMessageW(self.body, 0xb1, 0, -1);
                        }
                        6 => {
                            SendMessageW(self.body, WM_UNDO, 0, 0);
                        }
                        7 => {
                            SendMessageW(self.body, 0xc2, 1, w!("{datetime}") as isize);
                        }
                        8 => {
                            SendMessageW(self.body, 0xc2, 1, w!("{weekday}") as isize);
                        }
                        _ => {}
                    }
                    SetFocus(self.body);
                }
                42 => {
                    let item = self.index.map(|i| (i, &rules[i]));
                    self.load(
                        item,
                        item.map_or(self.mode, |(_, r)| RuleKind::from_action(&r.action)),
                    );
                }
                8 | 9 | 46 | 47 => {
                    let token = match id {
                        8 => w!("{date}"),
                        9 => w!("{time}"),
                        46 => w!("{cursor}"),
                        _ => w!("{clipboard}"),
                    };
                    SendMessageW(self.body, 0xc2, 1, token as isize);
                    SetFocus(self.body);
                }
                10 | 43 => {
                    let multi = id == 10 && self.mode == RuleKind::SendFile;
                    let mut buf = vec![0u16; 32768];
                    let mut dialog = OPENFILENAMEW {
                        lStructSize: size_of::<OPENFILENAMEW>() as u32,
                        hwndOwner: self.win,
                        lpstrFile: buf.as_mut_ptr(),
                        nMaxFile: 32768,
                        Flags: OFN_FILEMUSTEXIST
                            | OFN_NOCHANGEDIR
                            | if multi {
                                OFN_ALLOWMULTISELECT | OFN_EXPLORER
                            } else {
                                0
                            },
                        ..Default::default()
                    };
                    if GetOpenFileNameW(&mut dialog) != 0 {
                        if id == 43 {
                            let path = String::from_utf16_lossy(
                                &buf[..buf.iter().position(|&v| v == 0).unwrap_or(buf.len())],
                            );
                            let text = fs::read_to_string(path)
                                .map_err(|_| crate::lang::tr("请选择 UTF-8 编码的文本文件"))?;
                            if text.len() > 900000 || text.contains('\0') {
                                return Err(
                                    crate::lang::tr("请选择小于 900 KB 的纯文本文件").into()
                                );
                            }
                            let text = text
                                .trim_start_matches('\u{feff}')
                                .replace("\r\n", "\n")
                                .replace('\n', "\r\n");
                            SendMessageW(self.body, 0xc2, 1, wide(&text).as_ptr() as isize);
                        } else if multi {
                            let mut parts = Vec::new();
                            let mut start = 0;
                            while start < buf.len() {
                                let len = buf[start..]
                                    .iter()
                                    .position(|&v| v == 0)
                                    .unwrap_or(buf.len() - start);
                                if len == 0 {
                                    break;
                                }
                                parts.push(String::from_utf16_lossy(&buf[start..start + len]));
                                start += len + 1;
                            }
                            let selected: Vec<String> = if parts.len() <= 1 {
                                parts
                            } else {
                                let dir = Path::new(&parts[0]);
                                parts[1..]
                                    .iter()
                                    .map(|f| dir.join(f).to_string_lossy().into_owned())
                                    .collect()
                            };
                            if !selected.is_empty() {
                                let count = selected.len();
                                let existing = query(self.body);
                                let mut next = existing.trim_end_matches(['\r', '\n']).to_owned();
                                for p in selected {
                                    if !next.is_empty() {
                                        next.push_str("\r\n");
                                    }
                                    next.push_str(&p);
                                }
                                set(self.body, &next);
                                night::scroll(self.body);
                                self.stats();
                                self.refresh(rules);
                                set(
                                    self.status,
                                    crate::lang::tr(
                                        "可继续添加文件或换行写附带文字，点击「保存」生效。",
                                    ),
                                );
                                night::toast(
                                    self.win,
                                    &match crate::lang::index() {
                                        1 => format!("已新增 {count} 個檔案，點擊「保存」生效。"),
                                        2 => format!("Added {count} file(s). Click Save to apply."),
                                        _ => format!("已添加 {count} 个文件，点击「保存」生效。"),
                                    },
                                    false,
                                );
                            }
                        } else {
                            SetWindowTextW(self.body, buf.as_ptr());
                            self.stats();
                            self.refresh(rules);
                        }
                    }
                }
                11 | 12 => {
                    let line = if id == 11 {
                        if MessageBoxW(
                            self.win,
                            wide(crate::lang::tr("确定删除这条规则？")).as_ptr(),
                            w!("QuickKeys"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) != IDYES
                        {
                            return Ok(false);
                        }
                        None
                    } else {
                        Some(self.line()?)
                    };
                    let (data, next) = change(&self.data, self.index, line).map_err(|_| {
                        crate::lang::tr(
                            "请检查快捷键是否已被其他规则使用，以及名称和内容是否有效。",
                        )
                    })?;
                    let mut shadowed_warning = false;
                    if id == 12 {
                        let idx = self.index.unwrap_or(next.len() - 1);
                        let edited = &next[idx];
                        if edited.enabled && !edited.opts.string.is_empty() {
                            for (i, r) in next.iter().enumerate() {
                                if i == idx || !r.enabled {
                                    continue;
                                }
                                match trigger::conflict_kind(&edited.opts, &r.opts) {
                                    Some(trigger::Conflict::Duplicate) => {
                                        return Err(crate::lang::tr(
                                            "相同窗口下已有这个触发串，请更换或停用旧条目。",
                                        )
                                        .into());
                                    }
                                    Some(trigger::Conflict::Shadowed) => {
                                        shadowed_warning = true;
                                    }
                                    None => {}
                                }
                            }
                        }
                    }
                    self.persist(data)?;
                    *rules = next;
                    set(self.filter, "");
                    self.group_filter.clear();
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
                    self.refresh(rules);
                    let item = if id == 12 {
                        let i = self.index.unwrap_or(rules.len() - 1);
                        Some((i, &rules[i]))
                    } else {
                        None
                    };
                    self.load(
                        item,
                        item.map_or(RuleKind::Text, |(_, r)| RuleKind::from_action(&r.action)),
                    );
                    if shadowed_warning {
                        night::toast(
                            self.win,
                            crate::lang::tr("已保存，但触发串与已有立即触发条目存在前缀重叠。"),
                            true,
                        );
                    } else {
                        night::toast(
                            self.win,
                            if id == 12 {
                                crate::lang::tr("已保存，立即生效。")
                            } else {
                                crate::lang::tr("已删除。")
                            },
                            false,
                        );
                    }
                    return Ok(true);
                }
                13 => {
                    if tray::icon(self.win, self.on, windows_sys::Win32::UI::Shell::NIM_MODIFY) {
                        ShowWindow(self.win, SW_HIDE);
                    } else {
                        ShowWindow(self.win, SW_MINIMIZE);
                    }
                }
                _ => {}
            }
        }
        Ok(false)
    }
}

impl Panel {
    pub fn handle_update_events(&mut self) {
        for ev in updater::drain_events() {
            updater::set_busy(false);
            match ev {
                updater::UpdateEvent::UpToDate(_tag, silent) => {
                    updater::set_cached_release(None);
                    if silent {
                        continue;
                    }
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  ·  {}",
                            updater::VERSION,
                            crate::lang::tr("已是最新版本")
                        ),
                    );
                    set(self.ctrl(49), crate::lang::tr("发布页"));
                    unsafe {
                        InvalidateRect(self.ctrl(49), null(), 0);
                    }
                    night::toast(self.win, crate::lang::tr("当前已是最新版本。"), false);
                }
                updater::UpdateEvent::Available(info, silent) => {
                    let tag = info.tag.clone();
                    updater::set_cached_release(Some(info.clone()));
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  →  {} {}",
                            updater::VERSION,
                            crate::lang::tr("发现新版本"),
                            tag
                        ),
                    );
                    set(
                        self.ctrl(49),
                        &format!("{} {}", crate::lang::tr("立即更新"), tag),
                    );
                    unsafe {
                        InvalidateRect(self.ctrl(49), null(), 0);
                    }
                    let window_hidden = unsafe { IsWindowVisible(self.win) == 0 };
                    if silent && window_hidden {
                        let title = match crate::lang::index() {
                            1 => format!("QuickKeys 發現新版本 {tag}"),
                            2 => format!("QuickKeys {tag} Available"),
                            _ => format!("QuickKeys 发现新版本 {tag}"),
                        };
                        let body = match crate::lang::index() {
                            1 => format!(
                                "目前版本 v{}。點擊此通知開啟設定並確認更新（全程 SHA-256 校驗）。",
                                updater::VERSION
                            ),
                            2 => format!(
                                "Current v{}. Click to open Preferences and review the SHA-256 verified update.",
                                updater::VERSION
                            ),
                            _ => format!(
                                "当前版本 v{}。点击此通知打开设置并确认更新（全程 SHA-256 校验）。",
                                updater::VERSION
                            ),
                        };
                        tray::notify(self.win, &title, &body);
                        continue;
                    }
                    let prompt = match crate::lang::index() {
                        1 => format!(
                            "發現新版本 {}（當前 v{}）。是否立即下載並自動更新？Data 文件夾會完整保留。",
                            tag, updater::VERSION
                        ),
                        2 => format!(
                            "New version {} available (current v{}). Download and update now? Your Data folder will be preserved.",
                            tag, updater::VERSION
                        ),
                        _ => format!(
                            "发现新版本 {}（当前 v{}）。是否立即下载并自动更新？Data 文件夹会完整保留。",
                            tag, updater::VERSION
                        ),
                    };
                    let answer = unsafe {
                        MessageBoxW(
                            self.win,
                            wide(&prompt).as_ptr(),
                            w!("QuickKeys"),
                            MB_YESNO | MB_ICONINFORMATION,
                        )
                    };
                    if answer == IDYES {
                        set(
                            self.ctrl(25),
                            &format!(
                                "QuickKeys v{}  ·  {}",
                                updater::VERSION,
                                crate::lang::tr("正在下载更新并校验…")
                            ),
                        );
                        night::toast(
                            self.win,
                            crate::lang::tr("正在下载更新并校验 SHA-256…"),
                            false,
                        );
                        updater::download_async(self.win, info);
                    }
                }
                updater::UpdateEvent::CheckFailed(err, silent) => {
                    if silent {
                        continue;
                    }
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  ·  {}",
                            updater::VERSION,
                            crate::lang::tr("检查更新失败")
                        ),
                    );
                    night::toast(
                        self.win,
                        &format!("{}: {err}", crate::lang::tr("检查更新失败")),
                        true,
                    );
                }
                updater::UpdateEvent::ReadyToApply(stage, tag, sha256) => {
                    if !self.discard() {
                        let _ = std::fs::remove_file(&stage);
                        return;
                    }
                    let _ = self.save_ui();
                    match updater::launch_self_replace(&stage, &sha256) {
                        Ok(()) => {
                            night::toast(
                                self.win,
                                &format!("{} {tag}…", crate::lang::tr("正在应用更新")),
                                false,
                            );
                            unsafe {
                                PostQuitMessage(0);
                            }
                        }
                        Err(e) => {
                            let _ = std::fs::remove_file(&stage);
                            night::toast(
                                self.win,
                                &format!("{}: {e}", crate::lang::tr("安装更新失败")),
                                true,
                            );
                        }
                    }
                }
                updater::UpdateEvent::InstallFailed(err) => {
                    set(
                        self.ctrl(25),
                        &format!(
                            "QuickKeys v{}  ·  {}",
                            updater::VERSION,
                            crate::lang::tr("下载更新失败")
                        ),
                    );
                    night::toast(
                        self.win,
                        &format!("{}: {err}", crate::lang::tr("下载更新失败")),
                        true,
                    );
                }
            }
        }
    }

    fn apply(&self) {
        unsafe {
            let zoom = match ((self.prefs >> 8) & 255) as i32 {
                z @ 80..=140 => z / 10 * 10,
                _ => 100,
            };
            set(self.ctrl(85), &format!("{zoom}%"));
            for (cid, bit) in [
                (52, 1 << 0),
                (53, 1 << 1),
                (54, 1 << 2),
                (55, 1 << 3),
                (56, 1 << 4),
                (58, 1 << 7),
                (66, 1 << 16),
                (67, 1 << 17),
            ] {
                night::toggle(self.ctrl(cid), self.prefs & bit != 0);
            }
            night::toggle(self.ctrl(68), autostart_enabled());
            night::toggle(self.ctrl(78), self.sensitive_guard());
            night::toggle(self.ctrl(119), self.encrypted);
            night::toggle(self.ctrl(128), self.confirm_risky_open());
            night::toggle(self.ctrl(120), self.auto_update_check());
            night::scale(self.win, zoom, self.prefs & 8 != 0);
            night::theme(self.win, self.prefs);
            night::motion(self.prefs & 1 != 0);
            SetWindowPos(
                self.win,
                if self.prefs & 4 != 0 {
                    HWND_TOPMOST
                } else {
                    HWND_NOTOPMOST
                },
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
            SendMessageW(
                self.body,
                WM_SETFONT,
                night::font(if self.prefs & 8 != 0 { 18 } else { 15 }) as usize,
                1,
            );
            night::scroll(self.body);
        }
    }

    fn resize(&self, width: i32, height: i32) {
        unsafe {
            let mut a = RECT {
                left: 0,
                top: 0,
                right: width.clamp(
                    layout::MIN[0],
                    GetSystemMetrics(SM_CXSCREEN).max(layout::MIN[0]),
                ),
                bottom: height.clamp(
                    layout::MIN[1],
                    GetSystemMetrics(SM_CYSCREEN).max(layout::MIN[1]),
                ),
            };
            AdjustWindowRect(&mut a, WS_OVERLAPPEDWINDOW, 0);
            SetWindowPos(
                self.win,
                null_mut(),
                0,
                0,
                a.right - a.left,
                a.bottom - a.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn save_ui(&self) -> Result<(), String> {
        unsafe {
            let mut p = WINDOWPLACEMENT {
                length: size_of::<WINDOWPLACEMENT>() as u32,
                ..Default::default()
            };
            GetWindowPlacement(self.win, &mut p);
            let r = p.rcNormalPosition;
            let mut a = RECT::default();
            AdjustWindowRect(&mut a, WS_OVERLAPPEDWINDOW, 0);
            let ui_path = self.path.with_extension("ui");
            if let Some(parent) = ui_path.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = fs::create_dir_all(parent);
            }
            fs::write(
                ui_path,
                format!(
                    "{} {} {} {}",
                    self.prefs,
                    r.right - r.left - a.right + a.left,
                    r.bottom - r.top - a.bottom + a.top,
                    crate::lang::index()
                ),
            )
            .map_err(|e| e.to_string())
        }
    }

    fn backup(&mut self, export: bool, rules: &mut Vec<Rule>) -> Result<bool, String> {
        unsafe {
            let mut buf = vec![0u16; 32768];
            let mut dlg = OPENFILENAMEW {
                lStructSize: size_of::<OPENFILENAMEW>() as u32,
                hwndOwner: self.win,
                lpstrFile: buf.as_mut_ptr(),
                nMaxFile: 32768,
                lpstrFilter: w!("QuickKeys (*.qkeys)\0*.qkeys\0"),
                lpstrDefExt: w!("qkeys"),
                Flags: OFN_NOCHANGEDIR
                    | OFN_PATHMUSTEXIST
                    | if export {
                        OFN_OVERWRITEPROMPT
                    } else {
                        OFN_FILEMUSTEXIST
                    },
                ..Default::default()
            };
            let ok = if export {
                GetSaveFileNameW(&mut dlg)
            } else {
                GetOpenFileNameW(&mut dlg)
            };
            if ok == 0 {
                return Ok(false);
            }
            let path = PathBuf::from(String::from_utf16_lossy(
                &buf[..buf.iter().position(|x| *x == 0).unwrap_or(buf.len())],
            ));
            if path
                .extension()
                .is_none_or(|s| !s.eq_ignore_ascii_case("qkeys"))
            {
                return Err(crate::lang::tr("请使用 .qkeys 文件").into());
            }
            if export {
                if self.encrypted {
                    let warn = match crate::lang::index() {
                        1 => "當前短語庫已啟用本機加密，匯出的 .qkeys 檔案將以明文保存以便跨機遷移。繼續匯出嗎？",
                        2 => "Your library is encrypted locally, but exported .qkeys files are saved in plaintext for portability. Continue?",
                        _ => "当前短语库已启用本机加密，导出的 .qkeys 文件将以明文保存以便跨机迁移。继续导出吗？",
                    };
                    if MessageBoxW(
                        self.win,
                        wide(warn).as_ptr(),
                        wide(crate::lang::tr("导出短语库")).as_ptr(),
                        MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
                    ) != IDYES
                    {
                        return Ok(false);
                    }
                }
                fs::write(path, &self.data).map_err(|e| e.to_string())?;
                night::toast(self.win, crate::lang::tr("已导出已保存的短语库。"), false);
                return Ok(false);
            }
            let (data, _) = vault::read_text(&path)?;
            let next = parse(&data)?;
            let open_count = next
                .iter()
                .filter(|r| matches!(r.action, Action::Open(_)))
                .count();
            let risky_targets: Vec<String> = next
                .iter()
                .filter_map(|r| match &r.action {
                    Action::Open(p) if trigger::is_risky_open_target(p) => {
                        Some(p.chars().take(80).collect::<String>())
                    }
                    _ => None,
                })
                .collect();
            let risky_count = risky_targets.len();
            let sample_lines = if risky_targets.is_empty() {
                String::new()
            } else {
                let mut lines = String::from("\r\n");
                for t in risky_targets.iter().take(3) {
                    lines.push_str(&format!("  • {t}\r\n"));
                }
                if risky_targets.len() > 3 {
                    lines.push_str("  • …");
                }
                lines
            };
            let security_note = if risky_count > 0 {
                match crate::lang::index() {
                    1 => format!("\r\n\r\n⚠ 安全提醒：包含 {open_count} 條開啟檔案/網址規則（其中 {risky_count} 條指向可執行程式、腳本或外部協議）：{sample_lines}\r\n請僅匯入完全信任的檔案。"),
                    2 => format!("\r\n\r\nWarning: contains {open_count} open-file/URL rule(s), including {risky_count} executable/script/external target(s):{sample_lines}\r\nOnly restore trusted files."),
                    _ => format!("\r\n\r\n⚠ 安全提醒：包含 {open_count} 条打开文件/网址规则（其中 {risky_count} 条指向可执行程序、脚本或外部协议）：{sample_lines}\r\n请仅恢复完全信任的文件。"),
                }
            } else if open_count > 0 {
                match crate::lang::index() {
                    1 => format!("\r\n\r\n提示：其中包含 {open_count} 條開啟檔案/網址規則，請僅恢復可信檔案。"),
                    2 => format!("\r\n\r\nNote: includes {open_count} open-file/URL rule(s). Only restore trusted files."),
                    _ => format!("\r\n\r\n提示：其中包含 {open_count} 条打开文件/网址规则，请仅恢复可信文件。"),
                }
            } else {
                String::new()
            };
            if MessageBoxW(
                self.win,
                wide(&match crate::lang::index() {
                    1 => format!(
                        "恢復 {} 條規則將替換現有短語庫和未保存內容。繼續嗎？{security_note}",
                        next.len()
                    ),
                    2 => format!(
                        "Restore {} rules? This replaces your library and unsaved edits. Continue?{security_note}",
                        next.len()
                    ),
                    _ => format!(
                        "恢复 {} 条规则将替换现有短语库和未保存内容。继续吗？{security_note}",
                        next.len()
                    ),
                })
                .as_ptr(),
                wide(crate::lang::tr("恢复短语库")).as_ptr(),
                MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
            ) != IDYES
            {
                return Ok(false);
            }
            let pre_restore = self
                .path
                .with_file_name("Backups")
                .join("before-restore.qkeys");
            vault::write_backup(&pre_restore, &self.data, self.encrypted)?;
            self.persist(data)?;
            *rules = next;
            let (on, launcher, pause_key) = keys::settings_ext(&self.data);
            self.on = on;
            self.launcher = launcher;
            self.pause_key = pause_key;
            self.excludes = keys::excludes(&self.data);
            set(self.ctrl(24), &self.excludes.join(", "));
            set(self.filter, "");
            self.group_filter.clear();
            SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
            self.refresh(rules);
            self.load(None, RuleKind::Text);
            night::toast(self.win, crate::lang::tr("短语库已恢复。"), false);
            Ok(true)
        }
    }
}
