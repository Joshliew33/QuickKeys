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
        let w = (width - 32).min(760);
        let x = (width - w) / 2;
        self.put(83, x, 18, 82, 36);
        self.text(crate::lang::tr("偏好设置"), x + 100, 19, w - 100, 22);
        self.text(crate::lang::tr("外观主题"), x, 75, w, 17);
        let step = (w + 10) / 3;
        for i in 0..3 {
            self.put(
                80 + i,
                x + step * i,
                110,
                step - 10,
                if w >= 460 { 110 } else { 84 },
            )
        }
        let mut y = if w >= 460 { 242 } else { 212 };
        let small = w < 470;
        self.text(crate::lang::tr("语言 / Language"), x, y, w, 16);
        for i in 0..3 {
            self.put(91 + i, x + i * step, y + 31, step - 10, 38);
        }
        y += 86;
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
        y += h + 22;
        self.text(crate::lang::tr("窗口与输入"), x, y, w, 17);
        y += 35;
        let cols = if small { 1 } else { 2 };
        let rows = 6 / cols;
        self.cards.push([x, y, w, rows * 46 + 16]);
        for (i, id) in [52, 53, 54, 55, 56, 57].into_iter().enumerate() {
            let i = i as i32;
            let col = (w - 20) / cols;
            self.put(
                id,
                x + 10 + (i % cols) * col,
                y + 8 + i / cols * 46,
                col - 4,
                40,
            );
        }
        y += rows * 46 + 32;
        self.put(15, x, y, w.min(310), 40);
        if !small {
            self.text(
                crate::lang::tr("点击录制搜索快捷键"),
                x + 328,
                y + 9,
                w - 328,
                13,
            );
        }
        self.height = y + 64;
    }
    fn library(&mut self, w: i32, h: i32, single: bool, empty: bool) {
        self.rail = w;
        let y = if single { 62 } else { 100 };
        if single {
            self.text(crate::lang::tr("短语库"), 18, 15, w - 120, 21);
            self.put(89, w - 106, 11, 90, 36);
        }
        self.put(3, 48, y + 7, w - 122, 26);
        let a = (w - 40) / 2;
        self.put(1, 16, y + 52, a, 38);
        self.put(2, 24 + a, y + 52, a, 38);
        let step = (w - 28) / 3;
        for i in 0..3 {
            self.put(70 + i, 16 + step * i, y + 99, step - 4, 36);
        }
        let end = (h - 62).max(y + 248);
        self.put(
            if empty { 96 } else { 4 },
            16,
            y + 143,
            w - 32,
            end - y - 154,
        );
        let step = (w - 20) / 4;
        for (i, id) in [50, 51, 13, 14].into_iter().enumerate() {
            self.put(id, 10 + i as i32 * step, end + 8, step - 2, 38);
        }
        self.height = end + 62;
    }
    fn editor(&mut self, width: i32, height: i32, v: View) {
        let single = self.rail == 0;
        let pad = if width - self.rail < 540 { 14 } else { 28 };
        let x = self.rail + pad;
        let w = width - x - pad;
        let small = w < 520;
        let mut y = 16;
        if single {
            self.put(88, x, y, 90, 36);
            self.put(50, x + w - 70, y, 70, 36);
            self.put(51, x + w - 146, y, 72, 36);
            y += 49;
        }
        self.put(99, x, y, 132, 36);
        self.put(16, x + w - 118, y, 118, 36);
        if !small {
            self.put(15, x + w - 356, y, 226, 36);
        }
        y += 51;
        let split = if small { w / 2 } else { w - 232 };
        self.text(crate::lang::tr("描述"), x, y, split - 10, 14);
        self.text(crate::lang::tr("快捷键"), x + split, y, w - split, 14);
        self.field(5, x, y + 29, split - 12);
        self.put(6, x + split, y + 29, w - split, 40);
        y += 85;
        let cols = if w >= 566 { 4 } else { 2 };
        let option_h = if v.fold { 0 } else { 8 / cols * 40 };
        let foot = if small { 129 } else { 82 };
        let toolbar = if small && !v.file { 80 } else { 42 };
        let edit_h = (height - y - toolbar - 101 - 58 - option_h - foot).max(110);
        self.put(7, x + 14, y + 13, w - 28, edit_h - 22);
        y += edit_h;
        if v.file {
            self.put(10, x + 10, y, w - 20, 36);
        } else {
            for (i, id) in [8, 9, 45, 40, 41].into_iter().enumerate() {
                let i = i as i32;
                let n = if !small {
                    5
                } else if i < 3 {
                    3
                } else {
                    2
                };
                let index = if small && i >= 3 { i - 3 } else { i };
                let step = (w - 16) / n;
                self.put(
                    id,
                    x + 8 + step * index,
                    y + if small && i >= 3 { 39 } else { 0 },
                    step - 3,
                    36,
                );
            }
        }
        y += toolbar + 15;
        let split = if small { w * 2 / 5 } else { w / 3 };
        self.text(crate::lang::tr("触发串"), x, y, split - 8, 14);
        self.text(
            crate::lang::tr("窗口标题 · 留空不限"),
            x + split,
            y,
            w - split,
            14,
        );
        self.field(21, x, y + 28, split - 12);
        self.field(22, x + split, y + 28, w - split);
        y += 86;
        self.put(44, x, y, 124, 38);
        self.put(20, x + w - 115, y, 115, 38);
        y += 46;
        if !v.fold {
            let step = w / cols;
            for i in 0..8 {
                self.put(
                    30 + i,
                    x + (i % cols) * step,
                    y + i / cols * 40,
                    step - 2,
                    38,
                );
            }
        }
        y += option_h + 12;
        let available = if small { w } else { w - 318 };
        self.put(97, x, y + 5, available, 22);
        self.put(98, x, y + 28, available, 44);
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
        s.put(83, x, 14, 74, 36);
        s.text(crate::lang::tr("发送预览"), x + 88, 17, w - 88, 20);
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
        s.library(322, height, false, v.empty);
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
            for id in [80, 81, 82, 83, 84, 85, 86, 87] {
                assert!(prefs.nodes.iter().any(|e| e.0 == id))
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
                            "{id} at {w}x{h}"
                        );
                        for &(other, [u, t, c, d]) in &s.nodes {
                            if id != other {
                                assert!(
                                    x + a <= u || u + c <= x || y + b <= t || t + d <= y,
                                    "{id} overlaps {other} at {w}x{h}"
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}
