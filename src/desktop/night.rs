use super::*;
use windows_sys::Win32::{
    Graphics::{Dwm::DwmSetWindowAttribute, Gdi::*},
    UI::Controls::*,
};
const BASE: u32 = 0x0d0e19;
const RAIL: u32 = 0x11121f;
const WELL: u32 = 0x191b2c;
const LINE: u32 = 0x2c3047;
const TEXT: u32 = 0xf2f1ff;
const MUTED: u32 = 0xa1a5be;
thread_local! {static PALETTE:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
pub fn theme(win: HWND, prefs: u32) {
    PALETTE.set(((prefs >> 5) & 3).min(2) as usize);
    unsafe {
        RedrawWindow(
            win,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
        );
    }
}
fn accent() -> u32 {
    [0xb89aff, 0x57e3c7, 0xff9bbb][PALETTE.get()]
}
fn primary() -> u32 {
    [0x814fee, 0x08796e, 0xc33d71][PALETTE.get()]
}

fn rgb(v: u32) -> u32 {
    v.swap_bytes() >> 8
}
pub fn brush(v: u32) -> HBRUSH {
    use std::sync::OnceLock;
    static CACHE: OnceLock<[usize; 4]> = OnceLock::new();
    let colors = [BASE, RAIL, WELL, LINE];
    let handles =
        CACHE.get_or_init(|| colors.map(|c| unsafe { CreateSolidBrush(rgb(c)) as usize }));
    handles[colors.iter().position(|c| *c == v).unwrap_or(0)] as _
}
pub fn font(size: i32) -> HFONT {
    use std::sync::OnceLock;
    static CACHE: OnceLock<[[usize; 5]; 7]> = OnceLock::new();
    let sizes = [13, 14, 15, 18, 22];
    let cache = CACHE.get_or_init(|| {
        std::array::from_fn(|z| {
            sizes.map(|n| unsafe {
                CreateFontW(
                    -(n * (80 + z as i32 * 10) + 50) / 100,
                    0,
                    0,
                    0,
                    if n >= 18 { 700 } else { 400 },
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    5,
                    0,
                    w!("Microsoft YaHei UI"),
                ) as usize
            })
        })
    });
    let handles = &cache[((zoom() - 80) / 10) as usize];
    handles[sizes.iter().position(|n| *n == size).unwrap_or(2)] as _
}
pub fn title(h: HWND) {
    unsafe {
        for (attr, value) in [(20, 1u32), (35, rgb(BASE)), (36, rgb(MUTED))] {
            DwmSetWindowAttribute(h, attr, (&value as *const u32).cast(), 4);
        }
    }
}
struct Canvas(HDC);
impl Canvas {
    fn image(&self, x: i32, y: i32, w: i32, h: i32, buf: &[u8]) {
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
    fn glyph(&self, id: usize, x: i32, y: i32, color: u32, bg: u32) {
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

    fn rect(&self, [x, y, width, height]: [i32; 4], color: u32, border: u32, r: i32) {
        unsafe {
            let b = SelectObject(self.0, GetStockObject(DC_BRUSH));
            let p = SelectObject(self.0, GetStockObject(DC_PEN));
            SetDCBrushColor(self.0, rgb(color));
            SetDCPenColor(self.0, rgb(border));
            RoundRect(self.0, x, y, x + width, y + height, r, r);
            SelectObject(self.0, b);
            SelectObject(self.0, p);
        }
    }
    fn text(&self, s: &str, [x, y, w, h]: [i32; 4], color: u32, size: i32, center: bool) {
        unsafe {
            let old = SelectObject(self.0, font(size));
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
    fn sky(&self, idx: usize, [x, y, w, h]: [i32; 4], crop: bool) {
        let preview = [
            include_bytes!("../../assets/dusk-preview.bgr"),
            include_bytes!("../../assets/tide-preview.bgr"),
            include_bytes!("../../assets/rose-preview.bgr"),
        ];
        let sky = if crop {
            preview[idx]
        } else {
            [
                include_bytes!("../../assets/dusk.bgr"),
                include_bytes!("../../assets/tide.bgr"),
                include_bytes!("../../assets/rose.bgr"),
            ][idx]
        };
        let sw = (110 * w / h).clamp(1, 328);
        let sh = (328 * h / w).clamp(1, 110);
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: 328,
                biHeight: -110,
                biPlanes: 1,
                biBitCount: 24,
                ..Default::default()
            },
            ..Default::default()
        };
        unsafe {
            SetStretchBltMode(self.0, HALFTONE);
            StretchDIBits(
                self.0,
                x,
                y,
                w,
                h,
                if crop {
                    (249 - sw / 2).min(328 - sw)
                } else {
                    0
                },
                if crop { (59 - sh / 2).min(110 - sh) } else { 0 },
                if crop { sw } else { 328 },
                if crop { sh } else { 110 },
                sky.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
    }
    fn back(&self, popup: bool, h: HWND) {
        let mut r = RECT::default();
        unsafe {
            GetClientRect(h, &mut r);
        }
        self.rect([0, 0, r.right, r.bottom], BASE, BASE, 0);
        if popup {
            self.rect([px(16), px(14), px(488), px(44)], WELL, LINE, 14);
            return;
        }
        let s = get_scene(r.right, r.bottom);
        let off = OFFSET.get();
        let area = |[x, y, w, h]: [i32; 4]| [px(x), px(y) - off, px(w), px(h)];
        if s.rail > 0 {
            self.rect([0, 0, px(s.rail), r.bottom], RAIL, RAIL, 0);
            if s.rail == 322 && r.right >= px(900) {
                self.sky(PALETTE.get(), area([0, 0, 322, 94]), false);
            }
        }
        for card in s.cards {
            self.rect(area(card), WELL, LINE, px(22));
            if card[3] > 140 && card[2] >= 470 {
                self.rect(
                    area([card[0] + card[2] / 2 - 2, card[1] + 14, 1, card[3] - 28]),
                    LINE,
                    LINE,
                    0,
                );
            }
        }
        for (label, b, size) in s.labels {
            self.text(
                label,
                area(b),
                if size >= 20 {
                    TEXT
                } else if size >= 17 {
                    accent()
                } else {
                    MUTED
                },
                size,
                false,
            );
        }
        let focus = unsafe { GetFocus() };
        for (id, [x, y, w, height]) in s.nodes {
            let edge = if focus == unsafe { GetDlgItem(h, id) } {
                accent()
            } else {
                LINE
            };
            match id {
                3 => {
                    self.rect(area([16, y - 7, w + 90, 40]), WELL, edge, 16);
                    self.glyph(7, px(23), px(y + 13) - off - 9, MUTED, WELL);
                    self.text("Ctrl+F", area([x + w, y, 53, 26]), MUTED, 13, true);
                }
                5 | 21 | 22 => self.rect(area([x - 11, y - 7, w + 22, 40]), WELL, edge, 16),
                7 => {
                    let extra = if w + 28 < 520 && !VIEW.get().file {
                        80
                    } else {
                        42
                    };
                    self.rect(
                        area([x - 14, y - 13, w + 28, height + 22 + extra]),
                        WELL,
                        edge,
                        16,
                    );
                    self.rect(area([x, y + height + 5, w, 1]), LINE, LINE, 0);
                }
                97 => self.rect(
                    area([x, y - 7, (r.right * 100 / zoom()) - 2 * x + s.rail, 1]),
                    LINE,
                    LINE,
                    0,
                ),
                _ => {}
            }
        }
    }
    fn draw(&self, d: &DRAWITEMSTRUCT) {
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
            let mut parts = s.splitn(3, '\t');
            let icon = parts
                .next()
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(0)
                .min(5);
            let file = icon >= 4;
            let key = parts.next().unwrap_or("");
            let name = parts.next().unwrap_or("");
            let y = a.top;
            let bg = if id == 4 { RAIL } else { BASE };
            self.rect([0, y, w, height], bg, bg, 0);
            if selected {
                self.rect(
                    [0, y + 2, w, height - 4],
                    blend(RAIL, accent(), 0.15),
                    blend(RAIL, accent(), 0.43),
                    16,
                );
                self.rect([0, y + height / 2 - 12, 3, 24], accent(), accent(), 3);
            }
            let color = [0xbfa7ff, 0xffa9ce, 0xffc285, 0x71dcd1, 0x8abfff, 0x80e6c3][icon];
            let tile = blend(RAIL, color, 0.16);
            self.rect([11, y + height / 2 - 18, 36, 36], tile, tile, 20);
            self.glyph(icon, 20, y + height / 2 - 9, color, tile);
            self.text(name, [56, y + px(4), w - 66, px(24)], TEXT, 15, false);
            self.text(
                if key.is_empty() {
                    if file {
                        crate::lang::tr("打开文件或网址")
                    } else {
                        crate::lang::tr("快捷短语")
                    }
                } else {
                    key
                },
                [56, y + px(28), w - 64, px(22)],
                if selected { accent() } else { MUTED },
                13,
                false,
            );
            return;
        }
        let s = query(h);
        if (80..=82).contains(&id) {
            let theme = (id - 80) as usize;
            let active = theme == PALETTE.get();
            let edge = if active {
                accent()
            } else if d.itemState & ODS_FOCUS != 0 {
                TEXT
            } else {
                LINE
            };
            self.rect([0, 0, w, height], BASE, BASE, 0);
            self.rect(
                [0, 0, w, height],
                if active {
                    blend(WELL, accent(), 0.15)
                } else {
                    WELL
                },
                edge,
                16,
            );
            self.sky(theme, [px(5), px(5), w - px(10), height - px(42)], true);
            self.text(
                &s,
                [0, height - px(36), w, px(34)],
                if active { accent() } else { TEXT },
                14,
                true,
            );
            if active {
                self.rect([w - 28, 10, 20, 20], accent(), accent(), 20);
                self.glyph(12, w - 27, 11, BASE, accent());
            }
            return;
        }

        let bg = if matches!(id, 8..=10 | 40 | 41 | 45|52..=57|84..=87) {
            WELL
        } else if matches!(id, 1 | 2 | 13 | 14 | 50 | 51 | 70..=72)
            && (!narrow(unsafe { GetParent(h) }) || VIEW.get().library)
        {
            RAIL
        } else {
            BASE
        };
        self.rect([0, 0, w, height], bg, bg, 0);
        let focus = d.itemState & ODS_FOCUS != 0;
        if matches!(id, 20 | 30..=37|52..=56) {
            let on = unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) != 0 };
            let t = progress(h, on);
            let fill = blend(0x343750, blend(primary(), accent(), 0.38), t);
            let y = height / 2 - 9;
            let x = if (52..=56).contains(&id) { w - 42 } else { 0 };
            self.rect([x, y, 32, 18], fill, if focus { TEXT } else { fill }, 18);
            let dot = blend(0xafafcb, 0xffffff, t);
            self.rect(
                [x + 3 + (13. * t).round() as i32, y + 3, 12, 12],
                dot,
                dot,
                12,
            );
            self.text(
                &s,
                [
                    if x == 0 { 39 } else { 6 },
                    0,
                    w - if x == 0 { 39 } else { 52 },
                    height,
                ],
                if on { TEXT } else { MUTED },
                14,
                false,
            );
            return;
        }
        let tab = matches!(id, 70..=72);
        let active = tab && unsafe { GetWindowLongPtrW(h, GWLP_USERDATA) != 0 };
        let (fill, ink) = match id {
            1 | 12 | 83 | 90 => (primary(), 0xffffff),
            91..=93 if id as usize == 91 + crate::lang::index() => (primary(), 0xffffff),
            57 => (blend(WELL, accent(), 0.08), accent()),
            16 if s.starts_with(crate::lang::tr("已启用")) => (0x102e2c, 0x67e4bd),
            16 => (0x442f28, 0xffbf81),
            6 => (blend(BASE, accent(), 0.15), blend(accent(), TEXT, 0.35)),
            84 | 86 => (0x303449, TEXT),
            85 => (blend(WELL, accent(), 0.16), accent()),
            11 => (BASE, 0xff99ae),
            70..=72 if active => (blend(RAIL, accent(), 0.2), blend(accent(), TEXT, 0.35)),
            13 | 14 | 42 | 44 | 50 | 51 | 70..=72 => (bg, MUTED),
            8..=10 | 40 | 41 | 45 => (WELL, 0xc5c8e1),
            _ => (0x22253b, TEXT),
        };
        let fill = if selected {
            0x39546a
        } else {
            blend(
                fill,
                0xffffff,
                progress(h, HOVER.get() == h as usize) * 0.11,
            )
        };
        let ink = if d.itemState & ODS_DISABLED != 0 {
            0x737792
        } else if selected {
            TEXT
        } else {
            ink
        };
        let gradient = matches!(id, 1 | 12) && !selected;
        let tint = |x: i32| {
            if gradient {
                blend(
                    fill,
                    accent(),
                    0.24 * ((x - w / 3).max(0) as f32 / (w as f32 * 0.67)),
                )
            } else {
                fill
            }
        };
        let stride = ((w * 3 + 3) & !3) as usize;
        let mut pixels = vec![0u8; stride * height as usize];
        for x in 0..w {
            let face = tint(x);
            let border = if focus { accent() } else { face };
            for y in 0..height {
                let dx = (9. - (x.min(w - 1 - x) as f32 + 0.5)).max(0.);
                let dy = (9. - (y.min(height - 1 - y) as f32 + 0.5)).max(0.);
                let edge = 9.5 - (dx * dx + dy * dy).sqrt();
                let value = if edge < 1. {
                    blend(bg, border, edge.max(0.))
                } else if focus && (y == 0 || y == height - 1 || x == 0 || x == w - 1) {
                    border
                } else if edge < 2. {
                    blend(border, face, edge - 1.)
                } else {
                    face
                };
                let start = y as usize * stride + x as usize * 3;
                pixels[start..start + 3].copy_from_slice(&value.to_le_bytes()[..3]);
            }
        }
        self.image(0, 0, w, height, &pixels);
        let icon = match id {
            1 => 9,
            90 => 21,
            2 | 10 => 10,
            88 => 15,
            89 => 1,
            6 => 8,
            8 => 2,
            9 => 3,
            11 => 13,
            12 => 12,
            13 => 17,
            14 => 16,
            15 => 7,
            40 => 11,
            41 => 20,
            45 => 19,
            50 => 14,
            51 => 15,
            _ => 99,
        };
        let size = if matches!(id, 13 | 14 | 50 | 51) {
            13
        } else {
            14
        };
        let len = s
            .chars()
            .map(|c| if c.is_ascii() { px(8) } else { px(size) })
            .sum::<i32>();
        if id == 16 {
            self.rect([px(13), height / 2 - 4, 8, 8], ink, ink, 8);
            self.text(&s, [px(22), 0, w - px(30), height], ink, 14, true);
        } else if icon < 99 && len + 24 < w {
            let left = ((w - len - 24) / 2).max(3);
            self.glyph(icon, left, height / 2 - 9, ink, tint(left + 9));
            self.text(&s, [left + 24, 0, w - left - 24, height], ink, size, false);
        } else {
            self.text(&s, [3, 0, w - 6, height], ink, size, true);
        }
    }
}
pub fn paint(h: HWND, m: u32, w: usize, l: isize, popup: bool) -> Option<isize> {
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
            WM_COMMAND if !popup && matches!(w >> 16, 0x100 | 0x200) => {
                InvalidateRect(h, null(), 1);
                None
            }
            // Composite the panel and its children together after the layout batch.
            WM_ERASEBKGND if !popup => Some(1),
            WM_PAINT if !popup => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                if !dc.is_null() {
                    Canvas(dc).back(false, h);
                }
                EndPaint(h, &ps);
                Some(0)
            }
            WM_ERASEBKGND => {
                Canvas(w as _).back(popup, h);
                Some(1)
            }
            WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
                let dc = w as HDC;
                let id = GetDlgCtrlID(l as HWND);
                let bg = match m {
                    WM_CTLCOLOREDIT => WELL,
                    WM_CTLCOLORSTATIC if id == 95 => WELL,
                    WM_CTLCOLORLISTBOX if !popup => RAIL,
                    WM_CTLCOLORSTATIC if id == 96 => RAIL,
                    _ => BASE,
                };
                SetBkColor(dc, rgb(bg));
                SetTextColor(
                    dc,
                    rgb(if m == WM_CTLCOLORSTATIC && !matches!(id, 99 | 95) {
                        MUTED
                    } else {
                        TEXT
                    }),
                );
                Some(brush(bg) as isize)
            }
            WM_DRAWITEM => {
                let d = &*(l as *const DRAWITEMSTRUCT);
                Canvas(d.hDC).draw(d);
                Some(1)
            }
            WM_MEASUREITEM => {
                let d = &mut *(l as *mut MEASUREITEMSTRUCT);
                d.itemHeight = px(56) as u32;
                Some(1)
            }
            WM_COMMAND if matches!(w, 20 | 30..=37) => {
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
pub fn toggle(b: HWND, on: bool) {
    unsafe {
        SetWindowLongPtrW(b, GWLP_USERDATA, on as isize);
        InvalidateRect(b, null(), 1);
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
        if GetDlgCtrlID(h) != 7 && GetWindowLongW(h, GWL_STYLE) as u32 & WS_VSCROLL != 0 {
            SetWindowTheme(h, w!("DarkMode_Explorer"), null());
        }
    }
}

// Process-wide 32-bit icon shared by the title bar, task switcher and tray.
pub fn icon() -> HICON {
    unsafe {
        LoadIconW(
            windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null()),
            1usize as _,
        )
    }
}
thread_local! {
 static VIEW:std::cell::Cell<layout::View>=std::cell::Cell::new(layout::View::default());
 static OFFSET:std::cell::Cell<i32>=const{std::cell::Cell::new(0)};
 static SCALE:std::cell::Cell<i32>=const{std::cell::Cell::new(100)};
 static BUSY:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};
}
pub fn px(v: i32) -> i32 {
    (v * SCALE.get() + 50) / 100
}
pub fn zoom() -> i32 {
    SCALE.get()
}
pub fn settings() -> bool {
    VIEW.get().settings || VIEW.get().preview
}
pub fn update(win: HWND, f: impl FnOnce(&mut layout::View), reset: bool) {
    let mut v = VIEW.get();
    f(&mut v);
    VIEW.set(v);
    if reset {
        OFFSET.set(0)
    }
    reflow(win);
}
fn get_scene(w: i32, h: i32) -> layout::Scene {
    layout::scene((w * 100 / zoom()).max(280), h * 100 / zoom(), VIEW.get())
}
pub fn narrow(win: HWND) -> bool {
    unsafe {
        let mut r = RECT::default();
        GetClientRect(win, &mut r);
        r.right < px(900)
    }
}
pub fn page_scroll(win: HWND, command: usize) {
    unsafe {
        let mut info = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_ALL,
            ..Default::default()
        };
        GetScrollInfo(win, SB_VERT, &mut info);
        let step = px(52);
        let page = (info.nPage as i32 - step).max(step);
        OFFSET.set(match command {
            0 => info.nPos - step,
            1 => info.nPos + step,
            2 => info.nPos - page,
            3 => info.nPos + page,
            4 | 5 => info.nTrackPos,
            6 => 0,
            7 => info.nMax,
            _ => return,
        });
        reflow(win);
    }
}
pub fn scale(win: HWND, amount: i32, large: bool) {
    SCALE.set(amount.clamp(80, 140));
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
                SendMessageW(child, LB_SETITEMHEIGHT, 0, px(56) as isize);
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
        let mut r = RECT::default();
        GetClientRect(win, &mut r);
        let bar = if GetWindowLongW(win, GWL_STYLE) as u32 & WS_VSCROLL != 0 {
            GetSystemMetrics(SM_CXVSCROLL)
        } else {
            0
        };
        let mut s = get_scene(r.right + bar, r.bottom);
        if px(s.height) > r.bottom {
            s = get_scene(r.right + bar - GetSystemMetrics(SM_CXVSCROLL), r.bottom);
        }
        let max = px(s.height).max(r.bottom);
        let off = OFFSET.get().clamp(0, (max - r.bottom).max(0));
        OFFSET.set(off);
        let info = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_PAGE | SIF_POS | SIF_RANGE,
            nMax: max - 1,
            nPage: r.bottom as u32,
            nPos: off,
            ..Default::default()
        };
        SetScrollInfo(win, SB_VERT, &info, 1);
        GetClientRect(win, &mut r);
        s = get_scene(r.right, r.bottom);
        let mut batch = BeginDeferWindowPos(70);
        let mut child = GetWindow(win, GW_CHILD);
        while !child.is_null() {
            let id = GetDlgCtrlID(child);
            let mut flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS | SWP_NOREDRAW;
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
        scroll(GetDlgItem(win, 7));
        RedrawWindow(
            win,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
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
thread_local! {
 static MOTION:std::cell::Cell<bool>=const{std::cell::Cell::new(true)};
 static ANIM:std::cell::RefCell<Vec<(usize,std::time::Instant,bool)>>=const{std::cell::RefCell::new(Vec::new())};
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
fn blend(a: u32, b: u32, t: f32) -> u32 {
    [0u32, 8, 16].into_iter().fold(0, |s, n| {
        s | (((((a >> n) & 255) as f32 * (1. - t) + ((b >> n) & 255) as f32 * t).round() as u32)
            << n)
    })
}

thread_local! {static HOVER:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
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
        let next = if MOTION.get()
            && GetParent(h) == win
            && matches!(GetDlgCtrlID(h),1|2|6|8..=16|40..=45|50|51|70..=72|83..=89|57)
        {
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

pub mod flyout;
