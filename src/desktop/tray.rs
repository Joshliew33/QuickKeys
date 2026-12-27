use super::*;
use windows_sys::Win32::UI::Shell::*;

pub const CALLBACK: u32 = WM_APP + 2;

pub fn icon(win: HWND, on: bool, action: u32) -> bool {
    unsafe {
        let mut n = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: win,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: CALLBACK,
            hIcon: night::icon(),
            ..Default::default()
        };
        let tip = wide(if on {
            crate::lang::tr("QuickKeys · 已启用")
        } else {
            crate::lang::tr("QuickKeys · 已暂停")
        });
        let len = tip.len().min(n.szTip.len());
        n.szTip[..len].copy_from_slice(&tip[..len]);
        Shell_NotifyIconW(action, &n) != 0
    }
}

pub fn notify(win: HWND, title: &str, body: &str) -> bool {
    unsafe {
        let mut n = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: win,
            uID: 1,
            uFlags: NIF_INFO,
            dwInfoFlags: NIIF_INFO,
            ..Default::default()
        };
        let t = wide(title);
        let tlen = t.len().min(n.szInfoTitle.len().saturating_sub(1));
        n.szInfoTitle[..tlen].copy_from_slice(&t[..tlen]);
        let b = wide(body);
        let blen = b.len().min(n.szInfo.len().saturating_sub(1));
        n.szInfo[..blen].copy_from_slice(&b[..blen]);
        Shell_NotifyIconW(NIM_MODIFY, &n) != 0
    }
}

pub fn show(h: HWND) {
    unsafe {
        ShowWindow(h, SW_RESTORE);
        SetForegroundWindow(h);
    }
}

pub fn menu(h: HWND, on: bool) {
    night::flyout::show(h, 19, on as usize, false)
}
