pub const MIN: [i32; 2] = [420, 300];
pub type Box4 = [i32; 4];

#[derive(Default, Clone, Copy)]
pub struct View {
    pub settings: bool,
    pub preview: bool,
    pub library: bool,
    pub file: bool,
    pub empty: bool,
    pub fold: bool,
}

pub struct Scene {
    pub nodes: Vec<(i32, Box4)>,
    pub labels: Vec<(&'static str, Box4, i32)>,
    pub cards: Vec<Box4>,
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
        self.put(id, x + 11, y + 7, w - 22, 26)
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
                self.put(id, x + col * step, 108 + row * 94, step - 10, 84);
            }
            y = 308;
        } else {
            let step = (w + 10) / 4;
            for (i, id) in theme_ids.into_iter().enumerate() {
                self.put(id, x + step * i as i32, 108, step - 10, 104);
            }
            y = 232;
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

        self.text(crate::lang::tr("窗口与系统"), x, y, w, 17);
        y += 34;
        let toggles = [52, 53, 54, 55, 56, 58, 66, 67, 68, 57];
        let cols = if small { 1 } else { 2 };
        let rows = toggles.len() as i32 / cols;
        self.cards.push([x, y, w, rows * 44 + 16]);
        for (i, id) in toggles.into_iter().enumerate() {
            let i = i as i32;
            let col = (w - 20) / cols;
            self.put(
                id,
                x + 10 + (i % cols) * col,
                y + 8 + i / cols * 44,
                col - 4,
                38,
            );
        }
        y += rows * 44 + 34;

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
            self.put(74, x + 18 + fw, y + 132, 78, 40);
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
            self.put(74, x + 20 + fw, y + 96, 94, 40);
        }
        y += sec_h + 22;

        self.text(crate::lang::tr("关于与更新"), x, y, w, 17);
        y += 34;
        let about_h = if small { 122 } else { 80 };
        self.cards.push([x, y, w, about_h]);
        if small {
            self.put(25, x + 14, y + 14, w - 28, 36);
            let bw = (w - 36) / 2;
            self.put(48, x + 14, y + 66, bw, 38);
            self.put(49, x + 22 + bw, y + 66, bw, 38);
        } else {
            self.put(25, x + 16, y + 22, w - 278, 36);
            self.put(48, x + w - 252, y + 21, 114, 38);
            self.put(49, x + w - 130, y + 21, 114, 38);
        }
        self.height = y + about_h + 28;
    }

    fn library(&mut self, w: i32, h: i32, single: bool, empty: bool) {
        self.rail = w;
        let y = if single { 60 } else { 102 };
        if single {
            self.text(crate::lang::tr("短语库"), 18, 15, w - 120, 21);
            self.put(89, w - 106, 11, 90, 36);
        }
        self.put(3, 46, y + 7, w - 118, 26);
        let a = (w - 40) / 2;
        self.put(1, 16, y + 50, a, 38);
        self.put(2, 24 + a, y + 50, a, 38);
        let step = (w - 28) / 4;
        for i in 0..4 {
            self.put(70 + i, 16 + step * i, y + 96, step - 4, 34);
        }
        let end = (h - 60).max(y + 244);
        self.put(
            if empty { 96 } else { 4 },
            14,
            y + 138,
            w - 28,
            end - y - 148,
        );
        let bstep = (w - 20) / 4;
        for (i, id) in [50, 51, 13, 14].into_iter().enumerate() {
            self.put(id, 10 + i as i32 * bstep, end + 8, bstep - 2, 38);
        }
        self.height = end + 60;
    }

    fn editor(&mut self, width: i32, height: i32, v: View) {
        let single = self.rail == 0;
        let pad = if width - self.rail < 540 { 14 } else { 26 };
        let x = self.rail + pad;
        let w = width - x - pad;
        let small = w < 530;
        let mut y = 16;
        if single {
            self.put(88, x, y, 88, 36);
            self.put(50, x + w - 70, y, 70, 36);
            self.put(51, x + w - 146, y, 72, 36);
            y += 48;
        }
        let (status_w, pin_w) = if w < 360 { (96, 62) } else { (114, 74) };
        let title_w = (w - status_w - pin_w - 16).clamp(48, 128);
        self.put(99, x, y, title_w, 36);
        self.put(16, x + w - status_w, y, status_w, 36);
        self.put(17, x + w - status_w - pin_w - 8, y, pin_w, 36);
        if !small {
            let search_w = (w - title_w - status_w - pin_w - 24).min(214);
            if search_w >= 120 {
                self.put(
                    15,
                    x + w - status_w - pin_w - 16 - search_w,
                    y,
                    search_w,
                    36,
                );
            }
        }
        y += 50;

        let split = if small { w / 2 } else { w - 224 };
        self.text(crate::lang::tr("描述"), x, y, split - 10, 14);
        self.text(crate::lang::tr("快捷键"), x + split, y, w - split, 14);
        self.field(5, x, y + 28, split - 12);
        self.put(6, x + split, y + 28, w - split, 40);
        y += 82;

        let cols = if w >= 520 {
            5
        } else if w >= 360 {
            3
        } else {
            2
        };
        let opt_rows = if v.fold { 0 } else { (10 + cols - 1) / cols };
        let option_h = opt_rows * 34;
        let foot = if small { 120 } else { 76 };
        let toolbar = if small && !v.file { 80 } else { 42 };
        let trigger_h = if small { 150 } else { 78 };
        let edit_h = (height - y - toolbar - trigger_h - 54 - option_h - foot).max(108);
        self.put(7, x + 14, y + 12, w - 28, edit_h - 20);
        y += edit_h;

        if v.file {
            self.put(10, x + 10, y, w - 20, 36);
        } else {
            let tools = [8, 9, 46, 47, 45, 40, 41];
            for (i, id) in tools.into_iter().enumerate() {
                let i = i as i32;
                let (n, index, row) = if !small {
                    (7, i, 0)
                } else if i < 4 {
                    (4, i, 0)
                } else {
                    (3, i - 4, 1)
                };
                let step = (w - 16) / n;
                self.put(id, x + 8 + step * index, y + row * 39, step - 3, 35);
            }
        }
        y += toolbar + 12;

        if small {
            let split = w * 2 / 5;
            self.text(crate::lang::tr("触发串"), x, y, split - 8, 14);
            self.text(crate::lang::tr("分组（可选）"), x + split, y, w - split, 14);
            self.field(21, x, y + 25, split - 12);
            self.field(23, x + split, y + 25, w - split);
            y += 72;
            self.text(crate::lang::tr("窗口 / exe:进程 · !排除"), x, y, w, 14);
            self.field(22, x, y + 25, w);
            y += 74;
        } else {
            let c1 = (w * 24) / 100;
            let c3 = (w * 24) / 100;
            let c2 = w - c1 - c3;
            self.text(crate::lang::tr("触发串"), x, y, c1 - 10, 14);
            self.text(
                crate::lang::tr("窗口 / exe:进程 · !排除"),
                x + c1,
                y,
                c2 - 10,
                14,
            );
            self.text(crate::lang::tr("分组（可选）"), x + c1 + c2, y, c3, 14);
            self.field(21, x, y + 25, c1 - 10);
            self.field(22, x + c1, y + 25, c2 - 10);
            self.field(23, x + c1 + c2, y + 25, c3);
            y += 76;
        }

        self.put(44, x, y, 120, 34);
        self.put(20, x + w - 112, y, 112, 34);
        y += 40;
        if !v.fold {
            let step = w / cols;
            for i in 0..10 {
                self.put(
                    30 + i,
                    x + (i % cols) * step,
                    y + i / cols * 34,
                    step - 2,
                    32,
                );
            }
        }
        y += option_h + 10;

        let available = if small { w } else { w - 318 };
        self.put(97, x, y + 5, available, 22);
        self.put(98, x, y + 28, available, 42);
        let top = y + if small { 72 } else { 12 };
        let step = if small { w / 3 } else { 103 };
        for (i, id) in [11, 42, 12].into_iter().enumerate() {
            self.put(id, x + w - (3 - i as i32) * step, top, step - 4, 40);
        }
        self.height = self.height.max(y + foot);
    }
}

pub fn scene(width: i32, height: i32, v: View) -> Scene {
    let mut s = Scene {
        nodes: vec![],
        labels: vec![],
        cards: vec![],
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
            for id in [79, 80, 81, 82, 83, 84, 85, 86, 87, 69, 24, 74, 25, 48, 49] {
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
                for n in 0..64 {
                    let s = scene(
                        w,
                        h,
                        View {
                            settings: n & 1 != 0,
                            preview: n & 32 != 0,
                            library: n & 2 != 0,
                            empty: n & 4 != 0,
                            file: n & 8 != 0,
                            fold: n & 16 != 0,
                        },
                    );
                    for &(id, [x, y, a, b]) in &s.nodes {
                        assert!(
                            x >= 0 && y >= 0 && x + a <= w && y + b <= s.height && a > 0 && b > 0,
                            "{id} at {w}x{h}: [{x},{y},{a},{b}] height={}",
                            s.height
                        );
                        for &(other, [u, t, c, d]) in &s.nodes {
                            if id != other {
                                assert!(
                                    x + a <= u || u + c <= x || y + b <= t || t + d <= y,
                                    "{id} overlaps {other} at {w}x{h}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
