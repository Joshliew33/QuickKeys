pub const MIN: [i32; 2] = [420, 300];
pub type Box4 = [i32; 4];

#[derive(Clone, Copy)]
pub struct View {
    pub settings: bool,
    pub preview: bool,
    pub library: bool,
    /// 0 = Text snippet, 1 = Open file/URL, 2 = Send files
    pub mode: u8,
    pub empty: bool,
    pub fold: bool,
}

impl Default for View {
    fn default() -> Self {
        Self {
            settings: false,
            preview: false,
            library: false,
            mode: 0,
            empty: false,
            fold: true,
        }
    }
}

pub struct Scene {
    pub nodes: Vec<(i32, Box4)>,
    pub labels: Vec<(&'static str, Box4, i32)>,
    pub cards: Vec<Box4>,
    pub segmented: Option<Box4>,
    pub footer_y: Option<i32>,
    pub height: i32,
    pub rail: i32,
}

impl Scene {
    fn put(&mut self, id: i32, x: i32, y: i32, w: i32, h: i32) {
        self.nodes.push((id, [x, y, w, h]))
    }

    fn text(&mut self, s: &'static str, x: i32, y: i32, w: i32, size: i32) {
        self.labels.push((s, [x, y, w, size + 10], size))
    }

    fn field(&mut self, id: i32, x: i32, y: i32, w: i32) {
        self.put(id, x + 11, y + 6, w - 22, 24)
    }

    fn settings(&mut self, width: i32) {
        let w = (width - 32).min(780);
        let x = (width - w) / 2;
        self.put(83, x, 18, 86, 36);
        self.text(crate::lang::tr("偏好设置"), x + 102, 19, w - 102, 22);
        self.text(crate::lang::tr("外观主题"), x, 74, w, 17);
        let small = w < 490;
        let theme_ids = [80, 81, 82, 79];
        let mut y;
        if small {
            let step = (w + 10) / 2;
            for (i, id) in theme_ids.into_iter().enumerate() {
                let col = (i % 2) as i32;
                let row = (i / 2) as i32;
                self.put(id, x + col * step, 108 + row * 102, step - 10, 92);
            }
            y = 324;
        } else {
            let step = (w + 10) / 4;
            for (i, id) in theme_ids.into_iter().enumerate() {
                self.put(id, x + step * i as i32, 108, step - 10, 114);
            }
            y = 242;
        }

        self.text(crate::lang::tr("语言 / Language"), x, y, w, 16);
        let lstep = (w + 10) / 3;
        for i in 0..3 {
            self.put(91 + i, x + i * lstep, y + 30, lstep - 10, 38);
        }
        y += 84;

        let h = if small { 126 } else { 84 };
        self.cards.push([x, y, w, h]);
        self.text(crate::lang::tr("全局字号"), x + 16, y + 13, w - 32, 17);
        self.text(
            crate::lang::tr("菜单、列表、标题和正文"),
            x + 16,
            y + 41,
            w - 32,
            13,
        );
        let left = if small { x + 12 } else { x + w - 234 };
        let top = if small { y + 75 } else { y + 23 };
        self.put(84, left, top, 42, 38);
        self.put(85, left + 48, top, 79, 38);
        self.put(86, left + 133, top, 42, 38);
        self.put(87, left + 180, top, 42, 38);
        y += h + 20;

        let cols = if small { 1 } else { 2 };
        let mut add_toggle_group = |title: &'static str, ids: &[i32]| {
            self.text(title, x, y, w, 17);
            y += 32;
            let rows = (ids.len() as i32 + cols - 1) / cols;
            self.cards.push([x, y, w, rows * 44 + 16]);
            let col_w = (w - 20) / cols;
            for (i, &id) in ids.iter().enumerate() {
                let i = i as i32;
                self.put(
                    id,
                    x + 10 + (i % cols) * col_w,
                    y + 8 + i / cols * 44,
                    col_w - 4,
                    38,
                );
            }
            y += rows * 44 + 34;
        };

        add_toggle_group(crate::lang::tr("界面与窗口"), &[52, 66, 55, 54, 53, 57]);
        add_toggle_group(crate::lang::tr("输入与系统"), &[56, 58, 67, 68]);
        add_toggle_group(crate::lang::tr("隐私与安全"), &[78, 119, 128]);

        self.text(crate::lang::tr("全局快捷键与排除应用"), x, y, w, 17);
        y += 34;
        let sec_h = if small { 206 } else { 154 };
        self.cards.push([x, y, w, sec_h]);
        if small {
            self.put(15, x + 12, y + 12, w - 24, 38);
            self.put(69, x + 12, y + 58, w - 24, 38);
            self.text(
                crate::lang::tr("排除应用（进程名逗号分隔）"),
                x + 14,
                y + 106,
                w - 28,
                13,
            );
            let fw = w - 108;
            self.field(24, x + 12, y + 132, fw);
            self.put(74, x + 18 + fw, y + 132, 78, 36);
        } else {
            let half = (w - 36) / 2;
            self.put(15, x + 12, y + 14, half, 38);
            self.put(69, x + 24 + half, y + 14, half, 38);
            self.text(
                crate::lang::tr("排除应用（进程名逗号分隔，如 keepass.exe, 1password.exe）"),
                x + 14,
                y + 66,
                w - 28,
                13,
            );
            let fw = w - 126;
            self.field(24, x + 12, y + 96, fw);
            self.put(74, x + 20 + fw, y + 96, 94, 36);
        }
        y += sec_h + 22;

        self.text(crate::lang::tr("关于与更新"), x, y, w, 17);
        y += 34;
        let about_h = if small { 172 } else { 128 };
        self.cards.push([x, y, w, about_h]);
        if small {
            self.put(25, x + 14, y + 14, w - 28, 36);
            let bw = (w - 36) / 2;
            self.put(48, x + 14, y + 66, bw, 38);
            self.put(49, x + 22 + bw, y + 66, bw, 38);
            self.put(120, x + 14, y + 116, w - 28, 42);
        } else {
            self.put(25, x + 16, y + 22, w - 278, 36);
            self.put(48, x + w - 252, y + 21, 114, 38);
            self.put(49, x + w - 130, y + 21, 114, 38);
            self.put(120, x + 16, y + 74, w - 32, 42);
        }
        self.height = y + about_h + 28;
    }

    fn library(&mut self, w: i32, h: i32, single: bool, empty: bool) {
        self.rail = w;
        let y = if single { 58 } else { 100 };
        if single {
            self.text(crate::lang::tr("短语库"), 18, 15, w - 120, 21);
            self.put(89, w - 106, 11, 90, 36);
        }
        // Compact search bar fused with '+' (new snippet), send-file, and folder (open file/URL) buttons
        self.put(3, 44, y + 7, w - 188, 24);
        self.put(1, w - 130, y + 1, 36, 36);
        self.put(129, w - 90, y + 1, 36, 36);
        self.put(2, w - 50, y + 1, 36, 36);

        // Unified segmented control pill slot
        self.segmented = Some([14, y + 48, w - 28, 38]);
        let inner_w = w - 34;
        let step = inner_w / 4;
        for i in 0..4 {
            self.put(70 + i, 17 + step * i, y + 51, step - 2, 32);
        }

        let end = (h - 58).max(y + 240);
        self.put(
            if empty { 96 } else { 4 },
            14,
            y + 96,
            w - 28,
            end - y - 104,
        );
        let bstep = (w - 20) / 4;
        for (i, id) in [50, 51, 13, 14].into_iter().enumerate() {
            self.put(id, 10 + i as i32 * bstep, end + 10, bstep - 2, 36);
        }
        self.height = end + 58;
    }

    fn editor(&mut self, width: i32, height: i32, v: View) {
        let single = self.rail == 0;
        let pad = if width - self.rail < 540 { 14 } else { 24 };
        let x = self.rail + pad;
        let w = width - x - pad;
        let small = w < 520;
        let mut y = 14;
        if single {
            self.put(88, x, y, 88, 36);
            self.put(50, x + w - 70, y, 70, 36);
            self.put(51, x + w - 146, y, 72, 36);
            y += 46;
        }

        // Clean minimalist top header
        let (status_w, pin_w) = if w < 360 { (96, 62) } else { (114, 76) };
        let title_w = (w - status_w - pin_w - 16).clamp(48, 180);
        self.put(99, x, y, title_w, 34);
        self.put(16, x + w - status_w, y, status_w, 34);
        self.put(17, x + w - status_w - pin_w - 8, y, pin_w, 34);
        y += 44;

        // Precompute Card 2 + sticky footer heights so the editor canvas expands smoothly
        let ix = x + 14;
        let iw = w - 28;
        let opt_ids: &[i32] = if v.mode == 2 {
            if v.fold {
                &[26, 38, 30, 32]
            } else {
                &[26, 38, 30, 31, 32, 33, 34, 36, 37]
            }
        } else if v.fold {
            &[30, 35, 38, 34]
        } else {
            &[30, 31, 32, 33, 34, 35, 36, 37, 38, 39]
        };
        let cols = if v.fold {
            if iw >= 460 { 4 } else { 2 }
        } else if iw >= 500 {
            5
        } else {
            2
        };
        let opt_rows = (opt_ids.len() as i32 + cols - 1) / cols;
        let opt_h = opt_rows * 34;
        let trig_h = if small { 138 } else { 70 };
        let card2_h = 12 + trig_h + 42 + opt_h + 12;
        let toolbar_h = if small && v.mode == 0 { 74 } else { 36 };
        let foot_h = if small { 114 } else { 66 };

        // Card 1: Description + Hotkey + Body Editor + Split Toolbar
        let card1_y = y;
        let split = if small { iw / 2 } else { iw - 240 };
        self.text(crate::lang::tr("描述"), ix, y + 10, split - 10, 13);
        self.text(crate::lang::tr("快捷键"), ix + split, y + 10, iw - split, 13);
        self.field(5, ix, y + 32, split - 12);
        let pick_w = 34;
        let key_w = (iw - split - pick_w - 6).max(52);
        self.put(6, ix + split, y + 32, key_w, 36);
        self.put(27, ix + split + key_w + 6, y + 32, pick_w, 36);
        let body_top = y + 80;
        let edit_h = (height - body_top - toolbar_h - 24 - card2_h - 14 - foot_h).max(114);
        self.put(7, ix + 10, body_top + 8, iw - 20, edit_h - 16);
        let tool_y = body_top + edit_h + 6;
        if v.mode == 1 {
            self.put(10, ix, tool_y, iw, 34);
        } else if v.mode == 2 {
            let preview_w = (iw / 3).clamp(84, 150);
            let add_w = iw - preview_w - 8;
            self.put(10, ix, tool_y, add_w, 34);
            self.put(40, ix + add_w + 8, tool_y, preview_w, 34);
        } else if !small {
            // Split toolbar: 4 variable pills on left, 3 actions on right with clean breathing gap
            let left_total = (iw * 54) / 100;
            let right_total = (iw * 41) / 100;
            let lstep = left_total / 4;
            for (i, id) in [8, 9, 46, 47].into_iter().enumerate() {
                self.put(id, ix + i as i32 * lstep, tool_y, lstep - 4, 34);
            }
            let rstart = ix + iw - right_total;
            let rstep = right_total / 3;
            for (i, id) in [45, 40, 41].into_iter().enumerate() {
                self.put(id, rstart + i as i32 * rstep, tool_y, rstep - 4, 34);
            }
        } else {
            let lstep = iw / 4;
            for (i, id) in [8, 9, 46, 47].into_iter().enumerate() {
                self.put(id, ix + i as i32 * lstep, tool_y, lstep - 3, 33);
            }
            let rstep = iw / 3;
            for (i, id) in [45, 40, 41].into_iter().enumerate() {
                self.put(id, ix + i as i32 * rstep, tool_y + 38, rstep - 3, 33);
            }
        }
        let card1_h = (tool_y - card1_y) + toolbar_h + 12;
        self.cards.push([x, card1_y, w, card1_h]);
        y = card1_y + card1_h + 12;

        // Card 2: Trigger Rules & High-Frequency / Expandable Options
        let card2_y = y;
        let mut cy = card2_y + 12;
        if small {
            let sp = iw * 2 / 5;
            self.text(crate::lang::tr("触发串"), ix, cy, sp - 8, 13);
            self.text(crate::lang::tr("分组（可选）"), ix + sp, cy, iw - sp, 13);
            self.field(21, ix, cy + 22, sp - 10);
            self.field(23, ix + sp, cy + 22, iw - sp);
            cy += 68;
            self.text(crate::lang::tr("窗口 / exe:进程 · !排除"), ix, cy, iw, 13);
            self.field(22, ix, cy + 22, iw);
            cy += 70;
        } else {
            let c1 = (iw * 24) / 100;
            let c3 = (iw * 24) / 100;
            let c2 = iw - c1 - c3;
            self.text(crate::lang::tr("触发串"), ix, cy, c1 - 10, 13);
            self.text(
                crate::lang::tr("窗口 / exe:进程 · !排除"),
                ix + c1,
                cy,
                c2 - 10,
                13,
            );
            self.text(crate::lang::tr("分组（可选）"), ix + c1 + c2, cy, c3, 13);
            self.field(21, ix, cy + 22, c1 - 10);
            self.field(22, ix + c1, cy + 22, c2 - 10);
            self.field(23, ix + c1 + c2, cy + 22, c3);
            cy += 70;
        }

        let fold_w = if iw < 260 { 108 } else { 120 };
        let enable_w = if iw < 260 { 102 } else { 110 };
        self.put(44, ix, cy, fold_w, 34);
        self.put(20, ix + iw - enable_w, cy, enable_w, 34);
        cy += 42;

        let step = iw / cols;
        for (i, &id) in opt_ids.iter().enumerate() {
            let i = i as i32;
            self.put(id, ix + (i % cols) * step, cy + i / cols * 34, step - 2, 32);
        }
        self.cards.push([x, card2_y, w, card2_h]);
        y = card2_y + card2_h + 12;

        // Sticky Action Footer Bar
        let foot_y = y.max(height - foot_h);
        self.footer_y = Some(foot_y);
        let available = if small { w } else { w - 314 };
        self.put(97, x, foot_y + 10, available, 20);
        self.put(98, x, foot_y + 32, available, 26);
        let top = foot_y + if small { 66 } else { 14 };
        let bstep = if small { w / 3 } else { 102 };
        for (i, id) in [11, 42, 12].into_iter().enumerate() {
            self.put(id, x + w - (3 - i as i32) * bstep, top, bstep - 4, 38);
        }
        self.height = self.height.max(foot_y + foot_h);
    }
}

pub fn scene(width: i32, height: i32, v: View) -> Scene {
    let mut s = Scene {
        nodes: vec![],
        labels: vec![],
        cards: vec![],
        segmented: None,
        footer_y: None,
        height: 0,
        rail: 0,
    };
    if v.preview {
        let w = (width - 32).min(820);
        let x = (width - w) / 2;
        s.put(83, x, 14, 82, 36);
        s.text(crate::lang::tr("发送预览"), x + 96, 17, w - 96, 20);
        let bottom = height.max(234) - 64;
        s.cards.push([x, 68, w, bottom - 82]);
        s.put(95, x + 14, 80, w - 28, bottom - 106);
        s.put(90, x + w - 128, bottom, 128, 40);
        s.text(crate::lang::tr("只读"), x, bottom + 8, w - 142, 14);
        s.height = bottom + 64;
    } else if v.settings {
        s.settings(width);
    } else if width < 900 {
        if v.library {
            s.library(width, height, true, v.empty);
        } else {
            s.editor(width, height, v);
        }
    } else {
        s.library(326, height, false, v.empty);
        s.editor(width, height, v);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimum_with_largest_font() {
        let width = (MIN[0] - 20) * 100 / 140;
        let height = MIN[1] * 100 / 140;
        let library = scene(
            width,
            height,
            View {
                library: true,
                ..Default::default()
            },
        );
        let editor = scene(width, height, View::default());
        assert!(library.nodes.iter().any(|e| e.0 == 89));
        assert!(editor.nodes.iter().any(|e| e.0 == 88));
        assert!(editor.nodes.iter().any(|e| e.0 == 12));
        assert!(editor.height > height);
    }

    #[test]
    fn settings_and_preview() {
        for scale in (80..=140).step_by(10) {
            let w = MIN[0] * 100 / scale;
            let h = MIN[1] * 100 / scale;
            let prefs = scene(
                w,
                h,
                View {
                    settings: true,
                    ..Default::default()
                },
            );
            for id in [
                78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 69, 24, 74, 25, 48, 49, 119, 120, 128,
            ] {
                assert!(prefs.nodes.iter().any(|e| e.0 == id));
            }
            let preview = scene(
                w,
                h,
                View {
                    preview: true,
                    ..Default::default()
                },
            );
            assert!(preview.nodes.iter().any(|e| e.0 == 95));
        }
    }

    #[test]
    fn bounds() {
        for w in [
            280, 319, 390, 519, 550, 620, 898, 900, 920, 1000, 1120, 1400,
        ] {
            for h in [215, 340, 575, 752, 920] {
                for mode in 0..=2u8 {
                    for n in 0..32 {
                        let s = scene(
                            w,
                            h,
                            View {
                                settings: n & 1 != 0,
                                preview: n & 16 != 0,
                                library: n & 2 != 0,
                                empty: n & 4 != 0,
                                mode,
                                fold: n & 8 != 0,
                            },
                        );
                        for &(id, [x, y, a, b]) in &s.nodes {
                            assert!(
                                x >= 0 && y >= 0 && x + a <= w && y + b <= s.height && a > 0 && b > 0,
                                "{id} at {w}x{h} (mode={mode}): [{x},{y},{a},{b}] height={}",
                                s.height
                            );
                            for &(other, [u, t, c, d]) in &s.nodes {
                                if id != other {
                                    assert!(
                                        x + a <= u || u + c <= x || y + b <= t || t + d <= y,
                                        "{id} overlaps {other} at {w}x{h} (mode={mode})"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
