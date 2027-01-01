use super::*;
use std::{
    cell::RefCell,
    collections::HashMap,
    mem::size_of,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::{
            GetMonitorInfoW, InvalidateRect, MONITOR_DEFAULTTONEAREST, MONITORINFO,
            MonitorFromWindow,
        },
        System::{SystemInformation::GetLocalTime, Threading::CreateMutexW},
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
mod updater;
pub(crate) mod vault;

use windows_sys::Win32::UI::Shell::{NIM_ADD, NIM_DELETE, NIM_MODIFY};

thread_local! {
    // Stores (original_clipboard, expected_pasted_text) for safe delayed restoration.
    // When expected_pasted_text is None (e.g. CF_HDROP file send), restores unconditionally on timer.
    static PENDING_CLIP: RefCell<Option<(String, Option<String>)>> = const { RefCell::new(None) };
}

fn load_usage(path: &Path) -> HashMap<String, u32> {
    let mut map = HashMap::new();
    let usage_path = path.with_file_name("usage.dat");
    let Ok((raw, _)) = vault::read_text(&usage_path) else {
        return map;
    };
    for line in raw.lines() {
        if let Some((count, name)) = line.split_once('\t')
            && let Ok(n) = count.parse::<u32>()
        {
            map.insert(name.to_owned(), n);
        }
    }
    map
}

fn save_usage(path: &Path, usage: &HashMap<String, u32>, encrypted: bool) {
    let mut out = String::new();
    for (name, count) in usage {
        if *count > 0 {
            out.push_str(&format!("{count}\t{name}\r\n"));
        }
    }
    let _ = vault::write_atomic(&path.with_file_name("usage.dat"), &out, encrypted);
}

fn render_full(text: &str, raw: bool, owner: HWND) -> (String, Option<usize>) {
    if raw {
        return (text.to_owned(), None);
    }
    let clip = if text.contains("{clipboard}") {
        typing::read_clipboard(owner).unwrap_or_default()
    } else {
        String::new()
    };
    unsafe {
        let mut t = SYSTEMTIME::default();
        GetLocalTime(&mut t);
        let ctx = TemplateCtx {
            year: t.wYear,
            month: t.wMonth,
            day: t.wDay,
            hour: t.wHour,
            minute: t.wMinute,
            second: t.wSecond,
            weekday: t.wDayOfWeek,
            clipboard: &clip,
            lang_idx: crate::lang::index(),
        };
        expand_template(text, &ctx)
    }
}

fn render(text: &str, raw: bool) -> String {
    render_full(text, raw, null_mut()).0
}

fn send_cursor_back(back: usize) {
    if back == 0 {
        return;
    }
    let mut events = Vec::with_capacity(back * 2);
    for _ in 0..back {
        typing::tap(&mut events, VK_LEFT);
    }
    unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            size_of::<INPUT>() as i32,
        );
    }
}

fn pump_sleep(ms: u64) {
    let start = std::time::Instant::now();
    let total = std::time::Duration::from_millis(ms);
    while start.elapsed() < total {
        unsafe {
            PeekMessageW(&mut MSG::default(), null_mut(), 0, 0, PM_NOREMOVE);
        }
        let rem = total.saturating_sub(start.elapsed());
        std::thread::sleep(rem.min(std::time::Duration::from_millis(15)));
    }
}

fn same_target_app(target: HWND, target_proc: &str) -> bool {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.is_null() {
            return false;
        }
        if fg == target {
            return true;
        }
        let mut target_pid = 0u32;
        let mut fg_pid = 0u32;
        GetWindowThreadProcessId(target, &mut target_pid);
        GetWindowThreadProcessId(fg, &mut fg_pid);
        if target_pid != 0 && target_pid == fg_pid {
            return true;
        }
        !target_proc.is_empty() && typing::process_name(fg) == target_proc
    }
}

fn send_key_events(events: &[INPUT]) -> bool {
    if events.is_empty() {
        return true;
    }
    unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            size_of::<INPUT>() as i32,
        ) == events.len() as u32
    }
}

fn send_ctrl_v() -> bool {
    let mut events = Vec::with_capacity(4);
    typing::key(&mut events, VK_CONTROL, false);
    typing::tap(&mut events, b'V' as u16);
    typing::key(&mut events, VK_CONTROL, true);
    send_key_events(&events)
}

fn send_enter() -> bool {
    let mut events = Vec::with_capacity(2);
    typing::tap(&mut events, VK_RETURN);
    send_key_events(&events)
}

#[derive(Clone, Copy)]
struct ExecGuard<'a> {
    sensitive: bool,
    confirm_risky_open: bool,
    excludes: &'a [String],
}

fn execute(
    rule: &Rule,
    target: HWND,
    owner: HWND,
    erase: usize,
    suffix: u8,
    guard: ExecGuard<'_>,
) -> bool {
    let title = query(target);
    let proc_name = typing::process_name(target);
    if !rule.enabled || !rule.opts.matches_context(&title, &proc_name) {
        return false;
    }
    if matches!(rule.action, Action::Text(_) | Action::SendFile(_))
        && ((guard.sensitive && trigger::is_sensitive_app(&proc_name))
            || trigger::is_excluded(&proc_name, &title, guard.excludes))
    {
        return false;
    }
    if rule.opts.flags & trigger::FLAG_CONFIRM != 0 {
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
                return false;
            }
        }
    }
    unsafe {
        match &rule.action {
            Action::Open(path) => {
                if path.chars().any(char::is_control) {
                    ui::alert(
                        null_mut(),
                        crate::lang::tr("目标路径包含非法控制字符，已阻止打开。"),
                    );
                    return false;
                }
                if guard.confirm_risky_open
                    && rule.opts.flags & trigger::FLAG_CONFIRM == 0
                    && trigger::is_risky_open_target(path)
                {
                    let prompt = match crate::lang::index() {
                        1 => format!(
                            "安全提示：即將啟動可執行程式、腳本或外部協議：\r\n\r\n{path}\r\n\r\n確定繼續執行嗎？"
                        ),
                        2 => format!(
                            "Security check: this rule will launch an executable, script, or external target:\r\n\r\n{path}\r\n\r\nContinue?"
                        ),
                        _ => format!(
                            "安全提示：即将启动可执行程序、脚本或外部协议：\r\n\r\n{path}\r\n\r\n确定继续执行吗？"
                        ),
                    };
                    let answer = MessageBoxW(
                        null_mut(),
                        wide(&prompt).as_ptr(),
                        w!("QuickKeys"),
                        MB_YESNO | MB_DEFBUTTON2 | MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST,
                    );
                    SetForegroundWindow(target);
                    if answer != IDYES {
                        return false;
                    }
                }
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
                    );
                    false
                } else {
                    true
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
                    return false;
                }
                let raw = rule.opts.flags & trigger::FLAG_RAW != 0;
                let paste = rule.opts.flags & trigger::FLAG_PASTE != 0;
                let restore_clip = paste && rule.opts.flags & trigger::FLAG_RESTORE_CLIP != 0;
                let shift_enter = rule.opts.flags & trigger::FLAG_SHIFT_ENTER != 0;
                let prev_clip = if restore_clip {
                    typing::read_clipboard(owner)
                } else {
                    None
                };
                let (mut value, mut cursor_back) = render_full(text, raw, owner);
                let mut events = Vec::new();
                for _ in 0..erase {
                    typing::tap(&mut events, VK_BACK)
                }
                if suffix != 0 {
                    value.push(if suffix == 13 { '\n' } else { suffix as char });
                    if let Some(back) = &mut cursor_back {
                        *back += 1;
                    }
                }
                if paste {
                    if !typing::clipboard(owner, &value) {
                        ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                        return false;
                    }
                    if let Some(prev) = prev_clip {
                        PENDING_CLIP.set(Some((prev, Some(value.clone()))));
                        SetTimer(owner, 96, 380, None);
                    }
                    typing::key(&mut events, VK_CONTROL, false);
                    typing::tap(&mut events, b'V' as u16);
                    typing::key(&mut events, VK_CONTROL, true);
                } else {
                    for unit in value.encode_utf16() {
                        if unit == 10 {
                            if shift_enter {
                                typing::key(&mut events, VK_SHIFT, false);
                                typing::tap(&mut events, VK_RETURN);
                                typing::key(&mut events, VK_SHIFT, true);
                            } else {
                                typing::tap(&mut events, VK_RETURN);
                            }
                            continue;
                        }
                        for up in [0, KEYEVENTF_KEYUP] {
                            events.push(INPUT {
                                r#type: INPUT_KEYBOARD,
                                Anonymous: INPUT_0 {
                                    ki: KEYBDINPUT {
                                        wVk: 0,
                                        wScan: unit,
                                        dwFlags: KEYEVENTF_UNICODE | up,
                                        ..Default::default()
                                    },
                                },
                            });
                        }
                    }
                    if let Some(back) = cursor_back {
                        for _ in 0..back {
                            typing::tap(&mut events, VK_LEFT);
                        }
                    }
                }
                if GetForegroundWindow() != target {
                    return false;
                }
                if SendInput(
                    events.len() as u32,
                    events.as_ptr(),
                    size_of::<INPUT>() as i32,
                ) != events.len() as u32
                {
                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                    return false;
                }
                if paste && let Some(back) = cursor_back {
                    std::thread::sleep(std::time::Duration::from_millis(45));
                    if GetForegroundWindow() == target {
                        send_cursor_back(back);
                    }
                }
                true
            }
            Action::SendFile(body) => {
                let steps = trigger::parse_sendfile_steps(body);
                if steps.is_empty() {
                    return false;
                }
                for step in &steps {
                    if let trigger::SendStep::File(p) = step
                        && !Path::new(p).exists()
                    {
                        ui::alert(
                            null_mut(),
                            &match crate::lang::index() {
                                1 => format!("找不到要傳送的檔案：\r\n{p}"),
                                2 => format!("File not found:\r\n{p}"),
                                _ => format!("找不到要发送的文件：\r\n{p}"),
                            },
                        );
                        return false;
                    }
                }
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
                    return false;
                }
                let raw = rule.opts.flags & trigger::FLAG_RAW != 0;
                let auto_enter = rule.opts.flags & trigger::FLAG_AUTO_ENTER != 0;
                let restore_clip = rule.opts.flags & trigger::FLAG_RESTORE_CLIP != 0;
                let prev_clip = if restore_clip {
                    typing::read_clipboard(owner)
                } else {
                    None
                };
                if erase > 0 {
                    let mut back = Vec::with_capacity(erase * 2);
                    for _ in 0..erase {
                        typing::tap(&mut back, VK_BACK);
                    }
                    if !send_key_events(&back) {
                        ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                        return false;
                    }
                    pump_sleep(30);
                }
                let mut last_pasted_text: Option<String> = None;
                if auto_enter {
                    for (idx, step) in steps.iter().enumerate() {
                        if !same_target_app(target, &proc_name) {
                            break;
                        }
                        let has_more = idx + 1 < steps.len();
                        match step {
                            trigger::SendStep::File(p) => {
                                if !typing::clipboard_files(owner, &[p.as_str()]) {
                                    ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                                    return false;
                                }
                                last_pasted_text = None;
                                if !send_ctrl_v() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                pump_sleep(320);
                                if !same_target_app(target, &proc_name) {
                                    break;
                                }
                                if !send_enter() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                if has_more {
                                    pump_sleep(350);
                                }
                            }
                            trigger::SendStep::Text(t) => {
                                let (value, _) = render_full(t, raw, owner);
                                if !typing::clipboard(owner, &value) {
                                    ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                                    return false;
                                }
                                last_pasted_text = Some(value);
                                if !send_ctrl_v() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                pump_sleep(120);
                                if !same_target_app(target, &proc_name) {
                                    break;
                                }
                                if !send_enter() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                if has_more {
                                    pump_sleep(200);
                                }
                            }
                        }
                    }
                } else {
                    let mut i = 0;
                    while i < steps.len() {
                        if !same_target_app(target, &proc_name) {
                            break;
                        }
                        match &steps[i] {
                            trigger::SendStep::File(_) => {
                                let mut batch: Vec<&str> = Vec::new();
                                while i < steps.len() {
                                    if let trigger::SendStep::File(p) = &steps[i] {
                                        batch.push(p.as_str());
                                        i += 1;
                                    } else {
                                        break;
                                    }
                                }
                                if !typing::clipboard_files(owner, &batch) {
                                    ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                                    return false;
                                }
                                last_pasted_text = None;
                                if !send_ctrl_v() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                if i < steps.len() {
                                    pump_sleep(220);
                                }
                            }
                            trigger::SendStep::Text(t) => {
                                let (value, _) = render_full(t, raw, owner);
                                if !typing::clipboard(owner, &value) {
                                    ui::alert(owner, crate::lang::tr("剪贴板忙，请重试。"));
                                    return false;
                                }
                                last_pasted_text = Some(value);
                                if !send_ctrl_v() {
                                    ui::alert(null_mut(), crate::lang::tr("输入失败或不完整"));
                                    return false;
                                }
                                i += 1;
                                if i < steps.len() {
                                    pump_sleep(140);
                                }
                            }
                        }
                    }
                }
                if let Some(prev) = prev_clip {
                    PENDING_CLIP.set(Some((prev, last_pasted_text)));
                    SetTimer(owner, 96, 450, None);
                }
                true
            }
        }
    }
}

fn is_window_in_root(hwnd: HWND, root: HWND) -> bool {
    if hwnd.is_null() || root.is_null() {
        return false;
    }
    unsafe { hwnd == root || GetAncestor(hwnd, GA_ROOT) == root }
}

fn query(edit: HWND) -> String {
    unsafe {
        let mut buf = vec![0; GetWindowTextLengthW(edit) as usize + 1];
        let n = GetWindowTextW(edit, buf.as_mut_ptr(), buf.len() as i32);
        String::from_utf16_lossy(&buf[..n as usize])
    }
}

fn format_list_row(r: &Rule, dirty: bool) -> String {
    let key = r.key.map(keys::label).unwrap_or_default();
    let icon = match r.action {
        Action::Text(ref t) if t.contains("{date") => "2",
        Action::Text(ref t) if t.contains("{time") => "3",
        Action::Text(_) if r.name.contains("签名") || r.name.to_lowercase().contains("sign") => {
            "1"
        }
        Action::Text(_) => "0",
        Action::Open(ref t) if t.starts_with("http") => "5",
        Action::Open(_) => "4",
        Action::SendFile(_) => "6",
    };
    let mut flags: u8 = 0;
    if !r.enabled {
        flags |= 1;
    }
    if r.opts.flags & trigger::FLAG_PINNED != 0 {
        flags |= 2;
    }
    if dirty {
        flags |= 4;
    }
    // Format: icon\tflags\ttrigger\tkey\tgroup\tname
    format!(
        "{icon}\t{flags}\t{}\t{key}\t{}\t{}",
        r.opts.string.replace('\t', " "),
        r.opts.group.replace('\t', " "),
        r.name.replace('\t', " "),
    )
}

fn rule_preview(r: &Rule) -> String {
    let raw = match &r.action {
        Action::Text(t) | Action::Open(t) | Action::SendFile(t) => t,
    };
    let one_line: String = raw
        .replace("\r\n", " ")
        .replace('\n', " ↵ ")
        .chars()
        .take(96)
        .collect();
    if r.opts.group.is_empty() {
        one_line
    } else {
        format!("[{}]  {one_line}", r.opts.group)
    }
}

fn refresh(
    rules: &[Rule],
    text: &str,
    list: HWND,
    ctx: Option<(&str, &str, &HashMap<String, u32>)>,
    group_filter: Option<&str>,
    dirty_index: Option<usize>,
) -> Vec<usize> {
    unsafe {
        let mut result = if let Some((_, _, usage)) = ctx {
            rank_search(rules, text, usage)
        } else {
            search(rules, text)
        };
        if let Some((title, proc_name, _)) = ctx {
            result.retain(|i| {
                rules[*i].enabled && rules[*i].opts.matches_context(title, proc_name)
            });
        } else {
            match GetWindowLongPtrW(list, GWLP_USERDATA) {
                1 => result.retain(|i| matches!(rules[*i].action, Action::Text(_))),
                2 => result.retain(|i| matches!(rules[*i].action, Action::Open(_) | Action::SendFile(_))),
                3 => result.retain(|i| rules[*i].opts.flags & trigger::FLAG_PINNED != 0),
                _ => {}
            }
            if let Some(g) = group_filter
                && !g.is_empty()
            {
                result.retain(|i| rules[*i].opts.group.eq_ignore_ascii_case(g));
            }
        }
        SendMessageW(list, LB_RESETCONTENT, 0, 0);
        for &i in &result {
            let label = format_list_row(&rules[i], dirty_index == Some(i));
            SendMessageW(list, LB_ADDSTRING, 0, wide(&label).as_ptr() as isize);
        }
        SendMessageW(list, LB_SETCURSEL, 0, 0);
        result
    }
}

fn update_popup_preview(win: HWND, list: HWND, hits: &[usize], rules: &[Rule], proc_name: &str) {
    let idx = unsafe { SendMessageW(list, LB_GETCURSEL, 0, 0) } as usize;
    let preview = hits
        .get(idx)
        .and_then(|&i| rules.get(i))
        .map(rule_preview)
        .unwrap_or_else(|| crate::lang::tr("没有匹配的条目").into());
    night::set_popup_meta(hits.len(), proc_name, &preview);
    unsafe {
        InvalidateRect(win, null(), 0);
    }
}

pub(crate) mod ui;

pub fn run(
    mut rules: Vec<Rule>,
    data: String,
    path: std::path::PathBuf,
    minimized: bool,
    encrypted: bool,
) {
    unsafe {
        let nil = null_mut();
        let mutex = CreateMutexW(null(), 0, w!("Local\\QuickKeys_SingleInstance_v1"));
        let already_running = !mutex.is_null() && GetLastError() == ERROR_ALREADY_EXISTS;
        let existing = FindWindowW(w!("QuickKeysPanel"), null());
        let ui_saved = std::fs::read_to_string(path.with_extension("ui")).unwrap_or_default();
        crate::lang::select(crate::lang::saved(&ui_saved));
        if already_running || !existing.is_null() {
            if !existing.is_null() {
                tray::show(existing);
            }
            if !mutex.is_null() {
                CloseHandle(mutex);
            }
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
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            class,
            w!("QuickKeys"),
            WS_POPUP | WS_CLIPCHILDREN,
            (GetSystemMetrics(SM_CXSCREEN) - 580) / 2,
            (GetSystemMetrics(SM_CYSCREEN) - 428) / 2,
            580,
            428,
            nil,
            nil,
            instance,
            null(),
        );
        night::style_popup(win);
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
        let edit = child(w!("EDIT"), w!(""), ES_AUTOHSCROLL as u32, 46, 25, 340, 26);
        let list = child(
            w!("LISTBOX"),
            w!(""),
            (LBS_NOINTEGRALHEIGHT | LBS_HASSTRINGS | LBS_OWNERDRAWFIXED) as u32,
            16,
            72,
            548,
            264,
        );
        night::scroll(list);
        assert!(
            !win.is_null() && !edit.is_null() && !list.is_null(),
            "窗口创建失败"
        );

        let mut usage = load_usage(&path);
        let mut panel = ui::Panel::new(data, path.clone(), &rules, minimized, encrypted);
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
            let active = p.capture == 0;
            if active
                && let Some(pk) = p.pause_key
                && RegisterHotKey(
                    nil,
                    pk as i32,
                    (pk >> 8) as u32 | MOD_NOREPEAT,
                    (pk & 255) as u32,
                ) != 0
            {
                bound.push(pk);
            }
            let on = p.on && active;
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
            listener = Some(typing::listen(
                owner,
                rules,
                &p.excludes,
                p.sensitive_guard(),
                on,
            ));
            night::set_running(p.on);
            tray::icon(owner, p.on, NIM_MODIFY);
        };
        bind(&panel, &rules);
        if panel.auto_update_check() {
            SetTimer(owner, 97, 5000, None);
        }
        let mut target = nil;
        let mut target_title = String::new();
        let mut target_proc = String::new();
        let mut hits = Vec::new();
        let mut last = String::new();
        let mut msg = MSG::default();

        while GetMessageW(&mut msg, nil, 0, 0) > 0 {
            let visible = IsWindowVisible(win) != 0;
            if msg.message == WM_TIMER && msg.hwnd == owner && msg.wParam == 96 {
                KillTimer(owner, 96);
                if let Some((prev, expected)) = PENDING_CLIP.take()
                    && expected.as_deref().is_none_or(|pasted| {
                        typing::read_clipboard(owner).as_deref() == Some(pasted)
                    })
                {
                    typing::clipboard(owner, &prev);
                }
                continue;
            }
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
            if !visible && matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
                let pt = POINT {
                    x: (msg.lParam & 0xffff) as i16 as i32,
                    y: ((msg.lParam >> 16) & 0xffff) as i16 as i32,
                };
                let over = WindowFromPoint(pt);
                let over_own = is_window_in_root(over, owner);
                let msg_own = is_window_in_root(msg.hwnd, owner);
                if over_own || msg_own {
                    if msg.message == WM_MOUSEHWHEEL || !over_own {
                        // Consume horizontal wheel over QuickKeys, and never hijack
                        // or retarget wheel events when cursor is outside our window.
                        continue;
                    }
                    let delta = (msg.wParam >> 16) as i16;
                    if delta == 0 {
                        continue;
                    }
                    let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
                    let down = delta < 0;
                    if ctrl {
                        PostMessageW(owner, ui::EVENT, if down { 84 } else { 86 }, 0);
                        continue;
                    }
                    if GetDlgCtrlID(over) == 4 {
                        let count = SendMessageW(over, LB_GETCOUNT, 0, 0) as i32;
                        let ih = SendMessageW(over, LB_GETITEMHEIGHT, 0, 0).max(1) as i32;
                        let mut rc = RECT::default();
                        GetClientRect(over, &mut rc);
                        let vis = (rc.bottom / ih).max(1);
                        if count > vis {
                            let top = SendMessageW(over, LB_GETTOPINDEX, 0, 0) as i32;
                            let step = if down { 1 } else { -1 };
                            let next = (top + step).clamp(0, (count - vis).max(0));
                            if next != top {
                                SendMessageW(over, LB_SETTOPINDEX, next as usize, 0);
                                night::touch_list_scroll(owner, over);
                                InvalidateRect(over, null(), 0);
                            }
                        }
                        continue;
                    }
                    if matches!(GetDlgCtrlID(over), 7 | 95)
                        && GetWindowLongW(over, GWL_STYLE) as u32 & WS_VSCROLL != 0
                    {
                        SendMessageW(over, WM_MOUSEWHEEL, msg.wParam, msg.lParam);
                        continue;
                    }
                    night::page_scroll(owner, usize::from(down));
                    continue;
                }
            }
            if !visible
                && panel.capture == 0
                && msg.message == WM_KEYDOWN
                && GetForegroundWindow() == owner
                && GetKeyState(VK_CONTROL as i32) < 0
                && GetKeyState(VK_MENU as i32) >= 0
            {
                if msg.wParam == b'A' as usize
                    && matches!(GetDlgCtrlID(msg.hwnd), 3 | 5 | 7 | 21 | 22 | 23 | 24 | 95)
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
                if !visible {
                    night::tip_hover(owner, msg.hwnd);
                }
                night::list_hover(
                    if visible { list } else { panel.list_hwnd() },
                    msg.hwnd,
                    (msg.lParam >> 16) as i16 as i32,
                );
            }
            if matches!(
                msg.message,
                WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_KEYDOWN | WM_SYSKEYDOWN
            ) {
                night::hide_tip(owner);
            }
            if visible && matches!(msg.message, WM_MOUSEWHEEL | WM_MOUSEHWHEEL) {
                if msg.message == WM_MOUSEWHEEL {
                    let delta = (msg.wParam >> 16) as i16;
                    if delta != 0 {
                        let top = SendMessageW(list, LB_GETTOPINDEX, 0, 0);
                        let end = (SendMessageW(list, LB_GETCOUNT, 0, 0) - 4).max(0);
                        SendMessageW(
                            list,
                            LB_SETTOPINDEX,
                            (top - delta.signum() as isize).clamp(0, end) as usize,
                            0,
                        );
                        night::touch_list_scroll(owner, list);
                        InvalidateRect(list, null(), 0);
                    }
                }
                continue;
            }
            if msg.message == ui::RECREATE {
                tray::icon(owner, panel.on, NIM_ADD);
                continue;
            }
            if msg.message == updater::UPDATE_MSG {
                panel.handle_update_events();
                continue;
            }
            if panel.capture != 0 {
                let mod_bit = |vk: u16| -> u16 {
                    match vk {
                        17 | 162 | 163 => 2,
                        18 | 164 | 165 => 1,
                        16 | 160 | 161 => 4,
                        91 | 92 => 8,
                        _ => 0,
                    }
                };
                if matches!(msg.message, WM_KEYUP | WM_SYSKEYUP) {
                    let v = msg.wParam as u16;
                    let mb = mod_bit(v);
                    if mb != 0 {
                        let mut mods = 0u16;
                        for (vk, bit) in [
                            (VK_CONTROL, 2),
                            (VK_MENU, 1),
                            (VK_SHIFT, 4),
                            (VK_LWIN, 8),
                            (VK_RWIN, 8),
                        ] {
                            if GetKeyState(vk as i32) < 0 {
                                mods |= bit;
                            }
                        }
                        mods &= !mb;
                        panel.show_capture_preview(mods);
                        continue;
                    }
                }
                if matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
                    let v = msg.wParam as u16;
                    let mut mods = 0u16;
                    for (vk, bit) in [
                        (VK_CONTROL, 2),
                        (VK_MENU, 1),
                        (VK_SHIFT, 4),
                        (VK_LWIN, 8),
                        (VK_RWIN, 8),
                    ] {
                        if GetKeyState(vk as i32) < 0 {
                            mods |= bit;
                        }
                    }
                    let mb = mod_bit(v);
                    if mb != 0 {
                        panel.show_capture_preview(mods | mb);
                        continue;
                    }
                    let k = v | (mods << 8);
                    if v == VK_ESCAPE {
                        panel.capture = 0;
                        panel.buttons();
                        night::set_capture(0);
                        night::toast(owner, crate::lang::tr("已取消快捷键设置。"), false);
                    } else if v == VK_BACK || v == VK_DELETE || keys::valid(k) {
                        let clear = v == VK_BACK || v == VK_DELETE;
                        if let Err(e) = panel.record((!clear).then_some(k), &rules) {
                            night::toast(owner, &e, true);
                        }
                    } else {
                        let hint = if v == VK_F12 {
                            crate::lang::tr("F12 为 Windows 系统保留键，请改用 F1–F11 或组合键。")
                        } else if mods == 0 {
                            crate::lang::tr(
                                "单个按键容易误触，请搭配 Ctrl / Alt / Shift（如 Alt+1），或直接按 F1–F11。",
                            )
                        } else {
                            crate::lang::tr(
                                "暂不支持该按键，请使用 F1–F11 或 Ctrl / Alt / Shift + 字母/数字/空格。",
                            )
                        };
                        night::toast(owner, hint, true);
                        continue;
                    }
                    bind(&panel, &rules);
                    continue;
                }
                let is_user_cmd = msg.message == ui::EVENT
                    && (msg.wParam >> 16) == 0
                    && !matches!(msg.wParam & 65535, 94 | 123 | 125 | 126 | 127);
                if is_user_cmd
                    || msg.message == WM_ACTIVATEAPP
                    || GetForegroundWindow() != owner
                {
                    let same_btn = is_user_cmd && (msg.wParam & 65535) == panel.capture;
                    panel.capture = 0;
                    panel.buttons();
                    night::set_capture(0);
                    bind(&panel, &rules);
                    if same_btn {
                        night::toast(owner, crate::lang::tr("已取消快捷键设置。"), false);
                        continue;
                    }
                }
            }
            if msg.message == typing::FIRE {
                let h = msg.lParam as HWND;
                if !visible
                    && panel.on
                    && panel.capture == 0
                    && h == GetForegroundWindow()
                    && let Some(r) = rules.get(msg.wParam >> 16)
                    && execute(
                        r,
                        h,
                        owner,
                        (msg.wParam >> 8) & 255,
                        msg.wParam as u8,
                        ExecGuard {
                            sensitive: panel.sensitive_guard(),
                            confirm_risky_open: panel.confirm_risky_open(),
                            excludes: &panel.excludes,
                        },
                    )
                {
                    *usage.entry(r.name.clone()).or_insert(0) += 1;
                    save_usage(&path, &usage, panel.encrypted);
                }
                continue;
            }
            if msg.message == ui::EVENT {
                let result = panel.event(msg.wParam, &mut rules);
                if (91..=93).contains(&(msg.wParam & 65535)) {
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
                    Err(e) => night::toast(owner, &e, true),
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
                if panel.capture != 0 {
                    continue;
                }
                if panel.pause_key == Some(msg.wParam as u16) {
                    PostMessageW(owner, ui::EVENT, 16, 0);
                    continue;
                }
                if !panel.on {
                    continue;
                }
                if !visible {
                    target = GetForegroundWindow();
                    target_title = query(target);
                    target_proc = typing::process_name(target);
                }
                if msg.wParam == panel.launcher as usize {
                    night::sync_dpi(owner);
                    night::style_popup(win);
                    let p = night::px;
                    let mut mi = MONITORINFO {
                        cbSize: size_of::<MONITORINFO>() as u32,
                        ..Default::default()
                    };
                    let mon = MonitorFromWindow(
                        if target.is_null() { owner } else { target },
                        MONITOR_DEFAULTTONEAREST,
                    );
                    GetMonitorInfoW(mon, &mut mi);
                    let work = mi.rcWork;
                    let pw = p(580).min(work.right - work.left - p(24));
                    let ph = p(428).min(work.bottom - work.top - p(24));
                    let left = work.left + (work.right - work.left - pw) / 2;
                    let top = work.top + (work.bottom - work.top - ph) / 2;
                    SetWindowPos(win, HWND_TOPMOST, left, top, pw, ph, SWP_NOACTIVATE);
                    let edit_w = (pw - p(210)).max(p(160));
                    SendMessageW(edit, WM_SETFONT, night::font(15) as usize, 1);
                    MoveWindow(edit, p(46), p(23), edit_w, p(26), 1);
                    SendMessageW(list, WM_SETFONT, night::font(15) as usize, 1);
                    MoveWindow(list, p(14), p(72), pw - p(28), ph - p(154), 1);
                    SendMessageW(list, LB_SETITEMHEIGHT, 0, p(58) as isize);
                    night::scroll(list);
                    SetWindowTextW(edit, w!(""));
                    last.clear();
                    hits = refresh(
                        &rules,
                        &last,
                        list,
                        Some((&target_title, &target_proc, &usage)),
                        None,
                        None,
                    );
                    update_popup_preview(win, list, &hits, &rules, &target_proc);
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
                        update_popup_preview(win, list, &hits, &rules, &target_proc);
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
                    if msg.hwnd == list && msg.message == WM_LBUTTONUP {
                        update_popup_preview(win, list, &hits, &rules, &target_proc);
                    }
                    let current = query(edit);
                    if current != last {
                        hits = refresh(
                            &rules,
                            &current,
                            list,
                            Some((&target_title, &target_proc, &usage)),
                            None,
                            None,
                        );
                        last = current;
                        update_popup_preview(win, list, &hits, &rules, &target_proc);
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
                    if execute(
                        &rules[i],
                        target,
                        owner,
                        0,
                        0,
                        ExecGuard {
                            sensitive: panel.sensitive_guard(),
                            confirm_risky_open: panel.confirm_risky_open(),
                            excludes: &panel.excludes,
                        },
                    ) {
                        *usage.entry(rules[i].name.clone()).or_insert(0) += 1;
                        save_usage(&path, &usage, panel.encrypted);
                    }
                } else {
                    night::toast(
                        panel.win,
                        crate::lang::tr("请先切换到要输入文字的应用，例如记事本。"),
                        true,
                    );
                }
            }
        }
        tray::icon(owner, panel.on, NIM_DELETE);
        if !mutex.is_null() {
            CloseHandle(mutex);
        }
    }
}
