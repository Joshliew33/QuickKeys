use super::*;
use std::cell::RefCell;
use windows_sys::Win32::System::{DataExchange::*, Memory::*};
pub const FIRE: u32 = WM_APP + 3;
#[derive(Default)]
struct State {
    window: usize,
    owner: usize,
    boundary: bool,
    entries: Vec<(usize, trigger::Options, trigger::Matcher)>,
}
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}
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
pub fn listen(owner: HWND, rules: &[Rule], on: bool) -> Listener {
    let mut s = State {
        owner: owner as usize,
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
                let mut state = [0u8; 256];
                state[16] = (GetAsyncKeyState(VK_SHIFT as i32) >> 8) as u8;
                state[20] = (GetKeyState(VK_CAPITAL as i32) & 1) as u8;
                let mut out = [0u16; 8];
                let plain = [VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN]
                    .iter()
                    .all(|k| GetAsyncKeyState(*k as i32) >= 0);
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
                    if !printable || s.window != h as usize || s.owner == h as usize {
                        s.window = h as usize;
                        s.boundary = true;
                        for (_, _, m) in &mut s.entries {
                            *m = Default::default()
                        }
                        if !printable || s.owner == h as usize {
                            return false;
                        }
                    }
                    let c = out[0] as u8;
                    let boundary = s.boundary;
                    s.boundary = !c.is_ascii_alphanumeric() && c != b'_';
                    let mut found = None;
                    for (i, o, m) in &mut s.entries {
                        if let Some((erase, keep)) = m.feed(o, c, boundary)
                            && (o.window.is_empty() || o.matches(&query(h)))
                        {
                            let immediate = o.flags & 1 != 0;
                            let suffix = if keep { c } else { 0 };
                            found = Some((*i, erase, suffix, !immediate));
                            break;
                        }
                    }
                    if let Some((i, n, suffix, suppress)) = found {
                        s.window = 0;
                        return PostMessageW(
                            s.owner as HWND,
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
pub fn clipboard(owner: HWND, value: &str) -> bool {
    let buf = wide(&value.replace('\n', "\r\n"));
    unsafe {
        let mem = GlobalAlloc(GMEM_MOVEABLE, buf.len() * 2);
        if mem.is_null() {
            return false;
        }
        let p = GlobalLock(mem);
        if p.is_null() {
            GlobalFree(mem);
            return false;
        }
        std::ptr::copy_nonoverlapping(buf.as_ptr(), p as *mut u16, buf.len());
        GlobalUnlock(mem);
        if OpenClipboard(owner) == 0 {
            GlobalFree(mem);
            return false;
        }
        let ok = EmptyClipboard() != 0 && !SetClipboardData(13, mem).is_null();
        CloseClipboard();
        if !ok {
            GlobalFree(mem);
        }
        ok
    }
}
