use super::*;
use std::{
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        System::SystemInformation::GetLocalTime,
        UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
    core::w,
};
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
mod night;
mod tray;
mod typing;
use windows_sys::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY};
fn render(text: &str, raw: bool) -> String {
    unsafe {
        let mut t = SYSTEMTIME::default();
        GetLocalTime(&mut t);
        if raw {
            text.to_owned()
        } else {
            expand(
                text,
                &format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay),
                &format!("{:02}:{:02}", t.wHour, t.wMinute),
            )
        }
    }
}
fn execute(rule: &Rule, target: HWND, owner: HWND, erase: usize, suffix: u8) {
    if !rule.enabled || !rule.opts.matches(&query(target)) {
        return;
    }
    if rule.opts.flags & 4 != 0 {
        unsafe {
            let answer = MessageBoxW(
                null_mut(),
                wide(&match crate::lang::index() {
                    1 => format!("執行「{}」？", rule.name),
                    2 => format!("Run “{}”?", rule.name),
                    _ => format!("执行「{}」？", rule.name),
                })
                .as_ptr(),
                w!("QuickKeys"),
                MB_YESNO | MB_SETFOREGROUND | MB_TOPMOST,
            );
            SetForegroundWindow(target);
            if answer != IDYES {
                return;
            }
        }
    }
    // All handles belong to the message loop or are checked against the foreground window.
    unsafe {
        match &rule.action {
            Action::Open(path) => {
                if ShellExecuteW(
                    null_mut(),
                    w!("open"),
                    wide(path).as_ptr(),
                    null(),
                    null(),
                    SW_SHOWNORMAL,
                ) as isize
                    <= 32
                {
                    ui::alert(
                        null_mut(),
                        &match crate::lang::index() {
                            1 => format!("打開失敗 {path}"),
                            2 => format!("Cannot open {path}"),
                            _ => format!("打开失败 {path}"),
                        },
                    )
                }
            }
            Action::Text(text) => {
                for _ in 0..150 {
                    if [
                        VK_CONTROL, VK_MENU, VK_SPACE, VK_RETURN, VK_LWIN, VK_RWIN, VK_SHIFT,
                    ]
                    .iter()
                    .all(|k| GetAsyncKeyState(*k as i32) >= 0)
                    {
                        break;
                    }
                    PeekMessageW(&mut MSG::default(), null_mut(), 0, 0, PM_NOREMOVE);
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                if target.is_null()
                    || GetForegroundWindow() != target
                    || [
                        VK_CONTROL, VK_MENU, VK_SHIFT, VK_RETURN, VK_LWIN, VK_RWIN, VK_SPACE,
                    ]
                    .iter()
                    .any(|k| GetAsyncKeyState(*k as i32) < 0)
                {
                    ui::alert(
                        null_mut(),
                        crate::lang::tr("焦点已改变或按键未松开，取消输入"),
                    );
                    return;
                }
                let mut value = render(text, rule.opts.flags & 128 != 0);
                let mut events = Vec::new();
                for _ in 0..erase {
                    typing::tap(&mut events, VK_BACK)
                }
                if suffix != 0 {
                    value.push(if suffix == 13 { '\n' } else { suffix as char })
                }
                if rule.opts.flags & 32 != 0 {
                    if !typing::clipboard(owner, &value) {
                        ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                        return;
                    }
                    typing::key(&mut events, VK_CONTROL, false);
                    typing::tap(&mut events, b'V' as u16);
                    typing::key(&mut events, VK_CONTROL, true);
                } else {
                    for unit in value.encode_utf16() {
                        let (vk, scan, flags) = if unit == 10 {
                            (VK_RETURN, 0, 0)
                        } else {
                            (0, unit, KEYEVENTF_UNICODE)
                        };
                        for up in [0, KEYEVENTF_KEYUP] {
                            events.push(INPUT {
                                r#type: INPUT_KEYBOARD,
                                Anonymous: INPUT_0 {
                                    ki: KEYBDINPUT {
                                        wVk: vk,
                                        wScan: scan,
                                        dwFlags: flags | up,
                                        ..Default::default()
                                    },
                                },
                            });
                        }
                    }
                }
                if GetForegroundWindow() != target {
                    return;
                }
                if SendInput(
                    events.len() as u32,
                    events.as_ptr(),
                    size_of::<INPUT>() as i32,
                ) != events.len() as u32
                {
                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"))
                }
            }
        }
    }
}
fn query(edit: HWND) -> String {
    unsafe {
        let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
        let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}
fn refresh(rules: &[Rule], text: &str, list: HWND, title: Option<&str>) -> Vec<usize> {
    unsafe {
        let mut result = search(rules, text);
        if let Some(t) = title {
            result.retain(|i| rules[*i].enabled && rules[*i].opts.matches(t));
        }
        if title.is_none() {
            match GetWindowLongPtrW(list, GWLP_USERDATA) {
                1 => result.retain(|i| matches!(rules[*i].action, Action::Text(_))),
                2 => result.retain(|i| matches!(rules[*i].action, Action::Open(_))),
                _ => {}
            }
        }
        SendMessageW(list, LB_RESETCONTENT, 0, 0);
        for &i in &result {
            let r = &rules[i];
            let key = r.key.map(keys::label).unwrap_or_default();
            let label = format!(
                "{}\t{}\t{}",
                match r.action {
                    Action::Text(ref t) if t.contains("{date}") => "2",
                    Action::Text(ref t) if t.contains("{time}") => "3",
                    Action::Text(_) if r.name.contains("签名") => "1",
                    Action::Text(_) => "0",
                    Action::Open(ref t) if t.starts_with("http") => "5",
                    Action::Open(_) => "4",
                },
                if r.opts.string.is_empty() {
                    key
                } else {
                    format!("{}   {}", r.opts.string, key)
                },
                if r.enabled {
                    r.name.clone()
                } else {
                    match crate::lang::index() {
                        1 => format!("[停用] {}", r.name),
                        2 => format!("[Off] {}", r.name),
                        _ => format!("[停用] {}", r.name),
                    }
                },
            );
            SendMessageW(list, LB_ADDSTRING, 0, wide(&label).as_ptr() as isize);
        }
        SendMessageW(list, LB_SETCURSEL, 0, 0);
        result
    }
}
pub(crate) mod ui;
pub fn run(mut rules: Vec<Rule>, data: String, path: std::path::PathBuf) {
    // Standard Win32 controls are created and used on this thread only.
    unsafe {
        let nil = null_mut();
        let existing = FindWindowW(w!("QuickKeysPanel"), null());
        let ui = std::fs::read_to_string(path.with_extension("ui")).unwrap_or_default();
        crate::lang::select(crate::lang::saved(&ui));
        if !existing.is_null() {
            tray::show(existing);
            return;
        }
        let class = w!("QuickKeysSearch");
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(night::popup),
            hInstance: instance,
            lpszClassName: class,
            hCursor: LoadCursorW(nil, IDC_ARROW),
            ..Default::default()
        });
        let win = CreateWindowExW(
            WS_EX_TOPMOST,
            class,
            w!("QuickKeys"),
            WS_POPUP | WS_CLIPCHILDREN,
            (GetSystemMetrics(SM_CXSCREEN) - 520) / 2,
            (GetSystemMetrics(SM_CYSCREEN) - 364) / 2,
            520,
            364,
            nil,
            nil,
            instance,
            null(),
        );
        let child = |class, title, style, x, y, width, height| {
            let h = CreateWindowExW(
                0,
                class,
                title,
                WS_CHILD | WS_VISIBLE | style,
                x,
                y,
                width,
                height,
                win,
                nil,
                instance,
                null(),
            );
            SendMessageW(h, WM_SETFONT, night::font(15) as usize, 1);
            h
        };
        let edit = child(w!("EDIT"), w!(""), ES_AUTOHSCROLL as u32, 30, 25, 458, 24);
        let list = child(
            w!("LISTBOX"),
            w!(""),
            (LBS_NOINTEGRALHEIGHT | LBS_HASSTRINGS | LBS_OWNERDRAWFIXED) as u32,
            16,
            68,
            488,
            224,
        );
        night::scroll(list);
        let hint = child(
            w!("STATIC"),
            wide(crate::lang::tr(
                "输入描述或正文      ↑ ↓ 选择      Enter 执行      Esc 取消",
            ))
            .as_ptr(),
            0,
            28,
            318,
            464,
            26,
        );
        assert!(
            !win.is_null() && !edit.is_null() && !list.is_null(),
            "窗口创建失败"
        );
        let mut panel = ui::Panel::new(data, path, &rules);
        let owner = panel.win;
        ui::RESTART.store(
            RegisterWindowMessageW(w!("TaskbarCreated")),
            std::sync::atomic::Ordering::Relaxed,
        );
        if !tray::icon(owner, panel.on, NIM_ADD) {
            ui::alert(owner, crate::lang::tr("托盘暂不可用，关闭时会最小化。"))
        }
        let mut bound = Vec::<u16>::new();
        let mut listener = None;
        let mut bind = |p: &ui::Panel, rules: &[Rule]| {
            for k in bound.drain(..) {
                UnregisterHotKey(nil, k as i32);
            }
            drop(listener.take());
            let on = p.on && p.capture == 0;
            if on {
                for k in std::iter::once(p.launcher)
                    .chain(rules.iter().filter(|r| r.enabled).filter_map(|r| r.key))
                {
                    if RegisterHotKey(
                        nil,
                        k as i32,
                        (k >> 8) as u32 | MOD_NOREPEAT,
                        (k & 255) as u32,
                    ) != 0
                    {
                        bound.push(k)
                    } else {
                        ui::alert(
                            owner,
                            &match crate::lang::index() {
                                1 => format!("{} 被佔用，請更換組合鍵。", keys::label(k)),
                                2 => format!(
                                    "{} is taken. Choose a different hotkey.",
                                    keys::label(k)
                                ),
                                _ => format!("{} 被占用，请更换组合键。", keys::label(k)),
                            },
                        )
                    }
                }
            }
            listener = Some(typing::listen(owner, rules, on));
            tray::icon(owner, p.on, NIM_MODIFY);
        };
        bind(&panel, &rules);
        let mut target = nil;
        let mut hits = Vec::new();
        let mut last = String::new();
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, nil, 0, 0) > 0 {
            let visible = IsWindowVisible(win) != 0;
            if !visible
                && panel.capture == 0
                && msg.message == WM_KEYDOWN
                && GetForegroundWindow() == owner
            {
                let v = msg.wParam as u16;
                if v == VK_ESCAPE && night::settings() {
                    PostMessageW(owner, ui::EVENT, 83, 0);
                    continue;
                }
                if matches!(v, VK_PRIOR | VK_NEXT) && !matches!(GetDlgCtrlID(msg.hwnd), 4 | 7 | 95)
                {
                    night::page_scroll(owner, if v == VK_PRIOR { 2 } else { 3 });
                    continue;
                }
                if v == VK_RETURN && GetDlgCtrlID(msg.hwnd) == 4 && night::narrow(owner) {
                    PostMessageW(owner, ui::EVENT, 89, 0);
                    continue;
                }
            }
            if !visible && msg.message == WM_MOUSEWHEEL && GetForegroundWindow() == owner {
                let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                let down = ((msg.wParam >> 16) as i16) < 0;
                if ctrl {
                    PostMessageW(owner, ui::EVENT, if down { 84 } else { 86 }, 0);
                    continue;
                }
                let over = WindowFromPoint(msg.pt);
                if !matches!(GetDlgCtrlID(over), 4 | 7 | 95)
                    || GetWindowLongW(over, GWL_STYLE) as u32 & WS_VSCROLL == 0
                {
                    night::page_scroll(owner, usize::from(down));
                    continue;
                }
                msg.hwnd = over;
            }
            if !visible
                && panel.capture == 0
                && msg.message == WM_KEYDOWN
                && GetForegroundWindow() == owner
                && GetKeyState(VK_CONTROL as i32) < 0
                && GetKeyState(VK_MENU as i32) >= 0
            {
                if msg.wParam == b'A' as usize
                    && matches!(GetDlgCtrlID(msg.hwnd), 3 | 5 | 7 | 21 | 22 | 95)
                {
                    SendMessageW(msg.hwnd, 0xb1, 0, -1);
                    continue;
                }
                let cmd = match msg.wParam as u8 {
                    0xbb | 0x6b => 86,
                    0xbd | 0x6d => 84,
                    0x30 | 0x60 => 87,
                    0xbc => 50,
                    _ if night::settings() => 0,
                    b'N' => 1,
                    b'S' => 12,
                    b'F' => 60,
                    b'D' => 61,
                    _ => 0,
                };
                if cmd != 0 {
                    if msg.lParam & (1 << 30) == 0 {
                        PostMessageW(owner, ui::EVENT, cmd, 0);
                    }
                    continue;
                }
            }
            if msg.message == WM_MOUSEMOVE {
                night::hover(owner, msg.hwnd);
            }
            if visible && msg.message == WM_MOUSEWHEEL {
                let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0);
                let end = (SendMessageW(list, LB_GETCOUNT, 0, 0) - 4).max(0);
                let delta = (msg.wParam >> 16) as i16;
                SendMessageW(
                    list,
                    LB_SETTOPINDEX,
                    (top - delta.signum() as isize).clamp(0, end) as usize,
                    0,
                );
                continue;
            }
            if msg.message == ui::RECREATE {
                tray::icon(owner, panel.on, NIM_ADD);
                continue;
            }
            if panel.capture != 0 {
                if matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
                    let v = msg.wParam as u16;
                    if matches!(v,16..=18|91|92|160..=165) {
                        continue;
                    }
                    let mut k = v;
                    for (vk, m) in [
                        (VK_CONTROL, 2),
                        (VK_MENU, 1),
                        (VK_SHIFT, 4),
                        (VK_LWIN, 8),
                        (VK_RWIN, 8),
                    ] {
                        if GetKeyState(vk as i32) < 0 {
                            k |= m << 8
                        }
                    }
                    if v == VK_ESCAPE {
                        panel.capture = 0;
                        panel.buttons();
                    } else if v == VK_BACK || keys::valid(k) {
                        if let Err(e) = panel.record((v != VK_BACK).then_some(k), &rules) {
                            ui::alert(owner, &e)
                        }
                    } else {
                        continue;
                    }
                    bind(&panel, &rules);
                    continue;
                }
                if msg.message == ui::EVENT
                    || msg.message == WM_ACTIVATEAPP
                    || GetForegroundWindow() != owner
                {
                    panel.capture = 0;
                    panel.buttons();
                    bind(&panel, &rules);
                }
            }
            if msg.message == typing::FIRE {
                let h = msg.lParam as HWND;
                if !visible
                    && panel.on
                    && panel.capture == 0
                    && h == GetForegroundWindow()
                    && let Some(r) = rules.get(msg.wParam >> 16)
                {
                    execute(r, h, owner, (msg.wParam >> 8) & 255, msg.wParam as u8)
                }
                continue;
            }
            if msg.message == ui::EVENT {
                let result = panel.event(msg.wParam, &mut rules);
                if (91..=93).contains(&(msg.wParam & 65535)) {
                    SetWindowTextW(
                        hint,
                        wide(crate::lang::tr(
                            "输入描述或正文      ↑ ↓ 选择      Enter 执行      Esc 取消",
                        ))
                        .as_ptr(),
                    );
                    tray::icon(owner, panel.on, NIM_MODIFY);
                }
                match result {
                    Ok(true) => {
                        bind(&panel, &rules);
                        if visible {
                            KillTimer(win, 1);
                            ShowWindow(win, SW_HIDE);
                        }
                    }
                    Err(e) => ui::alert(owner, &e),
                    _ => {}
                }
                continue;
            }
            if !visible
                && msg.message == WM_KEYDOWN
                && msg.wParam == VK_TAB as usize
                && IsDialogMessageW(panel.win, &msg) != 0
            {
                night::reveal(owner, GetFocus());
                continue;
            }

            if visible && msg.message == WM_SYSKEYDOWN && msg.wParam == VK_F4 as usize {
                msg.message = WM_KEYDOWN;
                msg.wParam = VK_ESCAPE as usize;
            }
            let mut chosen = None;
            if msg.message == WM_HOTKEY {
                if !panel.on || panel.capture != 0 {
                    continue;
                }
                if !visible {
                    target = GetForegroundWindow()
                }
                if msg.wParam == panel.launcher as usize {
                    let p = night::px;
                    SetWindowPos(
                        win,
                        HWND_TOPMOST,
                        (GetSystemMetrics(SM_CXSCREEN) - p(520)) / 2,
                        (GetSystemMetrics(SM_CYSCREEN) - p(364)) / 2,
                        p(520),
                        p(364),
                        SWP_NOACTIVATE,
                    );
                    for (h, x, y, w, height) in [
                        (edit, 30, 24, 458, 27),
                        (list, 16, 68, 488, 224),
                        (hint, 28, 318, 464, 28),
                    ] {
                        SendMessageW(h, WM_SETFONT, night::font(15) as usize, 1);
                        MoveWindow(h, p(x), p(y), p(w), p(height), 1);
                    }
                    SendMessageW(list, LB_SETITEMHEIGHT, 0, p(56) as isize);
                    SetWindowTextW(edit, w!(""));
                    last.clear();
                    hits = refresh(&rules, &last, list, Some(&query(target)));
                    ShowWindow(win, SW_SHOW);
                    SetForegroundWindow(win);
                    SetFocus(edit);
                    SetTimer(win, 1, 150, None);
                    continue;
                }
                chosen = rules.iter().position(|r| r.key == Some(msg.wParam as u16));
            } else if visible && msg.message == WM_TIMER && GetForegroundWindow() != win {
                KillTimer(win, 1);
                ShowWindow(win, SW_HIDE);
                continue;
            } else if visible
                && (msg.message == WM_KEYDOWN
                    || (msg.hwnd == list && msg.message == WM_LBUTTONDBLCLK))
            {
                let index = SendMessageW(list, LB_GETCURSEL, 0, 0);
                match if msg.message == WM_LBUTTONDBLCLK {
                    VK_RETURN
                } else {
                    msg.wParam as u16
                } {
                    VK_ESCAPE => {}
                    VK_RETURN => {
                        chosen = hits.get(index as usize).copied();
                        if chosen.is_none() {
                            continue;
                        }
                    }
                    VK_UP | VK_DOWN => {
                        let next = (index
                            + if msg.wParam == VK_DOWN as usize {
                                1
                            } else {
                                -1
                            })
                        .max(0)
                        .min(hits.len().saturating_sub(1) as isize);
                        SendMessageW(list, LB_SETCURSEL, next as usize, 0);
                        continue;
                    }
                    _ => {
                        SetFocus(edit);
                        msg.hwnd = edit;
                        TranslateMessage(&msg);
                        DispatchMessageW(&msg);
                        continue;
                    }
                }
            } else {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                if visible {
                    let current = query(edit);
                    if current != last {
                        hits = refresh(&rules, &current, list, Some(&query(target)));
                        last = current;
                    }
                }
                continue;
            }
            if visible {
                KillTimer(win, 1);
                ShowWindow(win, SW_HIDE);
                SetForegroundWindow(target);
            }
            if let Some(i) = chosen {
                if target != panel.win || matches!(rules[i].action, Action::Open(_)) {
                    execute(&rules[i], target, owner, 0, 0)
                } else {
                    ui::alert(
                        panel.win,
                        crate::lang::tr("请先切换到要输入文字的应用，例如记事本。"),
                    )
                }
            }
        }
        tray::icon(owner, panel.on, NIM_DELETE);
    }
}
