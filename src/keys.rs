pub const DEFAULT: u16 = 0x320;
pub fn valid(k: u16) -> bool {
    let m = k >> 8;
    let v = k as u8;
    m <= 15
        && ((112..=122).contains(&v)
            || (m != 0
                && ((v.is_ascii_digit() || v.is_ascii_uppercase())
                    || v == 32
                    || (124..=135).contains(&v))))
}
pub fn decode(s: &str) -> Option<u16> {
    let k = match s.as_bytes() {
        [c] if c.is_ascii_alphanumeric() => 0x300 | c.to_ascii_uppercase() as u16,
        _ => s.strip_prefix('@')?.parse().ok()?,
    };
    valid(k).then_some(k)
}
pub fn label(k: u16) -> String {
    let mut out = String::new();
    for (mask, name) in [(2, "Ctrl+"), (1, "Alt+"), (4, "Shift+"), (8, "Win+")] {
        if k >> 8 & mask != 0 {
            out.push_str(name)
        }
    }
    let v = k as u8;
    match v {
        32 => out.push_str(crate::lang::tr("空格")),
        112..=135 => out.push_str(&format!("F{}", v - 111)),
        _ => out.push(v as char),
    }
    out
}
pub fn settings(data: &str) -> (bool, u16) {
    data.lines()
        .find_map(|l| {
            let (state, key) = l.strip_prefix("# prefs ")?.split_once(' ')?;
            Some((state.parse().ok()?, decode(key)?))
        })
        .unwrap_or((true, DEFAULT))
}
#[cfg(any(windows, test))]
pub fn update(data: &str, on: bool, key: u16) -> String {
    let lines = data
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.starts_with("# prefs "))
        .collect::<Vec<_>>();
    format!("# prefs {on} @{key}\r\n{}\r\n", lines.join("\r\n"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy() {
        assert_eq!(label(decode("a").unwrap()), "Ctrl+Alt+A");
        assert_eq!(settings(""), (true, DEFAULT))
    }
    #[test]
    fn combo() {
        assert_eq!(label(0x64b), "Ctrl+Shift+K");
        assert_eq!(label(0x70), "F1");
        assert!(!valid(65));
        assert!(!valid(0x37b));
        assert!(valid(0x820))
    }
    #[test]
    fn prefs() {
        let s = update(&update("1|abc|text|abc", true, DEFAULT), false, 0x64b);
        assert_eq!(settings(&s), (false, 0x64b));
        assert_eq!(s.matches("# prefs").count(), 1);
    }
}
