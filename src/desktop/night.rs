use super::*;
use std::cell::{Cell, RefCell};
use windows_sys::Win32::{
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    System::Registry::*,
    UI::{Controls::*, HiDpi::GetDpiForWindow},
};

#[derive(Clone, Copy)]
pub struct Colors {
    pub base: u32,
    pub rail: u32,
    pub card: u32,
    pub well: u32,
    pub line: u32,
    pub glow: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub primary: u32,
    pub surface: u32,
    pub light: bool,
}

const THEMES: [Colors; 4] = [
    // 0: Obsidian (Linear / Vercel flagship charcoal)
    Colors {
        base: 0x0b0c0f,
        rail: 0x0f1116,
        card: 0x14171f,
        well: 0x1a1e28,
        line: 0x262b38,
        glow: 0x3b4257,
        text: 0xf4f5f8,
        muted: 0x8e96a8,
        accent: 0x818cf8,
        primary: 0x6366f1,
        surface: 0x1f2431,
        light: false,
    },
    // 1: Midnight (Nordic deep slate & glacier teal)
    Colors {
        base: 0x090e12,
        rail: 0x0d141a,
        card: 0x121b22,
        well: 0x17232c,
        line: 0x233440,
        glow: 0x344e60,
        text: 0xedf6f9,
        muted: 0x84a0ae,
        accent: 0x2dd4bf,
        primary: 0x0d9488,
        surface: 0x1b2934,
        light: false,
    },
    // 2: Velvet (warm satin obsidian & champagne rose)
    Colors {
        base: 0x100d10,
        rail: 0x161216,
        card: 0x1c171d,
        well: 0x241e26,
        line: 0x352c38,
        glow: 0x4f4153,
        text: 0xf9f3f6,
        muted: 0xa694a0,
        accent: 0xe8a0b8,
        primary: 0xc2557d,
        surface: 0x2b232e,
        light: false,
    },
    // 3: Porcelain (macOS / Notion warm alabaster light)
    Colors {
        base: 0xf5f6f8,
        rail: 0xedeff3,
        card: 0xffffff,
        well: 0xf7f8fa,
        line: 0xdfe3ec,
        glow: 0xffffff,
        text: 0x131722,
        muted: 0x646e82,
        accent: 0x4f46e5,
        primary: 0x4f46e5,
        surface: 0xe7eaf1,
        light: true,
    },
];

thread_local! {
    static PALETTE: Cell<usize> = const { Cell::new(0) };
    static DPI: Cell<i32> = const { Cell::new(96) };
    static RUNNING: Cell<bool> = const { Cell::new(true) };
    static CAPTURE_ID: Cell<usize> = const { Cell::new(0) };
    static LIST_HOVER: Cell<(usize, i32)> = const { Cell::new((0, -1)) };
    static POPUP_META: RefCell<(usize, String, String)> = const { RefCell::new((0, String::new(), String::new())) };
    static TOAST_WIN: Cell<usize> = const { Cell::new(0) };
    static TOAST_DATA: RefCell<(String, bool)> = const { RefCell::new((String::new(), false)) };
    static TIP_WIN: Cell<usize> = const { Cell::new(0) };
    static TIP_TEXT: RefCell<String> = const { RefCell::new(String::new()) };
    static TIP_TARGET: Cell<usize> = const { Cell::new(0) };
    static VIEW: Cell<layout::View> = Cell::new(layout::View::default());
    static OFFSET: Cell<i32> = const { Cell::new(0) };
    static MAX_SCROLL: Cell<i32> = const { Cell::new(0) };
    static PAGE_SB_AT: Cell<Option<std::time::Instant>> = const { Cell::new(None) };
    static LIST_SB_AT: Cell<Option<(usize, std::time::Instant)>> = const { Cell::new(None) };
    static SCALE: Cell<i32> = const { Cell::new(100) };
    static BUSY: Cell<bool> = const { Cell::new(false) };
    static MOTION: Cell<bool> = const { Cell::new(true) };
    static ANIM: RefCell<Vec<(usize, std::time::Instant, bool)>> = const { RefCell::new(Vec::new()) };
    static HOVER: Cell<usize> = const { Cell::new(0) };
}

pub fn colors() -> Colors {
    THEMES[PALETTE.get().min(3)]
}

pub fn system_light() -> bool {
    unsafe {
        let mut key: HKEY = null_mut();
        let sub = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize");
        if RegOpenKeyExW(HKEY_CURRENT_USER, sub, 0, KEY_READ, &mut key) != 0 {
            return false;
        }
        let mut val: u32 = 0;
        let mut size = size_of::<u32>() as u32;
        let ok = RegQueryValueExW(
            key,
            w!("AppsUseLightTheme"),
            null_mut(),
            null_mut(),
            (&mut val as *mut u32).cast(),
            &mut size,
        ) == 0;
        RegCloseKey(key);
        ok && val != 0
    }
}

pub fn sync_dpi(win: HWND) {
    unsafe {
        let d = GetDpiForWindow(win) as i32;
        if d >= 72 {
            DPI.set(d);
        }
    }
}

pub fn px(v: i32) -> i32 {
    (v * DPI.get() * SCALE.get() + 4800) / 9600
}

pub fn zoom() -> i32 {
    SCALE.get()
}

pub fn touch_list_scroll(owner: HWND, list: HWND) {
    LIST_SB_AT.set(Some((list as usize, std::time::Instant::now())));
    unsafe {
        SetTimer(owner, 87, 1100, None);
    }
}

pub fn set_running(on: bool) {
    RUNNING.set(on);
}

pub fn set_capture(id: usize) {
    CAPTURE_ID.set(id);
}

pub fn set_popup_meta(count: usize, app: &str, preview: &str) {
    POPUP_META.with(|m| {
        let mut m = m.borrow_mut();
        m.0 = count;
        m.1 = app.to_owned();
        m.2 = preview.to_owned();
    });
}

unsafe extern "system" fn toast_proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if !dc.is_null() {
                    let mut r = RECT::default();
                    GetClientRect(h, &mut r);
                    let c = colors();
                    TOAST_DATA.with(|d| {
                        let (ref msg, warn) = *d.borrow();
                        let dot = if warn { 0xff9d6c } else { 0x4be3a5 };
                        let fill = if c.light {
                            0x181b24
                        } else {
                            blend(c.card, dot, 0.1)
                        };
                        let draw = |canvas: Canvas| {
                            canvas.solid([0, 0, r.right, r.bottom], fill);
                            if r.right > px(16) {
                                canvas.solid(
                                    [px(8), 0, r.right - px(16), 1],
                                    blend(fill, 0xffffff, 0.14),
                                );
                            }
                            canvas.aa_rect(
                                [px(14), r.bottom / 2 - px(4), px(8), px(8)],
                                fill,
                                dot,
                                dot,
                                px(4) as f32,
                            );
                            canvas.text_semi(
                                msg,
                                [px(28), 0, r.right - px(40), r.bottom],
                                0xf6f7ff,
                                13,
                                false,
                            );
                        };
                        if let Some(buf) = BackBuffer::new(dc, 0, 0, r.right, r.bottom) {
                            draw(Canvas(buf.dc()));
                        } else {
                            draw(Canvas(dc));
                        }
                    });
                }
                EndPaint(h, &ps);
                0
            }
            WM_TIMER if w == 1 => {
                KillTimer(h, 1);
                ShowWindow(h, SW_HIDE);
                0
            }
            WM_LBUTTONUP => {
                KillTimer(h, 1);
                ShowWindow(h, SW_HIDE);
                0
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => 0,
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

pub fn toast(win: HWND, text: &str, warn: bool) {
    TOAST_DATA.with(|d| {
        let mut d = d.borrow_mut();
        d.0 = text.to_owned();
        d.1 = warn;
    });
    unsafe {
        let mut h = TOAST_WIN.get() as HWND;
        if h.is_null() || IsWindow(h) == 0 {
            let class = w!("QuickKeysToast");
            let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(toast_proc),
                hInstance: instance,
                lpszClassName: class,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                ..Default::default()
            });
            h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class,
                w!(""),
                WS_POPUP,
                0,
                0,
                240,
                38,
                win,
                null_mut(),
                instance,
                null(),
            );
            if h.is_null() {
                return;
            }
            TOAST_WIN.set(h as usize);
        }
        let dot = if warn { 0xff9d6c } else { 0x4be3a5 };
        let dark: u32 = 1;
        let round: u32 = 2; // DWMWCP_ROUND
        let border = rgb(blend(colors().well, dot, 0.55));
        for (attr, val) in [(20, dark), (33, round), (34, border)] {
            DwmSetWindowAttribute(h, attr, (&val as *const u32).cast(), 4);
        }
        if IsWindowVisible(win) == 0 {
            return;
        }
        let mut wr = RECT::default();
        GetWindowRect(win, &mut wr);
        let win_w = (wr.right - wr.left).max(px(300));
        let text_w = text
            .chars()
            .map(|ch| if ch.is_ascii() { px(8) } else { px(14) })
            .sum::<i32>();
        let tw = (text_w + px(48)).clamp(px(170), (win_w - px(48)).max(px(170)));
        let th = px(38);
        let tx = wr.left + (win_w - tw) / 2;
        let ty = wr.bottom - th - px(26);
        SetWindowPos(
            h,
            HWND_TOP,
            tx,
            ty,
            tw,
            th,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(h, null(), 0);
        SetTimer(h, 1, 2400, None);
    }
}

fn tooltip_for(id: i32) -> Option<&'static str> {
    let s = match id {
        52 => "开启开关滑动、按钮悬停等流畅过渡动画；关闭后界面切换更直接省资源。",
        66 => "自动跟随 Windows 系统的浅色 / 深色模式切换主题。",
        55 => "单独加大正文输入框的字号，编辑较长内容时更清晰。",
        54 => "让 QuickKeys 主窗口始终显示在其他软件窗口最前面。",
        53 => "下次打开主窗口时自动恢复上次调整好的窗口大小。",
        57 => "一键将主窗口尺寸恢复为默认大小。",
        56 => "新建短语时默认采用「剪贴板粘贴」方式发送，速度快且不易受输入法影响。",
        58 => "新建短语或发送文件时默认开启：粘贴发送后自动还原你原来剪贴板里的文字。",
        67 => "启动 QuickKeys 时直接收起到右下角系统托盘，不主动弹出主窗口。",
        68 => "登录 Windows 时自动在后台启动 QuickKeys。",
        78 => "进入密码管理器（如 KeePass、1Password、Bitwarden）或系统密码框时自动暂停监控与输入。",
        119 => "使用当前 Windows 账户加密本地短语库与自动备份，其他账户或电脑无法直接查看。",
        128 => "通过快捷键启动 .exe、脚本或外部协议前弹窗二次确认；关闭后直接启动。",
        120 => "启动 5 秒后静默检查一次新版本并提醒（不会自动下载）；关闭后完全离线运行。",
        15 => "点击设置全局快捷搜索（Spotlight）的唤出快捷键。",
        69 => "点击设置一键暂停或恢复全部快捷键的全局组合键。",
        74 => "保存上方排除应用列表，在这些软件中将自动禁用触发串与文本输入。",
        48 => "立即检查 GitHub Releases 是否有新版本。",
        49 => "打开发布页，或在发现新版本时一键校验 SHA-256 并热升级。",
        1 => "新建快捷短语：设置快捷键或触发串，一键输出常用文字。",
        129 => "新建「发送文件」：按快捷键向微信、QQ 等聊天窗口依次发送多个文件和文字。",
        2 => "新建「文件或网址」：按快捷键直接打开单个本地文件、软件或网页。",
        70 => "显示全部规则（短语、发送文件和打开文件/网址）。",
        71 => "只显示文字快捷短语规则。",
        72 => "只显示「发送文件」和「文件或网址」规则。",
        73 => "按自定义分组或置顶状态筛选列表。",
        50 => "打开偏好设置：调整主题、语言、字号、安全选项与检查更新（Ctrl+,）。",
        51 => "打开快捷操作菜单：调整顺序、创建副本、导出或恢复短语库。",
        13 => "隐藏主窗口到右下角系统托盘，继续在后台响应快捷键。",
        14 => "完全退出 QuickKeys，停止后台快捷键与触发串监听。",
        17 => "置顶后在快捷搜索和置顶筛选中优先显示。",
        16 => "一键暂停或恢复全部全局快捷键与输入触发串。",
        6 => "点击后直接按键盘设置快捷键（支持 F1–F11 或组合键）；再点一次或按 Esc 取消。",
        27 => "快速挑选未占用的常用快捷键，或一键清除当前快捷键。",
        8 => "在光标处插入 {date}，发送时自动替换为当天日期。",
        9 => "在光标处插入 {time}，发送时自动替换为当前时间。",
        46 => "在光标处插入 {cursor}，展开后光标会自动移回这个位置方便继续输入。",
        47 => "在光标处插入 {clipboard}，发送时自动嵌入当前剪贴板里的文字。",
        45 => "切换发送方式：键盘输入、剪贴板粘贴、原样键入或原样粘贴。",
        40 => "查看实际发送效果（解析日期时间变量，或预览「发送文件」的分步顺序与文件状态）。",
        41 => "更多编辑工具：插入日期时间、星期、换行、制表符、读取文本文件等。",
        10 if VIEW.get().mode == 2 => {
            "可按住 Ctrl 一次多选多个文件加入发送列表，下方可直接换行写附带文字。"
        }
        10 => "选择一个本地文件或程序，按快捷键即可快速打开。",
        44 => "展开或收起更多高级触发与发送选项。",
        20 => "控制这条规则是否生效；关闭后保留内容但不会触发。",
        11 => "删除当前选中的这条规则（删除前会弹窗确认）。",
        42 => "放弃本次未保存的改动，还原为上次保存的内容。",
        12 => "保存当前规则修改并立即生效（Ctrl+S）。",
        26 => "发送文件和文字时，每粘贴一项后自动按回车发送；关闭则只粘贴不回车。",
        30 => "输完触发串最后一个字符立刻展开，不需要再按空格或回车。",
        31 => "触发串严格区分英文字母大小写。",
        32 => "执行前先弹窗询问，点「是」后才会发送或打开。",
        33 => "非立即触发时，展开后自动删掉触发末尾输入的空格或标点。",
        34 => "紧跟在其他字母或数字后面输入触发串也能生效，无需前面留空格。",
        35 => "通过剪贴板 Ctrl+V 粘贴发送，适合长文本或防输入法错乱。",
        36 => "展开短语时保留刚输入的触发串，不自动退格删除。",
        37 => "不解析 {date}、{time}、{clipboard} 等变量，按原文原样发送。",
        38 => "粘贴发送完成后，自动把剪贴板恢复成你原本复制的内容。",
        39 => "键盘输入换行时改发 Shift+Enter，避免在聊天软件里提前发出去。",
        _ => return None,
    };
    Some(crate::lang::tr(s))
}

unsafe extern "system" fn tip_proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if !dc.is_null() {
                    let mut r = RECT::default();
                    GetClientRect(h, &mut r);
                    let c = colors();
                    let fill = if c.light {
                        0x1c202b
                    } else {
                        blend(c.card, c.accent, 0.1)
                    };
                    let border = if c.light {
                        0x2e3546
                    } else {
                        blend(c.line, c.accent, 0.45)
                    };
                    let pad_x = px(12);
                    let pad_y = px(8);
                    TIP_TEXT.with(|t| {
                        let msg = t.borrow();
                        let draw = |hdc: HDC| {
                            let canvas = Canvas(hdc);
                            canvas.solid([0, 0, r.right, r.bottom], fill);
                            canvas.aa_rect(
                                [0, 0, r.right, r.bottom],
                                fill,
                                fill,
                                border,
                                px(8) as f32,
                            );
                            let old = SelectObject(hdc, font(13));
                            SetTextColor(hdc, rgb(0xf4f6ff));
                            SetBkMode(hdc, TRANSPARENT as i32);
                            let mut tr = RECT {
                                left: pad_x,
                                top: pad_y,
                                right: (r.right - pad_x).max(pad_x + 1),
                                bottom: (r.bottom - pad_y).max(pad_y + 1),
                            };
                            DrawTextW(
                                hdc,
                                wide(&msg).as_ptr(),
                                -1,
                                &mut tr,
                                DT_WORDBREAK | DT_NOPREFIX,
                            );
                            SelectObject(hdc, old);
                        };
                        if let Some(buf) = BackBuffer::new(dc, 0, 0, r.right, r.bottom) {
                            draw(buf.dc());
                        } else {
                            draw(dc);
                        }
                    });
                }
                EndPaint(h, &ps);
                0
            }
            WM_MOUSEWHEEL | WM_MOUSEHWHEEL => 0,
            _ => DefWindowProcW(h, m, w, l),
        }
    }
}

pub fn hide_tip(owner: HWND) {
    TIP_TARGET.set(0);
    unsafe {
        if !owner.is_null() {
            KillTimer(owner, 88);
            KillTimer(owner, 89);
        }
        let h = TIP_WIN.get() as HWND;
        if !h.is_null() && IsWindow(h) != 0 {
            ShowWindow(h, SW_HIDE);
        }
    }
}

pub fn tip_hover(owner: HWND, h: HWND) {
    unsafe {
        let valid = !h.is_null()
            && GetParent(h) == owner
            && CAPTURE_ID.get() == 0
            && tooltip_for(GetDlgCtrlID(h)).is_some();
        let next = if valid { h as usize } else { 0 };
        if TIP_TARGET.get() == next {
            return;
        }
        hide_tip(owner);
        if next != 0 {
            TIP_TARGET.set(next);
            SetTimer(owner, 88, 280, None);
        }
    }
}

fn show_active_tip(owner: HWND) {
    unsafe {
        let target = TIP_TARGET.get() as HWND;
        if target.is_null()
            || IsWindow(target) == 0
            || IsWindowVisible(owner) == 0
            || IsWindowVisible(target) == 0
            || CAPTURE_ID.get() != 0
        {
            hide_tip(owner);
            return;
        }
        let mut pt = POINT::default();
        GetCursorPos(&mut pt);
        if WindowFromPoint(pt) != target {
            hide_tip(owner);
            return;
        }
        let Some(text) = tooltip_for(GetDlgCtrlID(target)) else {
            hide_tip(owner);
            return;
        };
        TIP_TEXT.with(|t| *t.borrow_mut() = text.to_owned());

        let mut h = TIP_WIN.get() as HWND;
        if h.is_null() || IsWindow(h) == 0 {
            let class = w!("QuickKeysTip");
            let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: Some(tip_proc),
                hInstance: instance,
                lpszClassName: class,
                hCursor: LoadCursorW(null_mut(), IDC_ARROW),
                ..Default::default()
            });
            h = CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
                class,
                w!(""),
                WS_POPUP,
                0,
                0,
                200,
                40,
                owner,
                null_mut(),
                instance,
                null(),
            );
            if h.is_null() {
                return;
            }
            TIP_WIN.set(h as usize);
        }
        let dark: u32 = 1;
        let round: u32 = 2; // DWMWCP_ROUND
        let border = rgb(blend(colors().line, colors().accent, 0.45));
        for (attr, val) in [(20, dark), (33, round), (34, border)] {
            DwmSetWindowAttribute(h, attr, (&val as *const u32).cast(), 4);
        }

        let mut mon = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromWindow(target, MONITOR_DEFAULTTONEAREST), &mut mon);
        let work = mon.rcWork;

        let pad_x = px(12);
        let pad_y = px(8);
        let max_text_w = px(320).min((work.right - work.left - px(48)).max(px(180)));
        let mut calc = RECT {
            left: 0,
            top: 0,
            right: max_text_w,
            bottom: 0,
        };
        let dc = GetDC(h);
        if !dc.is_null() {
            let old = SelectObject(dc, font(13));
            DrawTextW(
                dc,
                wide(text).as_ptr(),
                -1,
                &mut calc,
                DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
            );
            SelectObject(dc, old);
            ReleaseDC(h, dc);
        }
        let tw = (calc.right - calc.left).clamp(px(120), max_text_w) + pad_x * 2;
        let th = (calc.bottom - calc.top).max(px(18)) + pad_y * 2;

        let mut cr = RECT::default();
        GetWindowRect(target, &mut cr);
        let tx = (cr.left + px(4)).clamp(work.left + px(8), (work.right - tw - px(8)).max(work.left));
        let below = cr.bottom + px(6);
        let above = cr.top - th - px(6);
        let ty = if below + th <= work.bottom - px(8) {
            below
        } else {
            above.max(work.top + px(8))
        };
        SetWindowPos(
            h,
            HWND_TOPMOST,
            tx,
            ty,
            tw,
            th,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(h, null(), 0);
        SetTimer(owner, 89, 450, None);
    }
}

pub fn theme(win: HWND, prefs: u32) {
    let manual = ((prefs >> 5) & 3) as usize;
    let idx = if prefs & (1 << 16) != 0 {
        if system_light() {
            3
        } else if manual == 3 {
            0
        } else {
            manual
        }
    } else {
        manual
    };
    PALETTE.set(idx.min(3));
    title(win);
    unsafe {
        let theme_name = if colors().light {
            w!("Explorer")
        } else {
            w!("DarkMode_Explorer")
        };
        SetWindowTheme(win, theme_name, null());
        let mut child = GetWindow(win, GW_CHILD);
        while !child.is_null() {
            let id = GetDlgCtrlID(child);
            if matches!(id, 4 | 7 | 95) {
                scroll(child);
            }
            child = GetWindow(child, GW_HWNDNEXT);
        }
        RedrawWindow(
            win,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN,
        );
    }
}

pub fn style_popup(win: HWND) {
    let c = colors();
    unsafe {
        let dark = u32::from(!c.light);
        let round: u32 = 2; // DWMWCP_ROUND
        let border = rgb(blend(c.line, c.accent, 0.45));
        for (attr, val) in [(20, dark), (33, round), (34, border)] {
            DwmSetWindowAttribute(win, attr, (&val as *const u32).cast(), 4);
        }
    }
}

pub fn title(h: HWND) {
    let c = colors();
    unsafe {
        let dark = u32::from(!c.light);
        let border = rgb(blend(c.line, c.accent, 0.28));
        for (attr, value) in [
            (20, dark),
            (34, border),
            (35, rgb(c.base)),
            (36, rgb(c.muted)),
        ] {
            DwmSetWindowAttribute(h, attr, (&value as *const u32).cast(), 4);
        }
    }
}

fn rgb(v: u32) -> u32 {
    v.swap_bytes() >> 8
}

pub fn brush(v: u32) -> HBRUSH {
    thread_local! {
        static CACHE: RefCell<Vec<(u32, usize)>> = const { RefCell::new(Vec::new()) };
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(&(_, h)) = cache.iter().find(|&&(c, _)| c == v) {
            return h as HBRUSH;
        }
        let h = unsafe { CreateSolidBrush(rgb(v)) as usize };
        cache.push((v, h));
        h as HBRUSH
    })
}

fn has_cascadia_mono() -> bool {
    static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *HAS.get_or_init(|| std::path::Path::new(r"C:\Windows\Fonts\CascadiaMono.ttf").is_file())
}

fn make_font(size: i32, weight: i32, mono: bool) -> HFONT {
    type FontKey = (i32, i32, i32, bool);
    thread_local! {
        static CACHE: RefCell<Vec<(FontKey, usize)>> = const { RefCell::new(Vec::new()) };
    }
    let key = (size, DPI.get() * SCALE.get(), weight, mono);
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some(&(_, h)) = cache.iter().find(|&&(k, _)| k == key) {
            return h as HFONT;
        }
        let height = -((size * DPI.get() * SCALE.get() + 4800) / 9600).max(10);
        let face = if mono {
            if has_cascadia_mono() {
                w!("Cascadia Mono")
            } else {
                w!("Consolas")
            }
        } else {
            w!("Microsoft YaHei")
        };
        let h = unsafe {
            CreateFontW(
                height,
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face,
            ) as usize
        };
        cache.push((key, h));
        h as HFONT
    })
}

pub fn font(size: i32) -> HFONT {
    // Use native Microsoft YaHei Regular (400) and Bold (700) weights to avoid
    // blurry GDI synthetic semibold (600) rendering on Chinese text.
    make_font(size, if size >= 18 { 700 } else { 400 }, false)
}

pub fn font_semi(size: i32) -> HFONT {
    make_font(size, 700, false)
}

pub fn mono_font(size: i32) -> HFONT {
    make_font(size, 400, true)
}

pub(crate) struct BackBuffer {
    dst: HDC,
    mem: HDC,
    bmp: HBITMAP,
    old: HGDIOBJ,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

impl BackBuffer {
    pub(crate) fn new(dst: HDC, x: i32, y: i32, w: i32, h: i32) -> Option<Self> {
        if w <= 0 || h <= 0 {
            return None;
        }
        unsafe {
            let mem = CreateCompatibleDC(dst);
            if mem.is_null() {
                return None;
            }
            let bmp = CreateCompatibleBitmap(dst, w, h);
            if bmp.is_null() {
                DeleteDC(mem);
                return None;
            }
            let old = SelectObject(mem, bmp);
            if x != 0 || y != 0 {
                SetViewportOrgEx(mem, -x, -y, null_mut());
            }
            Some(Self {
                dst,
                mem,
                bmp,
                old,
                x,
                y,
                w,
                h,
            })
        }
    }

    pub(crate) fn dc(&self) -> HDC {
        self.mem
    }
}

impl Drop for BackBuffer {
    fn drop(&mut self) {
        unsafe {
            if self.x != 0 || self.y != 0 {
                SetViewportOrgEx(self.mem, 0, 0, null_mut());
            }
            BitBlt(
                self.dst, self.x, self.y, self.w, self.h, self.mem, 0, 0, SRCCOPY,
            );
            SelectObject(self.mem, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.mem);
        }
    }
}

pub(crate) struct Canvas(pub(crate) HDC);

impl Canvas {
    fn image(&self, x: i32, y: i32, w: i32, h: i32, buf: &[u8]) {
        if w <= 0 || h <= 0 {
            return;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 24,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(buf.len(), ((w * 3 + 3) & !3) as usize * h as usize);
        unsafe {
            SetDIBitsToDevice(
                self.0,
                x,
                y,
                w as u32,
                h as u32,
                0,
                0,
                0,
                h as u32,
                buf.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
            );
        }
    }

    pub(crate) fn glyph(&self, id: usize, x: i32, y: i32, color: u32, bg: u32) {
        let atlas = include_bytes!("../../assets/glyphs.bin");
        let mut buf = [0u8; 56 * 18];
        for row in 0..18 {
            for col in 0..18 {
                let a = atlas[id * 324 + row * 18 + col];
                let start = row * 56 + col * 3;
                buf[start..start + 3]
                    .copy_from_slice(&blend(bg, color, a as f32 / 255.).to_le_bytes()[..3]);
            }
        }
        self.image(x, y, 18, 18, &buf);
    }

    pub(crate) fn solid(&self, [x, y, width, height]: [i32; 4], color: u32) {
        if width <= 0 || height <= 0 {
            return;
        }
        unsafe {
            let rect = RECT {
                left: x,
                top: y,
                right: x + width,
                bottom: y + height,
            };
            FillRect(self.0, &rect, brush(color));
        }
    }

    // Fast anti-aliased SDF rounded rectangle: uses GDI FillRect for interiors/straight edges
    // and only computes SDF pixels on the 4 small corner squares for large shapes.
    pub(crate) fn aa_rect(
        &self,
        [x, y, width, height]: [i32; 4],
        bg: u32,
        fill: u32,
        border: u32,
        radius: f32,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }
        let r = radius
            .min(width as f32 * 0.5)
            .min(height as f32 * 0.5)
            .max(0.0);
        let has_border = border != fill;
        if r <= 0.5 {
            self.solid([x, y, width, height], fill);
            if has_border {
                self.solid([x, y, width, 1], border);
                self.solid([x, y + height - 1, width, 1], border);
                self.solid([x, y, 1, height], border);
                self.solid([x + width - 1, y, 1, height], border);
            }
            return;
        }

        let ri = (r.ceil() as i32 + 1).min(width / 2).min(height / 2);
        if width * height > 5500 && ri > 0 && width > ri * 2 && height > ri * 2 {
            // Fast interior fill via hardware-accelerated GDI FillRect
            self.solid([x + ri, y, width - ri * 2, height], fill);
            self.solid([x, y + ri, ri, height - ri * 2], fill);
            self.solid([x + width - ri, y + ri, ri, height - ri * 2], fill);
            if has_border {
                self.solid([x + ri, y, width - ri * 2, 1], border);
                self.solid([x + ri, y + height - 1, width - ri * 2, 1], border);
                self.solid([x, y + ri, 1, height - ri * 2], border);
                self.solid([x + width - 1, y + ri, 1, height - ri * 2], border);
            }
            // Only rasterize the 4 small ri x ri corner tiles
            let stride = ((ri * 3 + 3) & !3) as usize;
            let mut corner = vec![0u8; stride * ri as usize];
            let half_w = width as f32 * 0.5;
            let half_h = height as f32 * 0.5;
            let bx = (half_w - r).max(0.0);
            let by = (half_h - r).max(0.0);
            for (cx, cy) in [
                (0, 0),
                (width - ri, 0),
                (0, height - ri),
                (width - ri, height - ri),
            ] {
                for ly in 0..ri {
                    let dy = ((cy + ly) as f32 + 0.5 - half_h).abs() - by;
                    let dy_pos = dy.max(0.0);
                    let row_off = ly as usize * stride;
                    for lx in 0..ri {
                        let dx = ((cx + lx) as f32 + 0.5 - half_w).abs() - bx;
                        let dx_pos = dx.max(0.0);
                        let dist =
                            (dx_pos * dx_pos + dy_pos * dy_pos).sqrt() + dx.max(dy).min(0.0) - r;
                        let cov = (0.5 - dist).clamp(0.0, 1.0);
                        let val = if cov <= 0.0 {
                            bg
                        } else if has_border {
                            let inner = (-0.5 - dist).clamp(0.0, 1.0);
                            blend(bg, blend(border, fill, inner), cov)
                        } else {
                            blend(bg, fill, cov)
                        };
                        let start = row_off + lx as usize * 3;
                        corner[start..start + 3].copy_from_slice(&val.to_le_bytes()[..3]);
                    }
                }
                self.image(x + cx, y + cy, ri, ri, &corner);
            }
            return;
        }

        let stride = ((width * 3 + 3) & !3) as usize;
        let mut pixels = vec![0u8; stride * height as usize];
        let half_w = width as f32 * 0.5;
        let half_h = height as f32 * 0.5;
        let bx = (half_w - r).max(0.0);
        let by = (half_h - r).max(0.0);
        for py in 0..height {
            let dy = (py as f32 + 0.5 - half_h).abs() - by;
            let dy_pos = dy.max(0.0);
            let row_off = py as usize * stride;
            for px_i in 0..width {
                let dx = (px_i as f32 + 0.5 - half_w).abs() - bx;
                let dx_pos = dx.max(0.0);
                let dist = (dx_pos * dx_pos + dy_pos * dy_pos).sqrt() + dx.max(dy).min(0.0) - r;
                let cov = (0.5 - dist).clamp(0.0, 1.0);
                let val = if cov <= 0.0 {
                    bg
                } else if has_border {
                    let inner = (-0.5 - dist).clamp(0.0, 1.0);
                    blend(bg, blend(border, fill, inner), cov)
                } else {
                    blend(bg, fill, cov)
                };
                let start = row_off + px_i as usize * 3;
                pixels[start..start + 3].copy_from_slice(&val.to_le_bytes()[..3]);
            }
        }
        self.image(x, y, width, height, &pixels);
    }

    // True alpha-blended rounded rectangle over arbitrary background pixels (e.g. gradient sky artwork).
    pub(crate) fn aa_rect_over(
        &self,
        [x, y, width, height]: [i32; 4],
        fill: u32,
        border: u32,
        radius: f32,
    ) {
        if width <= 0 || height <= 0 {
            return;
        }
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            let mem = CreateCompatibleDC(self.0);
            if mem.is_null() {
                return;
            }
            let mut bits: *mut core::ffi::c_void = null_mut();
            let bmp = CreateDIBSection(mem, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                DeleteDC(mem);
                return;
            }
            let old = SelectObject(mem, bmp);
            BitBlt(mem, 0, 0, width, height, self.0, x, y, SRCCOPY);
            let pixels = std::slice::from_raw_parts_mut(
                bits.cast::<u8>(),
                (width as usize) * (height as usize) * 4,
            );
            let r = radius
                .min(width as f32 * 0.5)
                .min(height as f32 * 0.5)
                .max(0.0);
            let has_border = border != fill;
            let half_w = width as f32 * 0.5;
            let half_h = height as f32 * 0.5;
            let bx = (half_w - r).max(0.0);
            let by = (half_h - r).max(0.0);
            for py in 0..height {
                let dy = (py as f32 + 0.5 - half_h).abs() - by;
                let dy_pos = dy.max(0.0);
                let row_off = py as usize * width as usize * 4;
                for px_i in 0..width {
                    let dx = (px_i as f32 + 0.5 - half_w).abs() - bx;
                    let dx_pos = dx.max(0.0);
                    let dist = (dx_pos * dx_pos + dy_pos * dy_pos).sqrt()
                        + dx.max(dy).min(0.0)
                        - r;
                    let cov = (0.5 - dist).clamp(0.0, 1.0);
                    if cov > 0.0 {
                        let start = row_off + px_i as usize * 4;
                        let bg = (pixels[start] as u32)
                            | ((pixels[start + 1] as u32) << 8)
                            | ((pixels[start + 2] as u32) << 16);
                        let fg = if has_border {
                            let inner = (-0.5 - dist).clamp(0.0, 1.0);
                            blend(border, fill, inner)
                        } else {
                            fill
                        };
                        let out = blend(bg, fg, cov);
                        let b = out.to_le_bytes();
                        pixels[start] = b[0];
                        pixels[start + 1] = b[1];
                        pixels[start + 2] = b[2];
                    }
                }
            }
            BitBlt(self.0, x, y, width, height, mem, 0, 0, SRCCOPY);
            SelectObject(mem, old);
            DeleteObject(bmp);
            DeleteDC(mem);
        }
    }

    pub(crate) fn text(&self, s: &str, [x, y, w, h]: [i32; 4], color: u32, size: i32, center: bool) {
        self.text_with_font(s, [x, y, w, h], color, font(size), center);
    }

    pub(crate) fn text_semi(
        &self,
        s: &str,
        [x, y, w, h]: [i32; 4],
        color: u32,
        size: i32,
        center: bool,
    ) {
        self.text_with_font(s, [x, y, w, h], color, font_semi(size), center);
    }

    pub(crate) fn text_mono(
        &self,
        s: &str,
        [x, y, w, h]: [i32; 4],
        color: u32,
        size: i32,
        center: bool,
    ) {
        self.text_with_font(s, [x, y, w, h], color, mono_font(size), center);
    }

    fn text_with_font(
        &self,
        s: &str,
        [x, y, w, h]: [i32; 4],
        color: u32,
        f: HFONT,
        center: bool,
    ) {
        if w <= 0 || h <= 0 {
            return;
        }
        unsafe {
            let old = SelectObject(self.0, f);
            SetTextColor(self.0, rgb(color));
            SetBkMode(self.0, TRANSPARENT as i32);
            DrawTextW(
                self.0,
                wide(s).as_ptr(),
                -1,
                &mut RECT {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + h,
                },
                DT_VCENTER
                    | DT_SINGLELINE
                    | DT_END_ELLIPSIS
                    | DT_NOPREFIX
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(self.0, old);
        }
    }

    // Procedural Retina-sharp ambient aurora header fading seamlessly into the sidebar rail.
    fn draw_brand_header(&self, idx: usize, [x, y, w, h]: [i32; 4]) {
        if w <= 0 || h <= 0 {
            return;
        }
        let c = THEMES[idx.min(3)];
        let stride = ((w * 3 + 3) & !3) as usize;
        let mut pixels = vec![0u8; stride * h as usize];
        let top_base = if c.light {
            blend(c.rail, c.card, 0.55)
        } else {
            blend(c.rail, c.card, 0.45)
        };
        for py in 0..h {
            let ty = py as f32 / h.max(1) as f32;
            let fade = (1.0 - ty).powf(1.45);
            let row_off = py as usize * stride;
            for px_i in 0..w {
                let tx = px_i as f32 / w.max(1) as f32;
                let dx1 = (tx - 0.16) * 1.45;
                let dy1 = (ty - 0.22) * 1.35;
                let glow1 = (1.0 - (dx1 * dx1 + dy1 * dy1).sqrt()).clamp(0.0, 1.0);
                let g1 = glow1 * glow1 * fade * if c.light { 0.14 } else { 0.24 };

                let dx2 = (tx - 0.86) * 1.3;
                let dy2 = (ty - 0.18) * 1.5;
                let glow2 = (1.0 - (dx2 * dx2 + dy2 * dy2).sqrt()).clamp(0.0, 1.0);
                let g2 = glow2 * glow2 * fade * if c.light { 0.08 } else { 0.14 };

                let mut val = blend(c.rail, top_base, fade);
                val = blend(val, c.accent, g1);
                val = blend(val, c.primary, g2);
                let start = row_off + px_i as usize * 3;
                pixels[start..start + 3].copy_from_slice(&val.to_le_bytes()[..3]);
            }
        }
        self.image(x, y, w, h, &pixels);
    }

    // Live miniature QuickKeys desktop window preview rendered using the theme's true palette.
    fn draw_theme_preview(&self, idx: usize, [x, y, w, h]: [i32; 4], host_bg: u32) {
        if w <= px(36) || h <= px(28) {
            return;
        }
        let t = THEMES[idx.min(3)];
        let r = px(8) as f32;
        self.aa_rect([x, y, w, h], host_bg, t.base, t.line, r);

        let rail_w = (w * 32 / 100).max(px(26));
        // Mini sidebar rail
        self.solid([x + 1, y + px(6), rail_w - 1, h - px(12)], t.rail);
        self.solid([x + px(6), y + 1, rail_w - px(6), h - 2], t.rail);
        self.solid([x + rail_w, y + 1, 1, h - 2], t.line);

        // Subtle traffic-light window dots in mini rail
        let dot_y = y + px(7);
        for (i, dot_c) in [0xef6b6b, 0xe8b95b, 0x56c982].into_iter().enumerate() {
            let dc = blend(t.rail, dot_c, if t.light { 0.8 } else { 0.72 });
            self.aa_rect(
                [x + px(7) + i as i32 * px(6), dot_y, px(4), px(4)],
                t.rail,
                dc,
                dc,
                px(2) as f32,
            );
        }

        // Mini sidebar rows (active + 2 quiet items)
        let row_x = x + px(6);
        let row_w = (rail_w - px(12)).max(px(12));
        let active_bg = blend(t.rail, t.accent, if t.light { 0.16 } else { 0.22 });
        self.aa_rect(
            [row_x, y + px(17), row_w, px(10)],
            t.rail,
            active_bg,
            blend(t.rail, t.accent, 0.4),
            px(3) as f32,
        );
        self.solid([row_x + px(4), y + px(21), (row_w * 58 / 100).max(px(6)), px(2)], t.accent);
        for i in 0..2 {
            let ry = y + px(31) + i * px(10);
            if ry + px(5) < y + h - px(4) {
                self.solid(
                    [row_x + px(3), ry, (row_w * (68 - i * 16) / 100).max(px(6)), px(3)],
                    blend(t.rail, t.muted, 0.45),
                );
            }
        }

        // Mini editor card on right
        let cx = x + rail_w + px(7);
        let cw = (w - rail_w - px(14)).max(px(20));
        let cy = y + px(10);
        let ch = (h - px(24)).max(px(18));
        self.aa_rect([cx, cy, cw, ch], t.base, t.card, t.line, px(5) as f32);
        if !t.light && cw > px(10) {
            self.solid([cx + px(4), cy + 1, cw - px(8), 1], blend(t.card, t.glow, 0.5));
        }
        // Mini title + content lines inside card
        let line_w = (cw - px(12)).max(px(8));
        self.solid([cx + px(6), cy + px(6), (line_w * 52 / 100).max(px(6)), px(3)], t.text);
        if ch > px(20) {
            self.aa_rect(
                [cx + px(6), cy + px(13), line_w, (ch - px(19)).max(px(8))],
                t.card,
                t.well,
                t.line,
                px(3) as f32,
            );
            self.solid(
                [cx + px(10), cy + px(17), (line_w * 65 / 100).max(px(6)), px(2)],
                blend(t.well, t.muted, 0.65),
            );
        }
        // Mini primary accent pill in bottom-right footer
        let pill_w = px(20).min(cw / 2).max(px(10));
        let pill_h = px(7);
        self.aa_rect(
            [cx + cw - pill_w, y + h - pill_h - px(4), pill_w, pill_h],
            t.base,
            t.primary,
            t.primary,
            px(3) as f32,
        );
    }

    // High-DPI Retina-sharp vector glyphs drawn via SDF anti-aliasing directly at current DPI.
    fn vector_plus(&self, cx: i32, cy: i32, size: i32, color: u32, bg: u32) {
        let thick = px(2).max(2);
        let half = size / 2;
        self.aa_rect(
            [cx - half, cy - thick / 2, size, thick],
            bg,
            color,
            color,
            thick as f32 * 0.5,
        );
        self.aa_rect(
            [cx - thick / 2, cy - half, thick, size],
            bg,
            color,
            color,
            thick as f32 * 0.5,
        );
    }

    fn vector_folder(&self, cx: i32, cy: i32, size: i32, color: u32, bg: u32) {
        let w = size;
        let h = (size * 78) / 100;
        let x = cx - w / 2;
        let y = cy - h / 2 + px(1);
        // Folder tab
        self.aa_rect(
            [x, y - px(3), w * 46 / 100, px(5)],
            bg,
            color,
            color,
            px(2) as f32,
        );
        // Folder body (outlined crisp look)
        self.aa_rect([x, y, w, h], bg, bg, color, px(3) as f32);
        let inset = px(2).max(1);
        self.aa_rect(
            [x + inset, y + inset, w - inset * 2, h - inset * 2],
            color,
            bg,
            bg,
            px(2) as f32,
        );
    }

    fn aa_card(&self, [x, y, w, h]: [i32; 4], bg: u32, fill: u32, border: u32, top_glow: u32, r: f32) {
        let c = colors();
        if c.light {
            // Subtle 3-layer soft elevation shadow on Porcelain light theme
            for (dy, alpha) in [(3, 0.025), (2, 0.045), (1, 0.065)] {
                let sh = blend(bg, 0x0b1220, alpha);
                self.aa_rect([x, y + dy, w, h], bg, sh, sh, r);
            }
        } else {
            let sh = blend(bg, 0x000000, 0.35);
            self.aa_rect([x, y + 1, w, h], bg, sh, sh, r);
        }
        self.aa_rect([x, y, w, h], bg, fill, border, r);
        let ri = r.ceil() as i32 + 1;
        if w > ri * 2 + 4 && h > 4 {
            // Subtle Linear-style 1px top inner highlight sheen
            self.solid([x + ri, y + 1, w - ri * 2, 1], top_glow);
        }
    }

    fn draw_keycap(&self, label: &str, right_x: i32, center_y: i32, bg: u32, accent_tint: bool) -> i32 {
        let c = colors();
        let char_w = px(8);
        let text_w = label
            .chars()
            .map(|ch| if ch.is_ascii() { char_w } else { px(13) })
            .sum::<i32>();
        let chip_w = (text_w + px(15)).min(px(136)).max(px(26));
        let chip_h = px(22);
        let left = right_x - chip_w;
        let top = center_y - chip_h / 2;
        let fill = if accent_tint {
            blend(bg, c.accent, if c.light { 0.1 } else { 0.14 })
        } else if c.light {
            blend(bg, c.card, 0.72)
        } else {
            blend(bg, c.surface, 0.72)
        };
        let border = if accent_tint {
            blend(bg, c.accent, if c.light { 0.34 } else { 0.42 })
        } else {
            blend(bg, c.line, 0.85)
        };
        let ink = if accent_tint {
            if c.light { c.accent } else { blend(c.accent, c.text, 0.25) }
        } else {
            c.muted
        };
        self.aa_rect([left, top, chip_w, chip_h], bg, fill, border, px(6) as f32);
        let hi = if c.light {
            0xffffff
        } else {
            blend(fill, 0xffffff, if accent_tint { 0.16 } else { 0.08 })
        };
        if chip_w > px(14) {
            self.solid([left + px(5), top + 1, chip_w - px(10), 1], hi);
        }
        self.text_mono(label, [left + px(4), top, chip_w - px(8), chip_h], ink, 11, true);
        left - px(6)
    }

    fn back(&self, popup: bool, h: HWND) {
        let c = colors();
        let mut r = RECT::default();
        unsafe {
            GetClientRect(h, &mut r);
        }
        self.solid([0, 0, r.right, r.bottom], c.base);

        if popup {
            // Spotlight header search slot
            self.aa_rect(
                [px(14), px(14), r.right - px(28), px(44)],
                c.base,
                c.well,
                blend(c.line, c.accent, 0.4),
                px(12) as f32,
            );
            self.glyph(7, px(24), px(27), c.accent, c.well);
            POPUP_META.with(|meta| {
                let (count, ref app, ref preview) = *meta.borrow();
                let badge = if app.is_empty() {
                    format!("{count}")
                } else {
                    format!("{count} · {app}")
                };
                let bw = (badge.chars().count() as i32 * px(7) + px(18)).min(px(148));
                let bx = r.right - px(24) - bw;
                let chip_bg = blend(c.well, c.accent, 0.12);
                self.aa_rect(
                    [bx, px(24), bw, px(24)],
                    c.well,
                    chip_bg,
                    blend(c.line, c.accent, 0.25),
                    px(8) as f32,
                );
                self.text_mono(&badge, [bx + px(4), px(24), bw - px(8), px(24)], c.muted, 11, true);

                // Bottom preview bar + shortcut legend
                let foot_top = r.bottom - px(74);
                self.solid([px(14), foot_top, r.right - px(28), 1], c.line);
                self.aa_rect(
                    [px(14), foot_top + px(8), r.right - px(28), px(30)],
                    c.base,
                    c.well,
                    c.line,
                    px(8) as f32,
                );
                self.text(
                    preview,
                    [px(26), foot_top + px(8), r.right - px(52), px(30)],
                    c.text,
                    13,
                    false,
                );
                self.text(
                    crate::lang::tr("↑ ↓ 选择      Enter 执行      Esc 取消"),
                    [px(18), foot_top + px(43), r.right - px(36), px(24)],
                    c.muted,
                    12,
                    false,
                );
            });
            return;
        }

        let s = get_scene(r.right, r.bottom);
        let off = OFFSET.get();
        let area = |[x, y, w, h]: [i32; 4]| [px(x), px(y) - off, px(w), px(h)];
        if s.rail > 0 {
            self.solid([0, 0, px(s.rail), r.bottom], c.rail);
            self.solid([px(s.rail) - 1, 0, 1, r.bottom], c.line);
            if s.rail == 326 && r.right >= px(900) {
                let banner = area([0, 0, 325, 92]);
                let theme_idx = PALETTE.get();
                self.draw_brand_header(theme_idx, banner);
                let on = RUNNING.get();
                let bx = banner[0] + px(16);
                let by = banner[1] + px(24);
                let bs = px(36);
                self.aa_rect_over(
                    [bx, by, bs, bs],
                    c.primary,
                    blend(c.primary, c.accent, 0.65),
                    px(10) as f32,
                );
                if bs > px(14) {
                    self.solid([bx + px(6), by + 1, bs - px(12), 1], blend(c.primary, 0xffffff, 0.32));
                }
                self.glyph(
                    8,
                    bx + (bs - 18) / 2,
                    by + (bs - 18) / 2,
                    0xffffff,
                    c.primary,
                );
                self.text_semi(
                    "QuickKeys",
                    [bx + bs + px(12), by - px(2), px(142), px(24)],
                    c.text,
                    17,
                    false,
                );
                let ver_label = format!("v{} · PORTABLE", updater::VERSION);
                self.text_mono(
                    &ver_label,
                    [bx + bs + px(12), by + px(21), px(142), px(16)],
                    c.muted,
                    10,
                    false,
                );
                let dot_color = if on { 0x34d399 } else { 0xf59e0b };
                let pill_bg = if c.light {
                    c.card
                } else {
                    blend(c.rail, dot_color, 0.14)
                };
                let pill_w = px(72);
                let pill_x = banner[0] + banner[2] - pill_w - px(14);
                let pill_y = banner[1] + px(29);
                self.aa_rect_over(
                    [pill_x, pill_y, pill_w, px(24)],
                    pill_bg,
                    blend(pill_bg, dot_color, if c.light { 0.42 } else { 0.48 }),
                    px(12) as f32,
                );
                self.aa_rect(
                    [pill_x + px(9), pill_y + px(8), px(7), px(7)],
                    pill_bg,
                    dot_color,
                    dot_color,
                    px(4) as f32,
                );
                self.text_semi(
                    if on {
                        crate::lang::tr("运行")
                    } else {
                        crate::lang::tr("暂停")
                    },
                    [pill_x + px(19), pill_y, pill_w - px(23), px(24)],
                    if c.light { c.text } else { blend(dot_color, c.text, 0.2) },
                    11,
                    true,
                );
            }
            // Subtle divider above sidebar bottom actions
            self.solid(
                [px(14), r.bottom - px(52), px(s.rail) - px(28), 1],
                c.line,
            );
        }

        // Unified segmented control pill track in sidebar
        if let Some(seg) = s.segmented {
            let seg_bg = if c.light {
                blend(c.rail, c.line, 0.45)
            } else {
                blend(c.base, c.rail, 0.35)
            };
            self.aa_rect(area(seg), c.rail, seg_bg, c.line, px(10) as f32);
        }

        // Sticky Action Footer backdrop on editor
        if let Some(fy) = s.footer_y {
            let fx = px(s.rail);
            let top = px(fy) - off;
            let foot_bg = if c.light {
                blend(c.base, c.card, 0.55)
            } else {
                blend(c.base, c.rail, 0.65)
            };
            self.solid([fx, top, r.right - fx, (r.bottom - top).max(px(120))], foot_bg);
            self.solid([fx, top, r.right - fx, 1], c.line);
        }

        let card_glow = if c.light {
            0xffffff
        } else {
            blend(c.card, c.glow, 0.45)
        };
        for card in s.cards {
            self.aa_card(area(card), c.base, c.card, c.line, card_glow, px(13) as f32);
        }
        for (label, b, size) in s.labels {
            if size >= 17 {
                self.text_semi(
                    label,
                    area(b),
                    if size >= 20 { c.text } else { blend(c.text, c.accent, 0.28) },
                    size,
                    false,
                );
            } else {
                self.text(label, area(b), c.muted, size, false);
            }
        }

        let focus = unsafe { GetFocus() };
        for (id, [x, y, w, height]) in s.nodes {
            let is_focused = focus == unsafe { GetDlgItem(h, id) };
            let edge = if is_focused { c.accent } else { c.line };
            let host_bg = if id == 3 { c.rail } else { c.card };
            let draw_field_box = |rect: [i32; 4], rad: f32| {
                if is_focused {
                    let halo = blend(host_bg, c.accent, if c.light { 0.16 } else { 0.24 });
                    self.aa_rect(
                        [rect[0] - 2, rect[1] - 2, rect[2] + 4, rect[3] + 4],
                        host_bg,
                        halo,
                        halo,
                        rad + 2.0,
                    );
                }
                self.aa_rect(rect, host_bg, c.well, edge, rad);
            };
            match id {
                3 => {
                    let box_rect = area([14, y - 6, w + 38, 36]);
                    draw_field_box(box_rect, px(10) as f32);
                    self.glyph(
                        7,
                        px(22),
                        px(y + 12) - off - 9,
                        if is_focused { c.accent } else { c.muted },
                        c.well,
                    );
                }
                5 | 21 | 22 | 23 | 24 => {
                    draw_field_box(area([x - 11, y - 6, w + 22, 36]), px(9) as f32);
                }
                7 => {
                    draw_field_box(area([x - 10, y - 8, w + 20, height + 16]), px(10) as f32);
                }
                _ => {}
            }
        }

        // Auto-hiding ultra-thin 4px page overlay scrollbar (only visible while scrolling)
        let max_scroll = MAX_SCROLL.get();
        if max_scroll > 0
            && let Some(at) = PAGE_SB_AT.get()
            && at.elapsed().as_millis() < 1100
        {
            let total_h = r.bottom + max_scroll;
            let track_top = px(10);
            let track_h = (r.bottom - px(20)).max(px(40));
            let thumb_h = ((r.bottom * track_h) / total_h.max(1)).clamp(px(32), track_h);
            let thumb_top = track_top + (OFFSET.get() * (track_h - thumb_h)) / max_scroll;
            let bar_w = px(4).max(3);
            let bar_x = r.right - bar_w - px(4);
            let thumb_color = blend(c.muted, c.accent, 0.45);
            self.aa_rect_over(
                [bar_x, thumb_top, bar_w, thumb_h],
                thumb_color,
                thumb_color,
                bar_w as f32 * 0.5,
            );
        }
    }

    fn draw(&self, d: &DRAWITEMSTRUCT) {
        let c = colors();
        let h = d.hwndItem;
        let id = d.CtlID;
        let a = d.rcItem;
        let w = a.right - a.left;
        let height = a.bottom - a.top;
        let selected = d.itemState & ODS_SELECTED != 0;

        if d.CtlType == ODT_LISTBOX {
            if d.itemID == u32::MAX {
                return;
            }
            let i = d.itemID as usize;
            let n = unsafe { SendMessageW(h, LB_GETTEXTLEN, i, 0) };
            if n < 0 {
                return;
            }
            let mut buf = vec![0u16; n as usize + 1];
            unsafe {
                SendMessageW(h, LB_GETTEXT, i, buf.as_mut_ptr() as isize);
            }
            let s = String::from_utf16_lossy(&buf[..n as usize]);
            let mut parts = s.splitn(6, '\t');
            let icon = parts
                .next()
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0)
                .min(6);
            let rflags = parts
                .next()
                .and_then(|v| v.parse::<u8>().ok())
                .unwrap_or(0);
            let trig = parts.next().unwrap_or("");
            let key = parts.next().unwrap_or("");
            let group = parts.next().unwrap_or("");
            let name = parts.next().unwrap_or("");

            let disabled = rflags & 1 != 0;
            let pinned = rflags & 2 != 0;
            let dirty = rflags & 4 != 0;
            let is_send_file = icon == 6;
            let file = icon >= 4;
            let glyph_id = if is_send_file { 19 } else { icon };
            let y = a.top;
            let is_popup_list = id != 4;
            let bg = if is_popup_list { c.base } else { c.rail };
            let hovered = LIST_HOVER.get() == (h as usize, i as i32);
            self.solid([0, y, w, height], bg);

            let row_bg = if selected {
                let fill = blend(bg, c.accent, if c.light { 0.1 } else { 0.13 });
                let border = blend(bg, c.accent, if c.light { 0.34 } else { 0.4 });
                self.aa_rect([0, y + 2, w, height - 4], bg, fill, border, px(10) as f32);
                self.aa_rect(
                    [px(3), y + height / 2 - px(11), px(3), px(22)],
                    fill,
                    c.accent,
                    c.accent,
                    1.5,
                );
                fill
            } else if hovered {
                let fill = blend(bg, c.text, if c.light { 0.045 } else { 0.05 });
                self.aa_rect([0, y + 2, w, height - 4], bg, fill, fill, px(10) as f32);
                fill
            } else {
                bg
            };

            // Restrained harmonious icon tones (monochrome-first, gently illuminated when active)
            let raw_color = if selected {
                c.accent
            } else if file {
                blend(c.muted, c.accent, 0.35)
            } else {
                blend(c.muted, c.text, 0.2)
            };
            let icon_color = if disabled {
                blend(row_bg, c.muted, 0.55)
            } else {
                raw_color
            };
            let tile = if selected {
                blend(row_bg, c.accent, if c.light { 0.14 } else { 0.18 })
            } else {
                blend(row_bg, c.surface, if c.light { 0.72 } else { 0.85 })
            };
            let tile_s = px(32);
            let tile_x = px(12);
            let tile_y = y + (height - tile_s) / 2;
            self.aa_rect(
                [tile_x, tile_y, tile_s, tile_s],
                row_bg,
                tile,
                blend(tile, c.line, if selected { 0.0 } else { 0.55 }),
                px(9) as f32,
            );
            self.glyph(
                glyph_id,
                tile_x + (tile_s - 18) / 2,
                tile_y + (tile_s - 18) / 2,
                icon_color,
                tile,
            );
            if pinned {
                self.aa_rect(
                    [tile_x + tile_s - px(7), tile_y - px(1), px(8), px(8)],
                    row_bg,
                    0xffc857,
                    row_bg,
                    px(4) as f32,
                );
            }

            let total_rows = unsafe { SendMessageW(h, LB_GETCOUNT, 0, 0) } as i32;
            let mut list_rc = RECT::default();
            unsafe {
                GetClientRect(h, &mut list_rc);
            }
            let visible_rows = (list_rc.bottom / height.max(1)).max(1);
            let has_scroll = total_rows > visible_rows;
            // Auto-hiding 4px overlay scrollbar thumb (visible only while scrolling)
            let show_list_sb = has_scroll
                && LIST_SB_AT
                    .get()
                    .is_some_and(|(lh, at)| lh == h as usize && at.elapsed().as_millis() < 1100);
            let mut right_edge = w - px(10);
            if is_popup_list && selected {
                right_edge = self.draw_keycap("Enter ↵", right_edge, y + height / 2, row_bg, true);
            }
            if disabled {
                right_edge = self.draw_keycap(
                    crate::lang::tr("停用"),
                    right_edge,
                    y + height / 2,
                    row_bg,
                    false,
                );
            }
            if !key.is_empty() && right_edge > px(150) {
                right_edge = self.draw_keycap(key, right_edge, y + height / 2, row_bg, false);
            }
            if !trig.is_empty() && right_edge > px(130) {
                right_edge = self.draw_keycap(trig, right_edge, y + height / 2, row_bg, true);
            }

            let text_left = tile_x + tile_s + px(10);
            let title_w = (right_edge - text_left).max(px(40));
            let name_ink = if disabled { c.muted } else { c.text };
            if selected && !disabled {
                self.text_semi(name, [text_left, y + px(6), title_w, px(24)], name_ink, 14, false);
            } else {
                self.text(name, [text_left, y + px(6), title_w, px(24)], name_ink, 14, false);
            }
            if dirty {
                self.aa_rect(
                    [text_left - px(6), y + px(14), px(6), px(6)],
                    row_bg,
                    c.accent,
                    c.accent,
                    px(3) as f32,
                );
            }
            let sub = if !group.is_empty() {
                format!("#{group}")
            } else if is_send_file {
                crate::lang::tr("发送文件").to_owned()
            } else if file {
                crate::lang::tr("打开文件或网址").to_owned()
            } else {
                crate::lang::tr("快捷短语").to_owned()
            };
            self.text(
                &sub,
                [text_left, y + px(30), title_w, px(20)],
                if selected && !disabled {
                    c.accent
                } else {
                    c.muted
                },
                12,
                false,
            );

            // Sleek auto-hiding 4px overlay scrollbar thumb drawn on the right edge while scrolling
            if show_list_sb {
                let top_idx = unsafe { SendMessageW(h, LB_GETTOPINDEX, 0, 0) } as i32;
                let track_h = list_rc.bottom.max(1);
                let thumb_h = ((visible_rows * track_h) / total_rows).clamp(px(26), track_h);
                let max_top = (total_rows - visible_rows).max(1);
                let thumb_top = (top_idx * (track_h - thumb_h)) / max_top;
                let thumb_bot = thumb_top + thumb_h;
                let seg_top = thumb_top.max(y);
                let seg_bot = thumb_bot.min(y + height);
                if seg_bot > seg_top {
                    let bar_w = px(4).max(3);
                    let bar_x = w - bar_w - px(2);
                    let thumb_color = blend(c.muted, c.accent, 0.5);
                    self.aa_rect_over(
                        [bar_x, seg_top, bar_w, seg_bot - seg_top],
                        thumb_color,
                        thumb_color,
                        bar_w as f32 * 0.5,
                    );
                }
            }
            return;
        }

        let s = query(h);
        // 4 Theme preview cards: 80=Obsidian, 81=Midnight, 82=Velvet, 79=Porcelain
        if matches!(id, 79..=82) {
            let theme_idx = if id == 79 { 3 } else { (id - 80) as usize };
            let active = theme_idx == PALETTE.get();
            let edge = if active {
                c.accent
            } else if d.itemState & ODS_FOCUS != 0 {
                c.text
            } else {
                c.line
            };
            let card_fill = if active {
                blend(c.card, c.accent, if c.light { 0.08 } else { 0.12 })
            } else {
                c.card
            };
            self.solid([0, 0, w, height], c.base);
            self.aa_card(
                [0, 0, w, height - px(3)],
                c.base,
                card_fill,
                edge,
                if c.light { 0xffffff } else { blend(card_fill, c.glow, 0.45) },
                px(12) as f32,
            );
            self.draw_theme_preview(
                theme_idx,
                [px(7), px(7), w - px(14), height - px(42)],
                card_fill,
            );
            if active {
                self.text_semi(&s, [0, height - px(33), w, px(28)], c.accent, 13, true);
                let bx = w - px(25);
                let by = px(11);
                self.aa_rect(
                    [bx, by, px(18), px(18)],
                    THEMES[theme_idx].base,
                    c.accent,
                    c.accent,
                    px(9) as f32,
                );
                self.glyph(
                    12,
                    bx + (px(18) - 18) / 2,
                    by + (px(18) - 18) / 2,
                    0xffffff,
                    c.accent,
                );
            } else {
                self.text(&s, [0, height - px(33), w, px(28)], c.text, 13, true);
            }
            return;
        }

        let seg_bg = if c.light {
            blend(c.rail, c.line, 0.45)
        } else {
            blend(c.base, c.rail, 0.35)
        };
        let foot_bg = if c.light {
            blend(c.base, c.card, 0.55)
        } else {
            blend(c.base, c.rail, 0.65)
        };
        let bg = if matches!(id, 70..=73) {
            seg_bg
        } else if matches!(id, 11 | 42 | 12) {
            foot_bg
        } else if matches!(
            id,
            6 | 8..=10
                | 20
                | 26
                | 27
                | 30..=39
                | 40
                | 41
                | 44..=49
                | 52..=58
                | 66..=69
                | 74
                | 78
                | 84..=87
                | 119
                | 120
                | 128
        ) || (id == 15 && VIEW.get().settings)
        {
            c.card
        } else if matches!(id, 1 | 2 | 13 | 14 | 50 | 51 | 129)
            && (!narrow(unsafe { GetParent(h) }) || VIEW.get().library)
        {
            c.rail
        } else {
            c.base
        };
        self.solid([0, 0, w, height], bg);
        let focus = d.itemState & ODS_FOCUS != 0;

        // Anti-aliased toggle switches
        if is_toggle_id(id as i32) {
            let on = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) != 0 };
            let t = progress(h, on);
            let off_track = if c.light { 0xcbd2e0 } else { 0x2c3242 };
            let on_track = c.primary;
            let fill = blend(off_track, on_track, t);
            let track_w = px(34);
            let track_h = px(18);
            let y = (height - track_h) / 2;
            let right_side = id >= 52;
            let x = if right_side { w - track_w - px(8) } else { 0 };
            let track_border = if focus {
                blend(fill, c.accent, if c.light { 0.7 } else { 0.55 })
            } else {
                fill
            };
            self.aa_rect(
                [x, y, track_w, track_h],
                bg,
                fill,
                track_border,
                track_h as f32 * 0.5,
            );
            let dot_d = px(12);
            let dot_pad = (track_h - dot_d) / 2;
            let travel = (track_w - dot_d - dot_pad * 2) as f32;
            let dot_color = if c.light {
                0xffffff
            } else {
                blend(0xc3c6de, 0xffffff, t)
            };
            self.aa_rect(
                [
                    x + dot_pad + (travel * t).round() as i32,
                    y + dot_pad,
                    dot_d,
                    dot_d,
                ],
                fill,
                dot_color,
                dot_color,
                dot_d as f32 * 0.5,
            );
            self.text(
                &s,
                [
                    if right_side { px(6) } else { track_w + px(8) },
                    0,
                    w - track_w - px(16),
                    height,
                ],
                if on { c.text } else { c.muted },
                13,
                false,
            );
            return;
        }

        let tab = matches!(id, 70..=73);
        let active = (tab || id == 17) && unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) != 0 };
        let capturing = CAPTURE_ID.get() == id as usize && matches!(id, 6 | 15 | 69);

        let (fill, ink) = match id {
            1 | 12 | 83 | 90 | 74 => (c.primary, 0xffffff),
            49 if updater::cached_release().is_some() => (c.primary, 0xffffff),
            48 | 49 => (blend(c.card, c.accent, 0.12), c.accent),
            91..=93 if id as usize == 91 + crate::lang::index() => (c.primary, 0xffffff),
            57 => (blend(c.card, c.accent, 0.1), c.accent),
            16 if s.starts_with(crate::lang::tr("已启用")) => {
                if c.light {
                    (0xdcf7ec, 0x0b7d57)
                } else {
                    (0x102e2c, 0x67e4bd)
                }
            }
            16 => {
                if c.light {
                    (0xfde9df, 0xb8521c)
                } else {
                    (0x442f28, 0xffbf81)
                }
            }
            17 if active => (
                blend(c.base, 0xffc857, 0.18),
                if c.light { 0xb57600 } else { 0xffd166 },
            ),
            17 => (c.surface, blend(c.text, c.muted, 0.35)),
            129 => (
                blend(c.rail, c.accent, if c.light { 0.1 } else { 0.15 }),
                if c.light {
                    c.accent
                } else {
                    blend(c.accent, c.text, 0.25)
                },
            ),
            6 | 69 | 15 if capturing => (blend(bg, c.accent, 0.24), c.accent),
            6 | 27 | 69 => (
                blend(c.well, c.accent, 0.11),
                if c.light {
                    c.accent
                } else {
                    blend(c.accent, c.text, 0.35)
                },
            ),
            84 | 86 => (c.surface, c.text),
            85 => (blend(c.card, c.accent, 0.15), c.accent),
            11 => (foot_bg, if c.light { 0xd13654 } else { 0xff99ae }),
            42 => (blend(foot_bg, c.surface, 0.6), c.muted),
            70..=73 if active => (
                if c.light { c.card } else { c.surface },
                if c.light { c.accent } else { c.text },
            ),
            70..=73 => (seg_bg, c.muted),
            13 | 14 | 44 | 50 | 51 => (bg, c.muted),
            8 | 9 | 46 | 47 => (
                blend(c.card, c.surface, if c.light { 0.45 } else { 0.55 }),
                if c.light { c.accent } else { blend(c.accent, c.text, 0.35) },
            ),
            10 | 40 | 41 | 45 => (
                blend(c.card, c.surface, if c.light { 0.45 } else { 0.55 }),
                if c.light { c.text } else { blend(c.text, c.muted, 0.15) },
            ),
            _ => (c.surface, c.text),
        };
        let fill = if selected {
            blend(fill, c.accent, 0.32)
        } else {
            let hover_target = if c.light { 0x000000 } else { 0xffffff };
            blend(
                fill,
                hover_target,
                progress(h, HOVER.get() == h as usize) * if c.light { 0.06 } else { 0.1 },
            )
        };
        let ink = if d.itemState & ODS_DISABLED != 0 {
            blend(bg, c.muted, 0.55)
        } else if selected && !c.light {
            c.text
        } else {
            ink
        };

        let border = if capturing || focus {
            c.accent
        } else if (tab && active) || matches!(id, 6 | 15 | 27 | 69 | 2 | 17 | 42 | 129) {
            blend(fill, c.line, 0.72)
        } else if matches!(id, 8 | 9 | 46 | 47 | 10 | 40 | 41 | 45) {
            blend(fill, c.line, 0.35)
        } else {
            fill
        };

        let gradient = matches!(id, 1 | 12) && !selected;
        if gradient {
            // Refined vertical studio sheen on primary CTA buttons
            let stride = ((w * 3 + 3) & !3) as usize;
            let mut pixels = vec![0u8; stride * height as usize];
            let r = px(9) as f32;
            let half_w = w as f32 * 0.5;
            let half_h = height as f32 * 0.5;
            let bx = (half_w - r).max(0.0);
            let by = (half_h - r).max(0.0);
            let top_tint = blend(fill, c.accent, 0.22);
            let bot_tint = blend(fill, 0x000000, 0.1);
            for py in 0..height {
                let dy = (py as f32 + 0.5 - half_h).abs() - by;
                let dy_pos = dy.max(0.0);
                let ty = py as f32 / height.max(1) as f32;
                let row_off = py as usize * stride;
                let mut face = blend(top_tint, bot_tint, ty);
                if py == 1 {
                    face = blend(face, 0xffffff, 0.26);
                }
                for px_i in 0..w {
                    let dx = (px_i as f32 + 0.5 - half_w).abs() - bx;
                    let dx_pos = dx.max(0.0);
                    let dist = (dx_pos * dx_pos + dy_pos * dy_pos).sqrt() + dx.max(dy).min(0.0) - r;
                    let cov = (0.5 - dist).clamp(0.0, 1.0);
                    let val = blend(bg, face, cov);
                    let start = row_off + px_i as usize * 3;
                    pixels[start..start + 3].copy_from_slice(&val.to_le_bytes()[..3]);
                }
            }
            self.image(0, 0, w, height, &pixels);
        } else {
            let radius = if tab { px(7) as f32 } else { px(9) as f32 };
            self.aa_rect([0, 0, w, height], bg, fill, border, radius);
            if tab && active && w > px(16) {
                let sheen = if c.light { 0xffffff } else { blend(fill, c.glow, 0.55) };
                self.solid([px(6), 1, w - px(12), 1], sheen);
            }
        }

        // Crisp high-DPI vector icons for compact fused '+' and folder action buttons
        if id == 1 && w < px(60) {
            self.vector_plus(w / 2, height / 2, px(14), 0xffffff, fill);
            return;
        }
        if id == 129 && w < px(60) {
            self.glyph(19, (w - 18) / 2, (height - 18) / 2, ink, fill);
            return;
        }
        if id == 2 && w < px(60) {
            self.vector_folder(w / 2, height / 2, px(15), ink, fill);
            return;
        }

        let icon = match id {
            1 => 9,
            90 | 47 => 21,
            2 | 10 => 10,
            88 => 15,
            89 | 46 => 1,
            6 | 69 => 8,
            8 => 2,
            9 => 3,
            11 => 13,
            12 | 74 => 12,
            13 => 17,
            14 => 16,
            15 => 7,
            40 => 11,
            41 => 20,
            45 | 129 => 19,
            50 => 14,
            51 => 15,
            _ => 99,
        };
        let size = if matches!(id, 13 | 14 | 50 | 51 | 70..=73 | 46 | 47 | 8 | 9) {
            12
        } else {
            14
        };
        let len = s
            .chars()
            .map(|ch| if ch.is_ascii() { px(8) } else { px(size) })
            .sum::<i32>();
        if id == 16 {
            self.aa_rect(
                [px(12), height / 2 - px(4), px(8), px(8)],
                fill,
                ink,
                ink,
                px(4) as f32,
            );
            self.text_semi(&s, [px(22), 0, w - px(28), height], ink, 13, true);
        } else if icon < 99 && len + 24 < w {
            let left = ((w - len - 22) / 2).max(4);
            self.glyph(icon, left, (height - 18) / 2, ink, fill);
            if matches!(id, 1 | 12 | 74 | 83 | 90) || (tab && active) {
                self.text_semi(&s, [left + 22, 0, w - left - 24, height], ink, size, false);
            } else {
                self.text(&s, [left + 22, 0, w - left - 24, height], ink, size, false);
            }
        } else if matches!(id, 1 | 12 | 74 | 83 | 90) || (tab && active) {
            self.text_semi(&s, [4, 0, w - 8, height], ink, size, true);
        } else {
            self.text(&s, [4, 0, w - 8, height], ink, size, true);
        }
    }
}

pub fn paint(h: HWND, m: u32, w: usize, l: isize, popup: bool) -> Option<isize> {
    let c = colors();
    unsafe {
        match m {
            WM_TIMER if w == 83 && !popup => {
                let empty = ANIM.with(|a| {
                    let mut a = a.borrow_mut();
                    a.retain(|(ctrl, start, _)| {
                        InvalidateRect(*ctrl as HWND, null(), 0);
                        start.elapsed().as_millis() < 180
                    });
                    a.is_empty()
                });
                if empty {
                    KillTimer(h, 83);
                }
                Some(0)
            }
            WM_TIMER if w == 86 && !popup => {
                KillTimer(h, 86);
                PAGE_SB_AT.set(None);
                let mut r = RECT::default();
                GetClientRect(h, &mut r);
                let strip = RECT {
                    left: (r.right - px(14)).max(0),
                    top: 0,
                    right: r.right,
                    bottom: r.bottom,
                };
                InvalidateRect(h, &strip, 0);
                Some(0)
            }
            WM_TIMER if w == 87 && !popup => {
                KillTimer(h, 87);
                if let Some((lh, _)) = LIST_SB_AT.take() {
                    let list = lh as HWND;
                    if !list.is_null() && IsWindow(list) != 0 {
                        let mut r = RECT::default();
                        GetClientRect(list, &mut r);
                        let strip = RECT {
                            left: (r.right - px(12)).max(0),
                            top: 0,
                            right: r.right,
                            bottom: r.bottom,
                        };
                        InvalidateRect(list, &strip, 0);
                    }
                }
                Some(0)
            }
            WM_TIMER if w == 88 && !popup => {
                KillTimer(h, 88);
                show_active_tip(h);
                Some(0)
            }
            WM_TIMER if w == 89 && !popup => {
                let target = TIP_TARGET.get() as HWND;
                let mut pt = POINT::default();
                GetCursorPos(&mut pt);
                if target.is_null()
                    || IsWindowVisible(h) == 0
                    || WindowFromPoint(pt) != target
                {
                    hide_tip(h);
                }
                Some(0)
            }
            WM_COMMAND if !popup && matches!(w >> 16, 0x100 | 0x200) => {
                InvalidateRect(h, null(), 0);
                None
            }
            WM_ERASEBKGND => Some(1),
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if !dc.is_null() {
                    let mut r = RECT::default();
                    GetClientRect(h, &mut r);
                    if let Some(buf) = BackBuffer::new(dc, 0, 0, r.right, r.bottom) {
                        Canvas(buf.dc()).back(popup, h);
                    } else {
                        Canvas(dc).back(popup, h);
                    }
                }
                EndPaint(h, &ps);
                Some(0)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let dc = w as HDC;
                let id = GetDlgCtrlID(l as HWND);
                let foot_bg = if c.light {
                    blend(c.base, c.card, 0.55)
                } else {
                    blend(c.base, c.rail, 0.65)
                };
                let bg = match m {
                    WM_CTLCOLOREDIT => c.well,
                    WM_CTLCOLORSTATIC if matches!(id, 25 | 95) => c.card,
                    WM_CTLCOLORSTATIC if matches!(id, 97 | 98) => foot_bg,
                    WM_CTLCOLORLISTBOX if !popup => c.rail,
                    WM_CTLCOLORSTATIC if id == 96 => c.rail,
                    _ => c.base,
                };
                SetBkColor(dc, rgb(bg));
                SetTextColor(
                    dc,
                    rgb(if m == WM_CTLCOLORSTATIC && !matches!(id, 25 | 99 | 95) {
                        c.muted
                    } else {
                        c.text
                    }),
                );
                Some(brush(bg) as isize)
            }
            WM_DRAWITEM => {
                let d = &*(l as *const DRAWITEMSTRUCT);
                let a = d.rcItem;
                let w = a.right - a.left;
                let h_item = a.bottom - a.top;
                if let Some(buf) = BackBuffer::new(d.hDC, a.left, a.top, w, h_item) {
                    Canvas(buf.dc()).draw(d);
                } else {
                    Canvas(d.hDC).draw(d);
                }
                Some(1)
            }
            WM_MEASUREITEM => {
                let d = &mut *(l as *mut MEASUREITEMSTRUCT);
                d.itemHeight = px(58) as u32;
                Some(1)
            }
            WM_COMMAND if matches!(w, 20 | 26 | 30..=39) => {
                let b = GetDlgItem(h, w as i32);
                let on = GetWindowLongPtrW(b, GWLP_USERDATA) == 0;
                toggle(b, on);
                if MOTION.get() {
                    animate(h, b, on);
                }
                None
            }
            _ => None,
        }
    }
}

fn is_toggle_id(id: i32) -> bool {
    matches!(
        id,
        20 | 26 | 30..=39 | 52..=56 | 58 | 66..=68 | 78 | 119 | 120 | 128
    )
}

pub fn toggle(b: HWND, on: bool) {
    unsafe {
        ANIM.with(|a| a.borrow_mut().retain(|x| x.0 != b as usize));
        SetWindowLongPtrW(b, GWLP_USERDATA, on as isize);
        InvalidateRect(b, null(), 1);
    }
}

pub fn toggle_anim(win: HWND, b: HWND, on: bool) {
    unsafe {
        SetWindowLongPtrW(b, GWLP_USERDATA, on as isize);
        if MOTION.get() {
            animate(win, b, on);
        } else {
            ANIM.with(|a| a.borrow_mut().retain(|x| x.0 != b as usize));
        }
        InvalidateRect(b, null(), 0);
    }
}

pub unsafe extern "system" fn popup(h: HWND, m: u32, w: usize, l: isize) -> isize {
    paint(h, m, w, l, true).unwrap_or_else(|| unsafe { DefWindowProcW(h, m, w, l) })
}

pub fn scroll(h: HWND) {
    unsafe {
        if GetDlgCtrlID(h) == 7 {
            let mut area = RECT::default();
            GetClientRect(h, &mut area);
            let lines = SendMessageW(h, 0xba, 0, 0);
            let dc = GetDC(h);
            let prev = SelectObject(dc, SendMessageW(h, WM_GETFONT, 0, 0) as _);
            let mut metrics = TEXTMETRICW::default();
            GetTextMetricsW(dc, &mut metrics);
            SelectObject(dc, prev);
            ReleaseDC(h, dc);
            ShowScrollBar(
                h,
                SB_VERT,
                (lines as i32 * metrics.tmHeight > area.bottom) as i32,
            );
        }
        let theme_name = if colors().light {
            w!("Explorer")
        } else {
            w!("DarkMode_Explorer")
        };
        if GetDlgCtrlID(h) == 7
            || GetDlgCtrlID(h) == 95
            || GetWindowLongW(h, GWL_STYLE) as u32 & WS_VSCROLL != 0
        {
            SetWindowTheme(h, theme_name, null());
        }
    }
}

pub fn icon() -> HICON {
    unsafe {
        LoadIconW(
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
            1usize as _,
        )
    }
}

pub fn settings() -> bool {
    VIEW.get().settings || VIEW.get().preview
}

pub fn update(win: HWND, f: impl FnOnce(&mut layout::View), reset: bool) {
    hide_tip(win);
    let mut v = VIEW.get();
    f(&mut v);
    VIEW.set(v);
    if reset {
        OFFSET.set(0)
    }
    reflow(win);
}

fn get_scene(w: i32, h: i32) -> layout::Scene {
    let denom = DPI.get() * zoom();
    let lw = (w * 9600 / denom.max(1)).max(280);
    let lh = h * 9600 / denom.max(1);
    layout::scene(lw, lh, VIEW.get())
}

pub fn narrow(win: HWND) -> bool {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(win, &mut r);
        r.right < px(900)
    }
}

pub fn page_scroll(win: HWND, command: usize) {
    hide_tip(win);
    unsafe {
        let max_pos = MAX_SCROLL.get();
        if max_pos == 0 && OFFSET.get() == 0 {
            return;
        }
        let mut r = RECT::default();
        GetClientRect(win, &mut r);
        let step = px(56);
        let page = (r.bottom - step).max(step);
        let cur = OFFSET.get();
        let next = match command {
            0 => cur - step,
            1 => cur + step,
            2 => cur - page,
            3 => cur + page,
            6 => 0,
            7 => max_pos,
            _ => return,
        }
        .clamp(0, max_pos);
        if next == cur {
            return;
        }
        OFFSET.set(next);
        PAGE_SB_AT.set(Some(std::time::Instant::now()));
        SetTimer(win, 86, 1100, None);
        reflow(win);
    }
}

pub fn scale(win: HWND, amount: i32, large: bool) {
    SCALE.set(amount.clamp(80, 140));
    sync_dpi(win);
    unsafe {
        let mut child = GetWindow(win, GW_CHILD);
        while !child.is_null() {
            let id = GetDlgCtrlID(child);
            let n = match id {
                99 => 22,
                97 | 98 => 13,
                7 | 95 if large => 18,
                _ => 15,
            };
            SendMessageW(child, WM_SETFONT, font(n) as usize, 0);
            if id == 4 {
                SendMessageW(child, LB_SETITEMHEIGHT, 0, px(58) as isize);
            }
            child = GetWindow(child, GW_HWNDNEXT);
        }
    }
    reflow(win);
}

pub fn reflow(win: HWND) {
    unsafe {
        if GetDlgItem(win, 98).is_null() || IsIconic(win) != 0 || BUSY.replace(true) {
            return;
        }
        sync_dpi(win);
        let mut r = RECT::default();
        GetClientRect(win, &mut r);
        let s = get_scene(r.right, r.bottom);
        let max_scroll = (px(s.height) - r.bottom).max(0);
        MAX_SCROLL.set(max_scroll);
        let off = OFFSET.get().clamp(0, max_scroll);
        OFFSET.set(off);
        // Never send WM_SETREDRAW(FALSE) to a top-level HWND: DefWindowProc clears
        // WS_VISIBLE while redraw is disabled, causing Windows 10/11 wheel hit-testing
        // to pass rapid scroll ticks straight through to the app behind QuickKeys.
        // BeginDeferWindowPos + SWP_NOREDRAW + double-buffered RedrawWindow is already flicker-free.
        let mut batch = BeginDeferWindowPos(104);
        let mut child = GetWindow(win, GW_CHILD);
        while !child.is_null() {
            let id = GetDlgCtrlID(child);
            let mut flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW;
            let [x, y, w, h] =
                if let Some((_, [x, y, w, h])) = s.nodes.iter().find(|item| item.0 == id) {
                    flags |= SWP_SHOWWINDOW;
                    [px(*x), px(*y) - off, px(*w), px(*h)]
                } else {
                    flags |= SWP_HIDEWINDOW | SWP_NOMOVE | SWP_NOSIZE;
                    [0; 4]
                };
            batch = DeferWindowPos(batch, child, null_mut(), x, y, w, h, flags);
            child = GetWindow(child, GW_HWNDNEXT);
        }
        EndDeferWindowPos(batch);
        if !VIEW.get().settings {
            scroll(GetDlgItem(win, 7));
        }
        RedrawWindow(
            win,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ALLCHILDREN | RDW_UPDATENOW,
        );
        BUSY.set(false);
    }
}

pub fn reveal(win: HWND, child: HWND) {
    unsafe {
        if GetParent(child) != win || IsWindowVisible(child) == 0 {
            return;
        }
        let mut r = RECT::default();
        let mut bounds = RECT::default();
        GetWindowRect(child, &mut r);
        GetClientRect(win, &mut bounds);
        let mut origin = POINT::default();
        ClientToScreen(win, &mut origin);
        let top = r.top - origin.y;
        let bottom = r.bottom - origin.y;
        let delta = if top < 0 {
            top - 12
        } else if bottom > bounds.bottom {
            bottom - bounds.bottom + 12
        } else {
            return;
        };
        OFFSET.set(OFFSET.get() + delta);
        reflow(win);
    }
}

pub fn motion(on: bool) {
    MOTION.set(on);
}

fn progress(h: HWND, on: bool) -> f32 {
    ANIM.with(|a| {
        a.borrow()
            .iter()
            .find(|t| t.0 == h as usize)
            .map(|(_, start, to)| {
                let t = (start.elapsed().as_secs_f32() / 0.18).min(1.);
                let v = t * t * (3. - 2. * t);
                if *to { v } else { 1. - v }
            })
            .unwrap_or(if on { 1. } else { 0. })
    })
}

pub(crate) fn blend(a: u32, b: u32, t: f32) -> u32 {
    [0u32, 8, 16].into_iter().fold(0, |s, n| {
        s | (((((a >> n) & 255) as f32 * (1. - t) + ((b >> n) & 255) as f32 * t).round() as u32)
            << n)
    })
}

fn animate(win: HWND, h: HWND, to: bool) {
    ANIM.with(|a| {
        let mut v = a.borrow_mut();
        v.retain(|x| x.0 != h as usize);
        v.push((h as usize, std::time::Instant::now(), to));
    });
    unsafe {
        SetTimer(win, 83, 16, None);
    }
}

pub fn hover(win: HWND, h: HWND) {
    unsafe {
        let cid = GetDlgCtrlID(h);
        let next = if MOTION.get()
            && GetParent(h) == win
            && !is_toggle_id(cid)
            && matches!(
                cid,
                1 | 2
                    | 6
                    | 8..=17
                    | 27
                    | 40..=49
                    | 50
                    | 51
                    | 57
                    | 69..=74
                    | 79..=89
                    | 129
            ) {
            h as usize
        } else {
            0
        };
        let old = HOVER.replace(next);
        if old == next {
            return;
        }
        if old != 0 {
            animate(win, old as HWND, false)
        }
        if next != 0 {
            animate(win, h, true)
        }
    }
}

pub fn list_hover(list: HWND, target: HWND, mouse_y: i32) {
    unsafe {
        let next = if target == list && !list.is_null() {
            let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0) as i32;
            let ih = SendMessageW(list, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
            let count = SendMessageW(list, LB_GETCOUNT, 0, 0) as i32;
            let idx = top + mouse_y / ih;
            if idx >= 0 && idx < count {
                (list as usize, idx)
            } else {
                (0, -1)
            }
        } else {
            (0, -1)
        };
        let old = LIST_HOVER.replace(next);
        if old != next && !list.is_null() {
            for (h_ref, row) in [old, next] {
                if h_ref == list as usize && row >= 0 {
                    let mut rc = RECT::default();
                    if SendMessageW(
                        list,
                        LB_GETITEMRECT,
                        row as usize,
                        (&mut rc as *mut RECT) as isize,
                    ) != LB_ERR as isize
                    {
                        InvalidateRect(list, &rc, 0);
                    }
                }
            }
        }
    }
}

pub mod flyout;
