#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub flags: u8,
    pub string: String,
    pub window: String,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            flags: 1,
            string: String::new(),
            window: String::new(),
        }
    }
}
impl Options {
    pub fn read(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::default());
        }
        let mut it = s.splitn(3, ':');
        let flags = it.next()?.parse().ok()?;
        let string = it
            .next()?
            .replace("%3A", ":")
            .replace("%7C", "|")
            .replace("%25", "%");
        let window = it.next()?.replace("%7C", "|").replace("%25", "%");
        if string.len() > 64
            || !string.bytes().all(|c| c.is_ascii_graphic())
            || window.contains('\0')
        {
            return None;
        }
        Some(Self {
            flags,
            string,
            window,
        })
    }
    #[cfg(any(windows, test))]
    pub fn store(&self) -> String {
        format!(
            "{}:{}:{}",
            self.flags,
            self.string
                .replace('%', "%25")
                .replace('|', "%7C")
                .replace(':', "%3A"),
            self.window.replace('%', "%25").replace('|', "%7C")
        )
    }
    #[cfg(any(windows, test))]
    pub fn matches(&self, title: &str) -> bool {
        self.window.is_empty() || title.to_lowercase().contains(&self.window.to_lowercase())
    }
}
#[cfg(any(windows, test))]
#[derive(Default)]
pub struct Matcher {
    active: u128,
}
#[cfg(any(windows, test))]
impl Matcher {
    // Each bit represents a matched prefix length. No typed text is stored.
    pub fn feed(&mut self, o: &Options, c: u8, boundary: bool) -> Option<(usize, bool)> {
        let n = o.string.len();
        if n == 0 {
            return None;
        }
        let immediate = o.flags & 1 != 0;
        let end =
            !immediate && self.active & (1 << n) != 0 && !c.is_ascii_alphanumeric() && c != b'_';
        let mut mask = self.active | u128::from(boundary || o.flags & 16 != 0);
        self.active = 0;
        while mask != 0 {
            let i = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            if let Some(&b) = o.string.as_bytes().get(i)
                && (b == c || o.flags & 2 == 0 && b.eq_ignore_ascii_case(&c))
            {
                self.active |= 1 << (i + 1)
            }
        }
        if end || immediate && self.active & (1 << n) != 0 {
            self.active = 0;
            Some((
                if o.flags & 64 != 0 { 0 } else { n },
                end && o.flags & 8 == 0,
            ))
        } else {
            None
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(f: u8, s: &str) -> Option<(usize, bool)> {
        let o = Options {
            flags: f,
            string: "ab".into(),
            window: "Note".into(),
        };
        let mut m = Matcher::default();
        let mut b = true;
        for c in s.bytes() {
            let hit = m.feed(&o, c, b);
            b = !c.is_ascii_alphanumeric();
            if hit.is_some() {
                return hit;
            }
        }
        None
    }
    #[test]
    fn boundary() {
        assert_eq!(run(1, "xAB"), None);
        assert_eq!(run(17, "xAB"), Some((2, false)));
        assert_eq!(run(3, "AB"), None)
    }
    #[test]
    fn ending() {
        assert_eq!(run(0, "ab"), None);
        assert_eq!(run(0, "ab "), Some((2, true)));
        assert_eq!(run(72, "ab."), Some((0, false)))
    }
    #[test]
    fn format() {
        let o = Options {
            flags: 255,
            string: "==:|%".into(),
            window: "a|b:c".into(),
        };
        assert_eq!(Options::read(&o.store()), Some(o.clone()));
        assert!(o.matches("A|B:C - test"));
        assert!(!o.matches("other"))
    }
}
