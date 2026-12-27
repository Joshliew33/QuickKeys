use super::*;
use std::{fs, io::Write, path::PathBuf};
use windows_sys::Win32::{System::LibraryLoader::GetModuleHandleW, UI::Controls::Dialogs::*};
pub static RESTART: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub const RECREATE: u32 = WM_APP + 4;
pub const EVENT: u32 = WM_APP + 1;
unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        if m != 0 && m == RESTART.load(std::sync::atomic::Ordering::Relaxed) {
            PostMessageW(h, RECREATE, 0, 0);
            return 0;
        }
        if m == WM_ACTIVATEAPP && w == 0 {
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
        match m {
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
pub struct Panel {
    pub win: HWND,
    filter: HWND,
    list: HWND,
    name: HWND,
    key: HWND,
    shortcut: Option<u16>,
    pub on: bool,
    pub launcher: u16,
    pub capture: usize,
    body: HWND,
    status: HWND,
    kind: HWND,
    baseline: (String, String, Option<u16>, bool, trigger::Options),
    hits: Vec<usize>,
    index: Option<usize>,
    data: String,
    path: PathBuf,
    labels: Vec<(HWND, &'static str)>,
    prefs: u32,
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
    pub fn new(data: String, path: PathBuf, rules: &[Rule]) -> Self {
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
                right: 1120,
                bottom: 752,
            };
            AdjustWindowRect(&mut area, style, 0);
            let win = CreateWindowExW(
                WS_EX_COMPOSITED,
                class,
                wide(crate::lang::tr("QuickKeys   ·   快捷短语")).as_ptr(),
                WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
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
                (80, "暮光紫"),
                (81, "极光青"),
                (82, "晚霞粉"),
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
                (57, "还原窗口大小"),
            ] {
                button(id, label, 0, 0, 100);
            }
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
            windows_sys::Win32::UI::Controls::SetWindowTheme(
                preview,
                w!("DarkMode_Explorer"),
                null(),
            );
            button(50, "设置", 235, 19, 71);
            button(51, "操作", 164, 19, 64);
            button(15, "搜索快捷键", 540, 21, 238);
            button(16, "启用", 790, 21, 174);
            button(13, "托盘", 22, 614, 150);
            button(14, "退出", 184, 614, 122);
            button(1, "新建短语", 18, 160, 142);
            button(2, "文件或网址", 168, 160, 142);
            for (i, t) in ["全部", "短语", "文件"].iter().enumerate() {
                button(70 + i, t, 18 + i as i32 * 98, 205, 96);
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
                    | WS_VSCROLL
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
            let key = button(6, "未设置", 724, 113, 240);
            button(20, "启用此条", 844, 471, 120);
            field(21, 372, 424, 188);
            field(22, 660, 424, 292);
            button(44, "收起选项  −", 490, 471, 102);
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
            ]
            .iter()
            .enumerate()
            {
                button(
                    30 + i,
                    t,
                    360 + (i % 4) as i32 * 155,
                    512 + (i / 4) as i32 * 38,
                    146,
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
            windows_sys::Win32::UI::Controls::SetWindowTheme(body, w!("DarkMode_Explorer"), null());
            night::scroll(body);
            night::scroll(list);
            button(8, "日期", 360, 342, 106);
            button(9, "时间", 476, 342, 106);
            button(10, "选择文件…", 360, 342, 160);
            button(40, "预览", 746, 342, 104);
            button(41, "更多", 860, 342, 104);
            button(42, "取消修改", 728, 614, 102);
            button(11, "删除", 654, 614, 68);
            button(12, "保存", 840, 614, 124);
            add(97, w!("STATIC"), "", 360, 610, 286, 21, 0);
            let status = add(98, w!("STATIC"), "", 360, 610, 286, 56, 0);
            let (on, launcher) = keys::settings(&data);
            let saved = fs::read_to_string(path.with_extension("ui")).unwrap_or_default();
            let mut vals = saved
                .split_whitespace()
                .filter_map(|s| s.parse::<u32>().ok());
            let prefs = vals.next().unwrap_or(3);
            let mut p = Self {
                labels: labels.into_inner(),
                prefs,
                win,
                filter,
                list,
                name,
                key,
                shortcut: None,
                on,
                launcher,
                capture: 0,
                body,
                status,
                kind,
                baseline: Default::default(),
                hits: vec![],
                index: None,
                data,
                path,
            };
            night::reflow(win);
            p.apply();
            if prefs & 2 != 0
                && let (Some(w), Some(h)) = (vals.next(), vals.next())
            {
                p.resize(w as i32, h as i32);
            }
            p.buttons();
            p.refresh(rules);
            let first = rules.first().map(|r| (0, r));
            p.load(
                first,
                first.is_some_and(|(_, r)| matches!(r.action, Action::Open(_))),
            );
            ShowWindow(win, SW_SHOW);
            night::reflow(win);
            SetFocus(if rules.is_empty() || night::narrow(win) {
                body
            } else {
                list
            });
            p
        }
    }
    fn refresh(&mut self, rules: &[Rule]) {
        self.hits = refresh(rules, &query(self.filter), self.list, None);
        unsafe {
            night::update(self.win, |v| v.empty = self.hits.is_empty(), false);
            let selected = GetWindowLongPtrW(self.list, GWLP_USERDATA);
            let hits = search(rules, &query(self.filter));
            let files = hits
                .iter()
                .filter(|&&i| matches!(rules[i].action, Action::Open(_)))
                .count();
            let counts = [hits.len(), hits.len() - files, files];
            for i in 0..3 {
                let h = self.ctrl(70 + i);
                set(
                    h,
                    &format!(
                        "{}  {}",
                        [
                            crate::lang::tr("全部"),
                            crate::lang::tr("短语"),
                            crate::lang::tr("文件")
                        ][i as usize],
                        counts[i as usize]
                    ),
                );
                SetWindowLongPtrW(h, GWLP_USERDATA, (i as isize == selected) as isize);
                windows_sys::Win32::Graphics::Gdi::InvalidateRect(h, null(), 0);
            }
        }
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
        }
    }
    fn ctrl(&self, id: i32) -> HWND {
        unsafe { GetDlgItem(self.win, id) }
    }
    fn checked(&self, id: i32) -> bool {
        unsafe { GetWindowLongPtrW(self.ctrl(id), GWLP_USERDATA) != 0 }
    }
    fn options(&self) -> trigger::Options {
        trigger::Options {
            flags: (0..8).fold(0, |v, i| v | ((self.checked(30 + i) as u8) << i)),
            string: query(self.ctrl(21)),
            window: query(self.ctrl(22)),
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
                .unwrap_or(crate::lang::tr("录制快捷键").into()),
        );
        set(
            self.ctrl(15),
            &match crate::lang::index() {
                1 => format!("搜索   {}", keys::label(self.launcher)),
                2 => format!("Search   {}", keys::label(self.launcher)),
                _ => format!("搜索   {}", keys::label(self.launcher)),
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
    }
    fn persist(&mut self, data: String) -> Result<(), String> {
        let backup = self.path.with_file_name("Backups").join("previous.qkeys");
        fs::write(backup, &self.data).map_err(|e| match crate::lang::index() {
            1 => format!("備份失敗：{e}"),
            2 => format!("Backup failed. {e}"),
            _ => format!("备份失败：{e}"),
        })?;
        let tmp = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        let save = || -> std::io::Result<()> {
            let mut f = fs::File::create_new(&tmp)?;
            f.write_all(data.as_bytes())?;
            f.sync_all()?;
            drop(f);
            fs::rename(&tmp, &self.path)
        };
        save().map_err(|e| match crate::lang::index() {
            1 => format!("無法保存。{e}"),
            2 => format!("Save failed. {e}"),
            _ => format!("无法保存。{e}"),
        })?;
        self.data = data;
        Ok(())
    }
    pub fn record(&mut self, k: Option<u16>, rules: &[Rule]) -> Result<(), String> {
        let mode = std::mem::take(&mut self.capture);
        self.buttons();
        set(self.status, "");
        if let Some(key) = k
            && (rules
                .iter()
                .enumerate()
                .any(|(i, r)| r.key == k && (mode == 15 || Some(i) != self.index))
                || mode == 6 && key == self.launcher)
        {
            return Err(crate::lang::tr("该组合键已在使用，请换一个。").into());
        }
        if mode == 15 {
            let key = k.ok_or(crate::lang::tr("搜索快捷键不能为空"))?;
            self.persist(keys::update(&self.data, self.on, key))?;
            self.launcher = key;
        } else {
            self.shortcut = k;
            self.stats();
            set(self.status, crate::lang::tr("点击保存后生效。"));
        }
        self.buttons();
        Ok(())
    }
    fn discard(&self) -> bool {
        self.snapshot() == self.baseline
            || unsafe {
                MessageBoxW(
                    self.win,
                    wide(crate::lang::tr("有未保存的修改。放弃这些修改吗？")).as_ptr(),
                    w!("QuickKeys"),
                    MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
                ) == IDYES
            }
    }
    fn open(&self) -> bool {
        query(self.kind) == crate::lang::tr("文件或网址")
    }
    fn load(&mut self, item: Option<(usize, &Rule)>, open: bool) {
        self.index = item.map(|v| v.0);
        self.shortcut = item.and_then(|(_, r)| r.key);
        let mut opts = item.map(|(_, r)| r.opts.clone()).unwrap_or_default();
        if item.is_none() && !open && self.prefs & 16 != 0 {
            opts.flags |= 32;
        }
        set(self.ctrl(21), &opts.string);
        set(self.ctrl(22), &opts.window);
        night::toggle(self.ctrl(20), item.is_none_or(|(_, r)| r.enabled));
        for i in 0..8 {
            night::toggle(self.ctrl(30 + i), opts.flags & (1 << i) != 0);
        }
        self.buttons();
        let mut name = "";
        let mut body = "";
        if let Some((_, r)) = item {
            name = &r.name;

            body = match &r.action {
                Action::Open(s) | Action::Text(s) => s,
            };
        }
        set(self.name, name);
        set(self.body, &body.replace('\n', "\r\n"));
        set(
            self.kind,
            if open {
                crate::lang::tr("文件或网址")
            } else {
                crate::lang::tr("快捷短语")
            },
        );
        unsafe {
            {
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
            night::update(
                self.win,
                |v| {
                    v.file = open;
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
            if open {
                crate::lang::tr("选择文件或粘贴网址，然后保存。")
            } else if self.index.is_some() {
                ""
            } else {
                crate::lang::tr("描述留空时，自动使用正文首行。")
            },
        );
    }
    fn line(&self) -> Result<String, String> {
        let body = query(self.body).replace("\r\n", "\n");
        if body.trim().is_empty() {
            return Err(crate::lang::tr("请先填写内容").into());
        }
        if self.open() && body.contains('\n') {
            return Err(crate::lang::tr("请只填写一个路径或网址").into());
        }
        let mut name = query(self.name);
        if name.trim().is_empty() {
            name = body
                .trim()
                .lines()
                .next()
                .unwrap()
                .replace('|', " ")
                .chars()
                .take(28)
                .collect();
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
        if self.open() && !opts.string.is_empty() {
            return Err(crate::lang::tr("输入触发串仅适用于短语。").into());
        }
        let (kind, value) = if self.open() {
            ("open", body)
        } else {
            ("phrase", encode(&body))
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
    pub fn event(&mut self, w: usize, rules: &mut Vec<Rule>) -> Result<bool, String> {
        let id = w & 65535;
        let code = w >> 16;
        if id == 94 {
            self.stats();
            return Ok(false);
        }
        if matches!(id,1|2|4..=12|20..=22|30..=37|42|45|61|64) || code == EN_CHANGE as usize {
            unsafe {
                SetTimer(self.win, 94, 100, None);
            }
        }
        unsafe {
            match id {
                91..=93 => {
                    use crate::lang::{index, select, tr};
                    let file = self.open();
                    let folded = query(self.ctrl(44)) == tr("展开选项  ＋");
                    let old = index();
                    select(id - 91);
                    if let Err(e) = self.save_ui() {
                        select(old);
                        return Err(e);
                    }
                    for &(h, label) in &self.labels {
                        set(h, tr(label));
                    }
                    if folded {
                        set(self.ctrl(44), tr("展开选项  ＋"));
                    }
                    set(
                        self.kind,
                        if file {
                            tr("文件或网址")
                        } else {
                            tr("快捷短语")
                        },
                    );
                    set(self.win, tr("QuickKeys   ·   快捷短语"));
                    SendMessageW(
                        self.filter,
                        0x1501,
                        0,
                        wide(tr("搜索短语库")).as_ptr() as isize,
                    );
                    self.buttons();
                    self.stats();
                    self.refresh(rules);
                    set(self.status, tr("设置已保存。"));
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
                    self.prefs = (self.prefs & 255) | ((z as u32) << 8);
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
                80..=82 => {
                    self.prefs = (self.prefs & !96) | (((id - 80) as u32) << 5);
                    night::theme(self.win, self.prefs);
                    self.save_ui()?;
                }
                52..=56 => {
                    if id == 56
                        && self.prefs & 16 == 0
                        && MessageBoxW(
                            self.win,
                            wide(crate::lang::tr(
                                "使用剪贴板粘贴将覆盖当前剪贴板内容。是否启用？",
                            ))
                            .as_ptr(),
                            w!("QuickKeys"),
                            MB_YESNO | MB_ICONQUESTION,
                        ) != IDYES
                    {
                        return Ok(false);
                    }
                    self.prefs ^= 1 << (id - 52);
                    self.apply();
                    self.save_ui()?;
                    set(self.status, crate::lang::tr("设置已保存。"));
                }
                57 => {
                    ShowWindow(self.win, SW_RESTORE);
                    self.resize(1120, 752);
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
                        matches!(rules[i].action, Action::Open(_)),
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
                    set(
                        self.status,
                        crate::lang::tr("副本已清除快捷键和触发串，保存后新增。"),
                    );
                }
                62 => {
                    if !typing::clipboard(self.win, &query(self.body).replace("\r\n", "\n")) {
                        return Err(crate::lang::tr("复制失败").into());
                    }
                    set(self.status, crate::lang::tr("已复制正文。"));
                }
                63 | 64 => return self.backup(id == 63, rules),
                65 => {
                    set(self.filter, "");
                    night::update(
                        self.win,
                        |v| {
                            v.settings = false;
                            v.library = true;
                        },
                        true,
                    );
                    SetFocus(self.filter);
                }
                70..=72 => {
                    SetWindowLongPtrW(self.list, GWLP_USERDATA, (id - 70) as isize);
                    self.refresh(rules);
                }
                6 | 15 => {
                    if id == 15 {
                        night::page_scroll(self.win, 7);
                    }
                    self.capture = id;
                    set(self.ctrl(id as i32), crate::lang::tr("请按组合键…"));
                    set(
                        self.status,
                        crate::lang::tr("按组合键或 F1–F11，Esc 取消，退格清除。"),
                    );
                    return Ok(true);
                }
                16 => {
                    self.persist(keys::update(&self.data, !self.on, self.launcher))?;
                    self.on = !self.on;
                    self.buttons();
                    return Ok(true);
                }
                18 => tray::show(self.win),
                19 => tray::menu(self.win, self.on),
                14 => {
                    if self.discard() {
                        let _ = self.save_ui();
                        PostQuitMessage(0);
                    }
                }
                1 | 2 => {
                    if !self.discard() {
                        return Ok(false);
                    }
                    self.load(None, id == 2);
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
                            matches!(rules[i].action, Action::Open(_)),
                        );
                    }
                }
                35 if self.checked(35) => set(
                    self.status,
                    crate::lang::tr("剪贴板粘贴会覆盖原有剪贴板内容。"),
                ),
                44 => {
                    let hide = IsWindowVisible(self.ctrl(30)) != 0;
                    night::update(self.win, |v| v.fold = hide, false);
                    set(
                        self.ctrl(44),
                        if hide {
                            crate::lang::tr("展开选项  ＋")
                        } else {
                            crate::lang::tr("收起选项  −")
                        },
                    );
                }
                111..=114 => {
                    let cmd = id - 110;
                    if cmd > 0 {
                        for (id, mask) in [(35, 1), (37, 2)] {
                            night::toggle(self.ctrl(id), (cmd - 1) & mask != 0);
                        }
                        set(
                            self.status,
                            crate::lang::tr("发送方式已更改，点击保存后生效。"),
                        );
                    }
                }
                40 => {
                    let text = render(&query(self.body), self.checked(37));
                    set(self.ctrl(95), &text);
                    set(self.ctrl(90), crate::lang::tr("复制全文"));
                    night::update(self.win, |v| v.preview = true, true);
                    SetFocus(self.ctrl(95));
                    SendMessageW(self.ctrl(95), 0xb1, 0, 0);
                }
                90 => {
                    if typing::clipboard(self.win, &query(self.ctrl(95)).replace("\r\n", "\n")) {
                        set(self.ctrl(90), crate::lang::tr("已复制"));
                    } else {
                        return Err(crate::lang::tr("剪贴板忙，请重试。").into());
                    }
                }
                101..=106 => {
                    let cmd = id - 100;
                    match cmd {
                        1 | 2 => {
                            SendMessageW(
                                self.body,
                                0xc2,
                                1,
                                if cmd == 1 { w!("\r\n") } else { w!("\t") } as isize,
                            );
                        }
                        3 => {
                            PostMessageW(self.win, EVENT, 43, 0);
                        }
                        4 => {
                            if !typing::clipboard(self.win, &query(self.body).replace("\r\n", "\n"))
                            {
                                return Err(crate::lang::tr("无法复制").into());
                            }
                        }
                        5 => {
                            SendMessageW(self.body, 0xb1, 0, -1);
                        }
                        6 => {
                            SendMessageW(self.body, WM_UNDO, 0, 0);
                        }
                        _ => {}
                    }
                    SetFocus(self.body);
                }
                42 => {
                    let item = self.index.map(|i| (i, &rules[i]));
                    self.load(
                        item,
                        item.is_some_and(|(_, r)| matches!(r.action, Action::Open(_))),
                    );
                }
                8 | 9 => {
                    SendMessageW(
                        self.body,
                        0xc2,
                        1,
                        if id == 8 { w!("{date}") } else { w!("{time}") } as isize,
                    );
                    SetFocus(self.body);
                }
                10 | 43 => {
                    let mut buf = vec![0; 32768];
                    let mut dialog = OPENFILENAMEW {
                        lStructSize: size_of::<OPENFILENAMEW>() as u32,
                        hwndOwner: self.win,
                        lpstrFile: buf.as_mut_ptr(),
                        nMaxFile: 32768,
                        Flags: OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR,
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
                        } else {
                            SetWindowTextW(self.body, buf.as_ptr());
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
                    if id == 12 {
                        let idx = self.index.unwrap_or(next.len() - 1);
                        let edited = &next[idx];
                        if edited.enabled
                            && !edited.opts.string.is_empty()
                            && next.iter().enumerate().any(|(i, r)| {
                                i != idx
                                    && r.enabled
                                    && r.opts.window.eq_ignore_ascii_case(&edited.opts.window)
                                    && (if r.opts.flags & edited.opts.flags & 2 != 0 {
                                        r.opts.string == edited.opts.string
                                    } else {
                                        r.opts.string.eq_ignore_ascii_case(&edited.opts.string)
                                    })
                            })
                        {
                            return Err(crate::lang::tr(
                                "相同窗口下已有这个触发串，请更换或停用旧条目。",
                            )
                            .into());
                        }
                    }
                    self.persist(data)?;
                    *rules = next;
                    set(self.filter, "");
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
                        item.is_some_and(|(_, r)| matches!(r.action, Action::Open(_))),
                    );
                    set(
                        self.status,
                        if id == 12 {
                            crate::lang::tr("已保存，立即生效。")
                        } else {
                            crate::lang::tr("已删除。")
                        },
                    );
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
    fn apply(&self) {
        unsafe {
            let zoom = match (self.prefs >> 8) as i32 {
                z @ 80..=140 => z / 10 * 10,
                _ => 100,
            };
            set(self.ctrl(85), &format!("{zoom}%"));
            for i in 52..=56 {
                night::toggle(self.ctrl(i), self.prefs & (1 << (i - 52)) != 0)
            }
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
            fs::write(
                self.path.with_extension("ui"),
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
                fs::write(path, &self.data).map_err(|e| e.to_string())?;
                set(self.status, crate::lang::tr("已导出已保存的短语库。"));
                return Ok(false);
            }
            let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
            let next = parse(&data)?;
            if MessageBoxW(
                self.win,
                wide(&match crate::lang::index(){1=>format!("恢復 {} 條規則將替換現有短語庫和未保存內容。只恢復可信文件。繼續嗎？",
                    next.len()
                ),2=>format!("Restore {} rules? This replaces your library and unsaved edits. Only restore trusted files.",
                    next.len()
                ),_=>format!(
                    "恢复 {} 条规则将替换现有短语库和未保存内容。只恢复可信文件。继续吗？",
                    next.len()
                )})
                .as_ptr(),
                wide(crate::lang::tr("恢复短语库")).as_ptr(),
                MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING,
            ) != IDYES
            {
                return Ok(false);
            }
            fs::write(self.path.with_extension("previous.qkeys"), &self.data)
                .map_err(|e| e.to_string())?;
            self.persist(data)?;
            *rules = next;
            (self.on, self.launcher) = keys::settings(&self.data);
            set(self.filter, "");
            SetWindowLongPtrW(self.list, GWLP_USERDATA, 0);
            self.refresh(rules);
            self.load(None, false);
            set(self.status, crate::lang::tr("短语库已恢复。"));
            Ok(true)
        }
    }
}
