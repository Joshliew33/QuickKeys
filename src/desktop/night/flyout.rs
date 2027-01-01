use super::*;
use std::cell::RefCell;

struct Menu {
    owner: HWND,
    heading: String,
    rows: Vec<Row>,
    active: Option<usize>,
    width: i32,
    height: i32,
}

struct Row {
    id: usize,
    icon: usize,
    text: String,
    top: i32,
    bottom: i32,
    checked: bool,
    disabled: bool,
}

thread_local! {
    static OPEN: RefCell<Option<Menu>> = const { RefCell::new(None) };
}

impl Menu {
    fn draw(&self, canvas: Canvas) {
        let c = colors();
        let bg = c.card;
        let border = blend(c.line, c.accent, if c.light { 0.2 } else { 0.3 });
        canvas.solid([0, 0, self.width, self.height], bg);
        canvas.aa_rect(
            [0, 0, self.width, self.height],
            bg,
            bg,
            border,
            px(10) as f32,
        );
        if !c.light && self.width > px(24) {
            canvas.solid([px(10), 1, self.width - px(20), 1], blend(bg, c.glow, 0.55));
        }
        canvas.text_semi(
            &self.heading,
            [px(16), px(7), self.width - px(32), px(26)],
            c.muted,
            12,
            false,
        );
        for (n, row) in self.rows.iter().enumerate() {
            let y = row.top;
            let height = row.bottom - y;
            if row.id == 0 {
                canvas.solid([px(14), y + height / 2, self.width - px(28), 1], c.line);
                continue;
            }
            let active = self.active == Some(n);
            let fill = if active {
                blend(bg, c.accent, if c.light { 0.14 } else { 0.18 })
            } else {
                bg
            };
            let ink = if row.disabled {
                blend(bg, c.muted, 0.55)
            } else if active {
                c.text
            } else {
                blend(c.text, c.muted, 0.12)
            };
            if active {
                canvas.aa_rect(
                    [px(7), y + 1, self.width - px(14), height - 2],
                    bg,
                    fill,
                    fill,
                    px(8) as f32,
                );
            }
            let (name, key) = row.text.split_once('\t').unwrap_or((&row.text, ""));
            let middle = y + height / 2;
            let tint = if row.disabled {
                ink
            } else if row.id == 14 {
                if c.light { 0xd13654 } else { 0xff97a5 }
            } else if active || row.checked {
                c.accent
            } else {
                c.muted
            };
            canvas.glyph(row.icon, px(24) - 9, middle - 9, tint, fill);
            let reserve = if key.is_empty() {
                if row.checked { 42 } else { 15 }
            } else {
                92
            };
            canvas.text(
                name,
                [px(44), y, self.width - px(44 + reserve), height],
                ink,
                14,
                false,
            );
            if !key.is_empty() {
                let chip = blend(fill, c.text, if c.light { 0.06 } else { 0.08 });
                canvas.aa_rect(
                    [self.width - px(84), middle - px(11), px(68), px(22)],
                    fill,
                    chip,
                    blend(fill, c.line, 0.7),
                    px(6) as f32,
                );
                canvas.text_mono(
                    key,
                    [self.width - px(84), middle - px(11), px(68), px(22)],
                    c.muted,
                    11,
                    true,
                );
            }
            if row.checked {
                canvas.glyph(12, self.width - px(26) - 9, middle - 9, c.accent, fill);
            }
        }
    }

    fn next(&mut self, d: i32) {
        let count = self.rows.len() as i32;
        if count == 0 {
            return;
        }
        let start = self
            .active
            .map(|i| i as i32)
            .unwrap_or(if d > 0 { -1 } else { 0 });
        self.active = (1..=count)
            .map(|i| (start + i * d).rem_euclid(count) as usize)
            .find(|&i| self.rows[i].id != 0 && !self.rows[i].disabled);
    }
}

unsafe extern "system" fn proc(h: HWND, m: u32, w: usize, l: isize) -> isize {
    unsafe {
        match m {
            WM_ERASEBKGND => return 1,
            WM_PAINT => {
                let mut ps = PAINTSTRUCT::default();
                let dc = BeginPaint(h, &mut ps);
                OPEN.with_borrow(|menu| {
                    if let Some(menu) = menu {
                        if let Some(buf) = BackBuffer::new(dc, 0, 0, menu.width, menu.height) {
                            menu.draw(Canvas(buf.dc()));
                        } else {
                            menu.draw(Canvas(dc));
                        }
                    }
                });
                EndPaint(h, &ps);
                return 0;
            }
            WM_ACTIVATE if w & 65535 == 0 => {
                PostMessageW(h, WM_CLOSE, 0, 0);
                return 0;
            }
            WM_CLOSE => {
                DestroyWindow(h);
                return 0;
            }
            WM_MOUSEHWHEEL => return 0,
            WM_KEYDOWN | WM_MOUSEMOVE | WM_LBUTTONUP | WM_MOUSEWHEEL => {
                let mut choose = None;
                let mut close = false;
                let mut redraw = false;
                OPEN.with_borrow_mut(|menu| {
                    let Some(menu) = menu else { return };
                    let before = menu.active;
                    if m == WM_MOUSEMOVE || m == WM_LBUTTONUP {
                        let y = (l >> 16) as i16 as i32;
                        menu.active = menu
                            .rows
                            .iter()
                            .position(|r| r.id != 0 && !r.disabled && y >= r.top && y < r.bottom)
                    } else if m == WM_MOUSEWHEEL {
                        menu.next(if ((w >> 16) as i16) < 0 { 1 } else { -1 })
                    } else {
                        match w as u16 {
                            VK_ESCAPE => close = true,
                            VK_DOWN | VK_TAB => menu.next(1),
                            VK_UP => menu.next(-1),
                            _ => {}
                        }
                    }
                    if (m == WM_LBUTTONUP
                        || m == WM_KEYDOWN && matches!(w as u16, VK_RETURN | VK_SPACE))
                        && let Some(i) = menu.active
                    {
                        choose = Some((menu.owner, menu.rows[i].id));
                        close = true
                    }
                    redraw = before != menu.active;
                });
                if close {
                    DestroyWindow(h);
                    if let Some((owner, id)) = choose {
                        if IsWindowVisible(owner) != 0 {
                            SetForegroundWindow(owner);
                        }
                        PostMessageW(owner, ui::EVENT, id, 0);
                    }
                } else if redraw {
                    InvalidateRect(h, null(), 0);
                }
                return 0;
            }
            _ => {}
        }
        DefWindowProcW(h, m, w, l)
    }
}

pub fn show_custom(
    owner: HWND,
    anchor_id: i32,
    heading: &str,
    items: Vec<(usize, usize, String, bool, bool)>,
) {
    unsafe {
        let class = w!("QuickKeysFlyout");
        let instance = windows_sys::Win32::System::LibraryLoader::GetModuleHandleW(null());
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: class,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            style: CS_DROPSHADOW,
            ..Default::default()
        });
        let mut pt = POINT::default();
        let mut above;
        if anchor_id == 19 {
            GetCursorPos(&mut pt);
            above = pt.y;
        } else {
            let mut a = RECT::default();
            GetWindowRect(GetDlgItem(owner, anchor_id), &mut a);
            pt.x = a.left;
            pt.y = a.bottom + 6;
            above = a.top - 6;
        }
        let mut mon = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mut mon);
        let work = mon.rcWork;
        let width = px(if anchor_id == 51 { 306 } else { 276 }).min(work.right - work.left);
        let mut y = px(38);
        let count = items.iter().filter(|e| e.0 != 0).count().max(1) as i32;
        let step = px(37).min(((work.bottom - work.top - px(80)) / count).max(px(28)));
        let mut rows = Vec::with_capacity(items.len());
        for (id, icon, text, checked, disabled) in items {
            let top = y;
            y += if id == 0 { px(10) } else { step };
            rows.push(Row {
                id,
                icon,
                text,
                top,
                bottom: y,
                checked,
                disabled,
            });
        }
        let height = y + px(10);
        let x = pt.x.clamp(work.left, (work.right - width).max(work.left));
        above -= height;
        let top = if pt.y + height <= work.bottom {
            pt.y
        } else {
            above.max(work.top)
        };
        OPEN.set(Some(Menu {
            owner,
            heading: heading.to_owned(),
            rows,
            active: None,
            width,
            height,
        }));
        let h = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            class,
            w!("QuickKeys Menu"),
            WS_POPUP,
            x,
            top,
            width,
            height,
            owner,
            null_mut(),
            instance,
            null(),
        );
        if h.is_null() {
            return;
        }
        style_popup(h);
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
        SetFocus(h);
    }
}

pub fn show(owner: HWND, kind: i32, selected: usize, has_item: bool) {
    let tray_heading = format!("QuickKeys v{}", updater::VERSION);
    let heading: &str = match kind {
        41 => crate::lang::tr("编辑工具"),
        45 => crate::lang::tr("发送方式"),
        51 => crate::lang::tr("快捷操作"),
        _ => &tray_heading,
    };
    let entries: &[(usize, usize, &str)] = match kind {
        51 => &[
            (1, 9, crate::lang::tr("新建短语\tCtrl+N")),
            (129, 19, crate::lang::tr("发送文件")),
            (2, 10, crate::lang::tr("文件或网址")),
            (12, 12, crate::lang::tr("保存\tCtrl+S")),
            (61, 21, crate::lang::tr("创建副本\tCtrl+D")),
            (62, 0, crate::lang::tr("复制正文")),
            (0, 0, ""),
            (75, 1, crate::lang::tr("上移条目")),
            (76, 1, crate::lang::tr("下移条目")),
            (77, 12, crate::lang::tr("置顶 / 取消置顶")),
            (0, 0, ""),
            (60, 7, crate::lang::tr("查找\tCtrl+F")),
            (65, 13, crate::lang::tr("清空搜索")),
            (0, 0, ""),
            (63, 17, crate::lang::tr("导出短语库")),
            (64, 10, crate::lang::tr("恢复短语库")),
        ],
        41 => &[
            (107, 2, crate::lang::tr("插入日期时间 {datetime}")),
            (108, 3, crate::lang::tr("插入星期 {weekday}")),
            (101, 9, crate::lang::tr("插入换行")),
            (102, 8, crate::lang::tr("插入制表符")),
            (103, 10, crate::lang::tr("插入文本文件")),
            (0, 0, ""),
            (104, 21, crate::lang::tr("复制正文")),
            (105, 15, crate::lang::tr("全选正文")),
            (106, 1, crate::lang::tr("撤销输入")),
        ],
        45 => &[
            (111, 8, crate::lang::tr("键盘输入")),
            (112, 21, crate::lang::tr("剪贴板粘贴")),
            (113, 1, crate::lang::tr("原样键入")),
            (114, 17, crate::lang::tr("原样粘贴")),
        ],
        _ => &[
            (18, 15, crate::lang::tr("打开 QuickKeys")),
            (
                16,
                16,
                if selected == 1 {
                    crate::lang::tr("暂停全部快捷键")
                } else {
                    crate::lang::tr("启用全部快捷键")
                },
            ),
            (121, 3, crate::lang::tr("暂停 5 分钟")),
            (122, 3, crate::lang::tr("暂停 15 分钟")),
            (124, 7, crate::lang::tr("检查更新")),
            (0, 0, ""),
            (14, 16, crate::lang::tr("退出 QuickKeys")),
        ],
    };
    let items = entries
        .iter()
        .map(|&(id, icon, text)| {
            let disabled = matches!(id, 61 | 75 | 76 | 77) && !has_item;
            let checked = kind == 45 && id == selected;
            (id, icon, text.to_owned(), checked, disabled)
        })
        .collect();
    show_custom(owner, kind, heading, items);
}
