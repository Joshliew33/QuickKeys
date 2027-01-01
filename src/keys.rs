pub const DEFAULT: u16 = 0x320;

pub fn valid(k: u16) -> bool {
    let m = k >> 8;
    let v = k as u8;
    m <= 15
        && ((112..=122).contains(&v)
            || (m != 0
                && ((v.is_ascii_digit() || v.is_ascii_uppercase())
                    || v == 32
                    || (96..=105).contains(&v)
                    || (124..=135).contains(&v))))
}

#[cfg(any(windows, test))]
pub fn modifier_prefix(mods: u16) -> String {
    let mut out = String::new();
    for (mask, name) in [(2, "Ctrl+"), (1, "Alt+"), (4, "Shift+"), (8, "Win+")] {
        if mods & mask != 0 {
            out.push_str(name);
        }
    }
    out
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
        96..=105 => out.push_str(&format!("Num{}", v - 96)),
        112..=135 => out.push_str(&format!("F{}", v - 111)),
        _ => out.push(v as char),
    }
    out
}

pub fn settings_ext(data: &str) -> (bool, u16, Option<u16>) {
    data.lines()
        .find_map(|l| {
            let rest = l.strip_prefix("# prefs ")?;
            let mut parts = rest.split_whitespace();
            let state = parts.next()?.parse().ok()?;
            let launcher = decode(parts.next()?)?;
            let pause = match parts.next() {
                Some("-") | None => None,
                Some(raw) => decode(raw),
            };
            Some((state, launcher, pause))
        })
        .unwrap_or((true, DEFAULT, None))
}

#[cfg(test)]
pub fn settings(data: &str) -> (bool, u16) {
    let (on, launcher, _) = settings_ext(data);
    (on, launcher)
}

#[cfg(any(windows, test))]
pub fn update_ext(data: &str, on: bool, launcher: u16, pause: Option<u16>) -> String {
    let lines = data
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.starts_with("# prefs "))
        .collect::<Vec<_>>();
    let header = match pause {
        Some(p) => format!("# prefs {on} @{launcher} @{p}"),
        None => format!("# prefs {on} @{launcher}"),
    };
    if lines.is_empty() {
        format!("{header}\r\n")
    } else {
        format!("{header}\r\n{}\r\n", lines.join("\r\n"))
    }
}

#[cfg(test)]
pub fn update(data: &str, on: bool, key: u16) -> String {
    update_ext(data, on, key, None)
}

#[cfg(any(windows, test))]
pub fn excludes(data: &str) -> Vec<String> {
    data.lines()
        .find_map(|l| l.strip_prefix("# exclude "))
        .map(|s| {
            s.split([',', ';'])
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(|v| v.to_ascii_lowercase())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(any(windows, test))]
pub fn update_excludes(data: &str, raw: &str) -> String {
    let cleaned: Vec<String> = raw
        .split([',', ';', '\n', '\r'])
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(|v| v.to_ascii_lowercase())
        .collect();
    let lines = data
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.starts_with("# exclude "))
        .collect::<Vec<_>>();
    if cleaned.is_empty() {
        if lines.is_empty() {
            String::new()
        } else {
            format!("{}\r\n", lines.join("\r\n"))
        }
    } else {
        let header = format!("# exclude {}", cleaned.join(","));
        if lines.is_empty() {
            format!("{header}\r\n")
        } else {
            format!("{header}\r\n{}\r\n", lines.join("\r\n"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy() {
        assert_eq!(label(decode("a").unwrap()), "Ctrl+Alt+A");
        assert_eq!(settings(""), (true, DEFAULT));
        assert_eq!(settings_ext(""), (true, DEFAULT, None));
    }

    #[test]
    fn combo() {
        assert_eq!(label(0x64b), "Ctrl+Shift+K");
        assert_eq!(label(0x70), "F1");
        assert!(!valid(65));
        assert!(!valid(0x37b));
        assert!(valid(0x820));
        assert!(valid(0x361));
        assert!(!valid(0x61));
        assert_eq!(label(0x361), "Ctrl+Alt+Num1");
        assert_eq!(modifier_prefix(0), "");
        assert_eq!(modifier_prefix(3), "Ctrl+Alt+");
    }

    #[test]
    fn prefs() {
        let s = update(&update("1|abc|text|abc", true, DEFAULT), false, 0x64b);
        assert_eq!(settings(&s), (false, 0x64b));
        assert_eq!(s.matches("# prefs").count(), 1);
        let s2 = update_ext(&s, true, DEFAULT, Some(0x650));
        assert_eq!(settings_ext(&s2), (true, DEFAULT, Some(0x650)));
        assert_eq!(s2.matches("# prefs").count(), 1);
    }

    #[test]
    fn exclude_roundtrip() {
        let s = update_excludes("1|abc|text|abc", "KeePass.exe, 1password.exe ; ");
        assert_eq!(excludes(&s), vec!["keepass.exe", "1password.exe"]);
        let cleared = update_excludes(&s, "   ");
        assert!(excludes(&cleared).is_empty());
    }
}
