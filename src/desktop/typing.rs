use super::*;
use std::cell::RefCell;
use windows_sys::Win32::System::{DataExchange::*, Memory::*, Threading::*};

pub const FIRE: u32 = WM_APP + 3;

#[derive(Default)]
struct State {
    window: usize,
    owner: usize,
    boundary: bool,
    blocked: bool,
    guard_sensitive: bool,
    excludes: Vec<String>,
    entries: Vec<(usize, trigger::Options, trigger::Matcher)>,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State::default());
}

pub struct Listener(HHOOK);
impl Drop for Listener {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                UnhookWindowsHookEx(self.0);
            }
        }
    }
}

pub fn process_name(hwnd: HWND) -> String {
    unsafe {
        if hwnd.is_null() {
            return String::new();
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return String::new();
        }
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_h.is_null() {
            return String::new();
        }
        let mut buf = [0u16; 512];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_h, 0, buf.as_mut_ptr(), &mut len) != 0;
        CloseHandle(proc_h);
        if !ok || len == 0 {
            return String::new();
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        full.rsplit(['\\', '/'])
            .next()
            .unwrap_or("")
            .to_ascii_lowercase()
    }
}

pub fn listen(
    owner: HWND,
    rules: &[Rule],
    excludes: &[String],
    guard_sensitive: bool,
    on: bool,
) -> Listener {
    let mut s = State {
        owner: owner as usize,
        guard_sensitive,
        excludes: excludes.to_vec(),
        ..Default::default()
    };
    if on {
        for (i, r) in rules.iter().enumerate() {
            if r.enabled && !r.opts.string.is_empty() {
                s.entries.push((i, r.opts.clone(), Default::default()))
            }
        }
    }
    if s.entries.is_empty() {
        return Listener(null_mut());
    }
    STATE.with(|cell| cell.replace(s));
    let hook = unsafe {
        SetWindowsHookExW(
            WH_KEYBOARD_LL,
            Some(handle),
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
            0,
        )
    };
    if hook.is_null() {
        ui::alert(owner, crate::lang::tr("无法启用输入触发串"))
    }
    Listener(hook)
}

unsafe extern "system" fn handle(code: i32, w: usize, l: isize) -> isize {
    unsafe {
        if code == 0 && w == WM_KEYDOWN as usize {
            let ev = &*(l as *const KBDLLHOOKSTRUCT);
            if ev.flags & LLKHF_INJECTED == 0 && !matches!(ev.vkCode, 16 | 160 | 161) {
                let h = GetForegroundWindow();
                if h.is_null() {
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                // Zero-touch fast path: when switching to a sensitive or excluded window,
                // immediately reset matcher state and skip ToUnicodeEx completely.
                let skip_window = STATE.with(|cell| {
                    let Ok(mut s) = cell.try_borrow_mut() else {
                        return true;
                    };
                    if s.owner == h as usize {
                        return true;
                    }
                    if s.window != h as usize {
                        s.window = h as usize;
                        s.boundary = true;
                        for (_, _, m) in &mut s.entries {
                            *m = Default::default();
                        }
                        let proc_name = process_name(h);
                        let is_sens = s.guard_sensitive && trigger::is_sensitive_app(&proc_name);
                        let is_excl = !is_sens
                            && !s.excludes.is_empty()
                            && trigger::is_excluded(&proc_name, &query(h), &s.excludes);
                        s.blocked = is_sens || is_excl;
                    }
                    s.blocked
                });
                if skip_window {
                    return CallNextHookEx(null_mut(), code, w, l);
                }
                let plain = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
                    .iter()
                    .all(|k| GetAsyncKeyState(*k as i32) >= 0);

                // Allow Backspace to unwind matcher prefix state without storing characters.
                if ev.vkCode == VK_BACK as u32 && plain {
                    STATE.with(|cell| {
                        if let Ok(mut s) = cell.try_borrow_mut()
                            && s.window == h as usize
                            && s.owner != h as usize
                            && !s.blocked
                        {
                            for (_, _, m) in &mut s.entries {
                                m.backspace();
                            }
                        }
                    });
                    return CallNextHookEx(null_mut(), code, w, l);
                }

                let mut state = [0u8; 256];
                state[16] = (GetAsyncKeyState(VK_SHIFT as i32) >> 8) as u8;
                state[20] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
                let mut out = [0u16; 8];
                let printable = GetWindowThreadProcessId(h, null_mut())
                    != GetWindowThreadProcessId(
                        STATE.with(|s| s.borrow().owner as HWND),
                        null_mut(),
                    )
                    && plain
                    && ToUnicodeEx(
                        ev.vkCode,
                        ev.scanCode,
                        state.as_ptr(),
                        out.as_mut_ptr(),
                        8,
                        4,
                        GetKeyboardLayout(GetWindowThreadProcessId(h, null_mut())),
                    ) == 1
                    && matches!(out[0], 9 | 13 | 32..=126);

                let hit = STATE.with(|cell| {
                    let Ok(mut s) = cell.try_borrow_mut() else {
                        return false;
                    };
                    if !printable || s.blocked || s.owner == h as usize {
                        s.boundary = true;
                        for (_, _, m) in &mut s.entries {
                            *m = Default::default();
                        }
                        return false;
                    }
                    let st = &mut *s;
                    let c = out[0] as u8;
                    let boundary = st.boundary;
                    st.boundary = !c.is_ascii_alphanumeric() && c != b'_';
                    let mut cached_ctx: Option<(String, String)> = None;
                    let mut found = None;
                    for (i, o, m) in &mut st.entries {
                        if let Some((erase, keep)) = m.feed(o, c, boundary) {
                            let need_ctx =
                                !o.window.is_empty() || !st.excludes.is_empty() || st.guard_sensitive;
                            let allowed = if need_ctx {
                                let (title, proc) =
                                    cached_ctx.get_or_insert_with(|| (query(h), process_name(h)));
                                !(st.guard_sensitive && trigger::is_sensitive_app(proc))
                                    && !trigger::is_excluded(proc, title, &st.excludes)
                                    && o.matches_context(title, proc)
                            } else {
                                true
                            };
                            if allowed {
                                let immediate = o.flags & trigger::FLAG_IMMEDIATE != 0;
                                let suffix = if keep { c } else { 0 };
                                found = Some((*i, erase, suffix, !immediate));
                                break;
                            }
                        }
                    }
                    if let Some((i, n, suffix, suppress)) = found {
                        st.window = 0;
                        return PostMessageW(
                            st.owner as HWND,
                            FIRE,
                            (i << 16) | (n << 8) | suffix as usize,
                            h as isize,
                        ) != 0
                            && suppress;
                    }
                    false
                });
                if hit {
                    return 1;
                }
            }
        }
        CallNextHookEx(null_mut(), code, w, l)
    }
}

pub fn key(events: &mut Vec<INPUT>, vk: u16, up: bool) {
    events.push(INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                ..Default::default()
            },
        },
    })
}

pub fn tap(events: &mut Vec<INPUT>, vk: u16) {
    key(events, vk, false);
    key(events, vk, true)
}

pub fn read_clipboard(owner: HWND) -> Option<String> {
    unsafe {
        for attempt in 0..3 {
            if OpenClipboard(owner) != 0 {
                let mut result = None;
                let h = GetClipboardData(13);
                if !h.is_null() {
                    let ptr = GlobalLock(h as _) as *const u16;
                    if !ptr.is_null() {
                        let mut len = 0usize;
                        while *ptr.add(len) != 0 && len < 2_000_000 {
                            len += 1;
                        }
                        let slice = std::slice::from_raw_parts(ptr, len);
                        result = Some(String::from_utf16_lossy(slice).replace("\r\n", "\n"));
                        GlobalUnlock(h as _);
                    }
                }
                CloseClipboard();
                return result;
            }
            if attempt < 2 {
                std::thread::sleep(std::time::Duration::from_millis(12));
            }
        }
        None
    }
}

pub fn clipboard(owner: HWND, value: &str) -> bool {
    let buf = wide(&value.replace('\n', "\r\n"));
    unsafe {
        for attempt in 0..3 {
            if OpenClipboard(owner) != 0 {
                let mem = GlobalAlloc(GMEM_MOVEABLE, buf.len() * 2);
                if mem.is_null() {
                    CloseClipboard();
                    return false;
                }
                let p = GlobalLock(mem);
                if p.is_null() {
                    GlobalFree(mem);
                    CloseClipboard();
                    return false;
                }
                std::ptr::copy_nonoverlapping(buf.as_ptr(), p as *mut u16, buf.len());
                GlobalUnlock(mem);
                let ok = EmptyClipboard() != 0 && !SetClipboardData(13, mem).is_null();
                if ok {
                    mark_clipboard_private();
                } else {
                    GlobalFree(mem);
                }
                CloseClipboard();
                return ok;
            }
            if attempt < 2 {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        false
    }
}

#[repr(C)]
struct DropFiles {
    p_files: u32,
    pt_x: i32,
    pt_y: i32,
    f_nc: i32,
    f_wide: i32,
}

pub fn clipboard_files(owner: HWND, paths: &[&str]) -> bool {
    if paths.is_empty() {
        return false;
    }
    let mut wide_list: Vec<u16> = Vec::new();
    for p in paths {
        if p.is_empty() || p.contains('\0') {
            return false;
        }
        wide_list.extend(p.encode_utf16());
        wide_list.push(0);
    }
    wide_list.push(0);

    let header_size = std::mem::size_of::<DropFiles>();
    let total_bytes = header_size + wide_list.len() * std::mem::size_of::<u16>();

    unsafe {
        for attempt in 0..3 {
            if OpenClipboard(owner) != 0 {
                let mem = GlobalAlloc(GMEM_MOVEABLE | GMEM_ZEROINIT, total_bytes);
                if mem.is_null() {
                    CloseClipboard();
                    return false;
                }
                let ptr = GlobalLock(mem) as *mut u8;
                if ptr.is_null() {
                    GlobalFree(mem);
                    CloseClipboard();
                    return false;
                }
                let hdr = DropFiles {
                    p_files: header_size as u32,
                    pt_x: 0,
                    pt_y: 0,
                    f_nc: 0,
                    f_wide: 1,
                };
                std::ptr::copy_nonoverlapping(
                    (&hdr as *const DropFiles).cast::<u8>(),
                    ptr,
                    header_size,
                );
                std::ptr::copy_nonoverlapping(
                    wide_list.as_ptr().cast::<u8>(),
                    ptr.add(header_size),
                    wide_list.len() * 2,
                );
                GlobalUnlock(mem);

                // CF_HDROP = 15
                let ok = EmptyClipboard() != 0 && !SetClipboardData(15, mem).is_null();
                if ok {
                    let fmt = RegisterClipboardFormatW(w!("Preferred DropEffect"));
                    if fmt != 0 {
                        let eff = GlobalAlloc(GMEM_MOVEABLE, 4);
                        if !eff.is_null() {
                            let ep = GlobalLock(eff) as *mut u32;
                            if !ep.is_null() {
                                *ep = 1; // DROPEFFECT_COPY
                                GlobalUnlock(eff);
                                if SetClipboardData(fmt, eff).is_null() {
                                    GlobalFree(eff);
                                }
                            } else {
                                GlobalFree(eff);
                            }
                        }
                    }
                    mark_clipboard_private();
                } else {
                    GlobalFree(mem);
                }
                CloseClipboard();
                return ok;
            }
            if attempt < 2 {
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
        }
        false
    }
}

unsafe fn mark_clipboard_private() {
    unsafe {
        for name in [
            w!("ExcludeClipboardContentFromMonitorProcessing"),
            w!("CanIncludeInClipboardHistory"),
            w!("CanUploadToCloudClipboard"),
        ] {
            let fmt = RegisterClipboardFormatW(name);
            if fmt != 0 {
                let mem = GlobalAlloc(GMEM_MOVEABLE, 4);
                if !mem.is_null() {
                    let p = GlobalLock(mem);
                    if !p.is_null() {
                        std::ptr::write_bytes(p, 0, 4);
                        GlobalUnlock(mem);
                        if SetClipboardData(fmt, mem).is_null() {
                            GlobalFree(mem);
                        }
                    } else {
                        GlobalFree(mem);
                    }
                }
            }
        }
    }
}
