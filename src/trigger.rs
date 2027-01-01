pub const FLAG_IMMEDIATE: u16 = 1 << 0;
pub const FLAG_CASE: u16 = 1 << 1;
pub const FLAG_CONFIRM: u16 = 1 << 2;
pub const FLAG_DROP_END: u16 = 1 << 3;
pub const FLAG_IN_WORD: u16 = 1 << 4;
pub const FLAG_PASTE: u16 = 1 << 5;
pub const FLAG_KEEP_TRIGGER: u16 = 1 << 6;
pub const FLAG_RAW: u16 = 1 << 7;
pub const FLAG_RESTORE_CLIP: u16 = 1 << 8;
pub const FLAG_SHIFT_ENTER: u16 = 1 << 9;
pub const FLAG_PINNED: u16 = 1 << 10;
pub const FLAG_AUTO_ENTER: u16 = 1 << 11;

#[cfg(any(windows, test))]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SendStep {
    File(String),
    Text(String),
}

#[cfg(any(windows, test))]
pub fn looks_like_file_path(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    let unquoted = trimmed
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .map_or(trimmed, str::trim);
    if unquoted.is_empty() || unquoted.contains('"') {
        return None;
    }
    let bytes = unquoted.as_bytes();
    let is_drive = bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/');
    let is_unc = bytes.len() > 4
        && bytes[0] == b'\\'
        && bytes[1] == b'\\'
        && bytes[2] != b'\\'
        && unquoted[2..].contains('\\');
    if !is_drive && !is_unc {
        return None;
    }
    let normalized = unquoted.replace('/', "\\");
    if normalized.ends_with(":\\") {
        return None;
    }
    Some(normalized)
}

#[cfg(any(windows, test))]
pub fn parse_sendfile_steps(body: &str) -> Vec<SendStep> {
    let normalized = body.replace("\r\n", "\n");
    let mut steps = Vec::new();
    let mut text_lines: Vec<&str> = Vec::new();

    let flush_text = |buf: &mut Vec<&str>, out: &mut Vec<SendStep>| {
        while buf.first().is_some_and(|l| l.trim().is_empty()) {
            buf.remove(0);
        }
        while buf.last().is_some_and(|l| l.trim().is_empty()) {
            buf.pop();
        }
        if !buf.is_empty() {
            out.push(SendStep::Text(buf.join("\n")));
            buf.clear();
        }
    };

    for line in normalized.lines() {
        if let Some(path) = looks_like_file_path(line) {
            flush_text(&mut text_lines, &mut steps);
            steps.push(SendStep::File(path));
        } else {
            text_lines.push(line);
        }
    }
    flush_text(&mut text_lines, &mut steps);
    steps
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    pub flags: u16,
    pub string: String,
    pub window: String,
    pub group: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            flags: FLAG_IMMEDIATE,
            string: String::new(),
            window: String::new(),
            group: String::new(),
        }
    }
}

#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conflict {
    Duplicate,
    Shadowed,
}

fn unescape_field(s: &str) -> String {
    s.replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%7C", "|")
        .replace("%25", "%")
}

#[cfg(any(windows, test))]
fn escape_field(s: &str) -> String {
    s.replace('%', "%25")
        .replace('|', "%7C")
        .replace(':', "%3A")
        .replace('/', "%2F")
}

impl Options {
    pub fn read(s: &str) -> Option<Self> {
        if s.is_empty() {
            return Some(Self::default());
        }
        let mut it = s.splitn(3, ':');
        let head = it.next()?;
        let (flags_raw, group) = match head.split_once('/') {
            Some((f, g)) => (f, unescape_field(g)),
            None => (head, String::new()),
        };
        let flags = flags_raw.parse().ok()?;
        let string = unescape_field(it.next()?);
        let window = it.next()?.replace("%7C", "|").replace("%25", "%");
        if string.len() > 64
            || !string.bytes().all(|c| c.is_ascii_graphic())
            || window.contains('\0')
            || group.contains('\0')
        {
            return None;
        }
        Some(Self {
            flags,
            string,
            window,
            group,
        })
    }

    #[cfg(any(windows, test))]
    pub fn store(&self) -> String {
        let head = if self.group.is_empty() {
            format!("{}", self.flags)
        } else {
            format!("{}/{}", self.flags, escape_field(&self.group))
        };
        format!(
            "{}:{}:{}",
            head,
            escape_field(&self.string),
            self.window.replace('%', "%25").replace('|', "%7C")
        )
    }

    #[cfg(test)]
    pub fn matches(&self, title: &str) -> bool {
        self.matches_context(title, "")
    }

    #[cfg(any(windows, test))]
    pub fn matches_context(&self, title: &str, process: &str) -> bool {
        if self.window.trim().is_empty() {
            return true;
        }
        let title_low = title.to_lowercase();
        let proc_low = process.to_ascii_lowercase();
        let proc_stem = proc_low.strip_suffix(".exe").unwrap_or(&proc_low);
        let mut has_positive = false;
        let mut positive_hit = false;
        for raw in self.window.split([',', ';']) {
            let token = raw.trim();
            if token.is_empty() {
                continue;
            }
            let (neg, body) = match token.strip_prefix('!') {
                Some(rest) => (true, rest.trim()),
                None => (false, token),
            };
            if body.is_empty() {
                continue;
            }
            let hit = match_single(body, &title_low, &proc_low, proc_stem);
            if neg {
                if hit {
                    return false;
                }
            } else {
                has_positive = true;
                if hit {
                    positive_hit = true;
                }
            }
        }
        !has_positive || positive_hit
    }
}

#[cfg(any(windows, test))]
fn match_single(pattern: &str, title_low: &str, proc_low: &str, proc_stem: &str) -> bool {
    let low = pattern.to_lowercase();
    if let Some(exe) = low.strip_prefix("exe:") {
        let exe = exe.trim();
        if exe.is_empty() || proc_low.is_empty() {
            return false;
        }
        let stem = exe.strip_suffix(".exe").unwrap_or(exe);
        return proc_low == exe || proc_stem == stem;
    }
    if low.ends_with(".exe") && !proc_low.is_empty() && proc_low == low {
        return true;
    }
    title_low.contains(&low)
}

#[cfg(any(windows, test))]
pub const BUILTIN_SENSITIVE_APPS: &[&str] = &[
    "keepass.exe",
    "keepass2.exe",
    "keepassxc.exe",
    "1password.exe",
    "bitwarden.exe",
    "enpass.exe",
    "roboform.exe",
    "lastpass.exe",
    "dashlane.exe",
    "protonpass.exe",
    "nordpass.exe",
    "keeper.exe",
    "keeperpasswordmanager.exe",
    "credentialuibroker.exe",
    "consent.exe",
    "logonui.exe",
    "lockapp.exe",
];

#[cfg(any(windows, test))]
pub fn is_sensitive_app(process: &str) -> bool {
    let p = process.trim().to_ascii_lowercase();
    !p.is_empty() && BUILTIN_SENSITIVE_APPS.iter().any(|&app| app == p)
}

#[cfg(any(windows, test))]
pub fn is_risky_open_target(target: &str) -> bool {
    if target.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' | '\u{200E}' | '\u{200F}'
            )
    }) {
        return true;
    }
    let s = target.trim().trim_matches(['"', '\'']).trim();
    if s.is_empty() {
        return false;
    }
    if s.starts_with("\\\\") || s.starts_with("//") {
        return true;
    }
    // Environment variable expansion such as %COMSPEC% or %SystemRoot%\...
    if let Some(first_pct) = s.find('%')
        && s[first_pct + 1..].contains('%')
    {
        return true;
    }
    if let Some(colon) = s.find(':') {
        let prefix = &s[..colon];
        let is_drive = colon == 1 && prefix.as_bytes()[0].is_ascii_alphabetic();
        if !is_drive
            && colon >= 2
            && !prefix.contains(['\\', '/'])
            && prefix
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        {
            let scheme = prefix.to_ascii_lowercase();
            return !matches!(scheme.as_str(), "http" | "https" | "mailto");
        }
    }
    // Check both the full path (trimmed of trailing spaces/dots) and the first whitespace token
    // to catch targets with arguments (e.g. "cmd.exe /c ...") or trailing dots ("run.bat.").
    let candidates = [
        s.trim_end_matches([' ', '.']),
        s.split_whitespace()
            .next()
            .unwrap_or(s)
            .trim_matches(['"', '\''])
            .trim_end_matches([' ', '.']),
    ];
    const RISKY_EXTS: &[&str] = &[
        ".exe", ".bat", ".cmd", ".ps1", ".ps2", ".psm1", ".psd1", ".vbs", ".vbe", ".js", ".jse",
        ".wsf", ".wsh", ".hta", ".scr", ".pif", ".com", ".msi", ".msp", ".reg", ".lnk", ".cpl",
        ".msc", ".jar", ".py", ".pyw", ".sh", ".dll", ".ocx", ".inf", ".url", ".scf", ".chm",
        ".iso", ".img", ".vhd", ".vhdx", ".appref-ms", ".application", ".gadget", ".diagcab",
        ".settingcontent-ms", ".library-ms", ".searchconnector-ms", ".website", ".msh", ".msh1",
        ".msh2",
    ];
    const RISKY_BARE_COMMANDS: &[&str] = &[
        "cmd",
        "powershell",
        "pwsh",
        "wscript",
        "cscript",
        "mshta",
        "regedit",
        "rundll32",
        "msiexec",
        "certutil",
        "bitsadmin",
        "schtasks",
        "sc",
        "net",
        "net1",
        "reg",
        "wsl",
        "bash",
        "conhost",
        "taskkill",
        "forfiles",
        "pcalua",
    ];
    for cand in candidates {
        let lower = cand.to_ascii_lowercase();
        if RISKY_EXTS.iter().any(|ext| lower.ends_with(ext)) {
            return true;
        }
        let leaf = lower.rsplit(['\\', '/']).next().unwrap_or(&lower);
        if RISKY_BARE_COMMANDS.contains(&leaf) {
            return true;
        }
    }
    false
}

#[cfg(any(windows, test))]
pub fn is_excluded(process: &str, title: &str, excludes: &[String]) -> bool {
    if excludes.is_empty() {
        return false;
    }
    let title_low = title.to_lowercase();
    let proc_low = process.to_ascii_lowercase();
    let proc_stem = proc_low.strip_suffix(".exe").unwrap_or(&proc_low);
    excludes.iter().any(|item| {
        let pat = item.trim();
        !pat.is_empty() && match_single(pat, &title_low, &proc_low, proc_stem)
    })
}

#[cfg(any(windows, test))]
pub fn conflict_kind(a: &Options, b: &Options) -> Option<Conflict> {
    if a.string.is_empty() || b.string.is_empty() {
        return None;
    }
    let same_scope = a.window.trim().eq_ignore_ascii_case(b.window.trim())
        || a.window.trim().is_empty()
        || b.window.trim().is_empty();
    if !same_scope {
        return None;
    }
    let case_sensitive = a.flags & b.flags & FLAG_CASE != 0;
    let sa = if case_sensitive {
        a.string.clone()
    } else {
        a.string.to_ascii_lowercase()
    };
    let sb = if case_sensitive {
        b.string.clone()
    } else {
        b.string.to_ascii_lowercase()
    };
    if sa == sb && a.window.trim().eq_ignore_ascii_case(b.window.trim()) {
        return Some(Conflict::Duplicate);
    }
    let a_imm = a.flags & FLAG_IMMEDIATE != 0;
    let b_imm = b.flags & FLAG_IMMEDIATE != 0;
    if (a_imm && sb.starts_with(&sa) && sa.len() < sb.len())
        || (b_imm && sa.starts_with(&sb) && sb.len() < sa.len())
    {
        return Some(Conflict::Shadowed);
    }
    None
}

#[cfg(any(windows, test))]
#[derive(Default)]
pub struct Matcher {
    active: u128,
    history: [u128; 16],
    hist_len: usize,
}

#[cfg(any(windows, test))]
impl Matcher {
    fn push_history(&mut self, prev: u128) {
        if self.hist_len < self.history.len() {
            self.history[self.hist_len] = prev;
            self.hist_len += 1;
        } else {
            self.history.copy_within(1.., 0);
            self.history[self.history.len() - 1] = prev;
        }
    }

    // Reverts the prefix bitmask by one keystroke without storing typed characters.
    pub fn backspace(&mut self) {
        if self.hist_len > 0 {
            self.hist_len -= 1;
            self.active = self.history[self.hist_len];
        } else {
            self.active = 0;
        }
    }

    // Each bit represents a matched prefix length. No typed text is stored.
    pub fn feed(&mut self, o: &Options, c: u8, boundary: bool) -> Option<(usize, bool)> {
        let n = o.string.len();
        if n == 0 {
            return None;
        }
        self.push_history(self.active);
        let immediate = o.flags & FLAG_IMMEDIATE != 0;
        let end =
            !immediate && self.active & (1 << n) != 0 && !c.is_ascii_alphanumeric() && c != b'_';
        let mut mask = self.active | u128::from(boundary || o.flags & FLAG_IN_WORD != 0);
        self.active = 0;
        while mask != 0 {
            let i = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            if let Some(&b) = o.string.as_bytes().get(i)
                && (b == c || o.flags & FLAG_CASE == 0 && b.eq_ignore_ascii_case(&c))
            {
                self.active |= 1 << (i + 1)
            }
        }
        if end || immediate && self.active & (1 << n) != 0 {
            self.active = 0;
            self.hist_len = 0;
            Some((
                if o.flags & FLAG_KEEP_TRIGGER != 0 {
                    0
                } else {
                    n
                },
                end && o.flags & FLAG_DROP_END == 0,
            ))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(f: u16, s: &str) -> Option<(usize, bool)> {
        let o = Options {
            flags: f,
            string: "ab".into(),
            window: "Note".into(),
            group: String::new(),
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
        assert_eq!(run(3, "AB"), None);
    }

    #[test]
    fn ending() {
        assert_eq!(run(0, "ab"), None);
        assert_eq!(run(0, "ab "), Some((2, true)));
        assert_eq!(run(72, "ab."), Some((0, false)));
    }

    #[test]
    fn format() {
        let o = Options {
            flags: 255,
            string: "==:|%".into(),
            window: "a|b:c".into(),
            group: String::new(),
        };
        assert_eq!(Options::read(&o.store()), Some(o.clone()));
        assert!(o.matches("A|B:C - test"));
        assert!(!o.matches("other"));

        let grouped = Options {
            flags: FLAG_IMMEDIATE | FLAG_RESTORE_CLIP | FLAG_PINNED,
            string: "sig".into(),
            window: "exe:notepad.exe,!Admin".into(),
            group: "Work:Mail".into(),
        };
        assert_eq!(Options::read(&grouped.store()), Some(grouped.clone()));
        assert!(grouped.matches_context("Untitled - Notepad", "notepad.exe"));
        assert!(!grouped.matches_context("Admin - Notepad", "notepad.exe"));
        assert!(!grouped.matches_context("Untitled", "code.exe"));
    }

    #[test]
    fn exclude_and_conflict() {
        let ex = vec!["keepass.exe".to_string(), "exe:1password".to_string()];
        assert!(is_excluded("KeePass.exe", "Vault", &ex));
        assert!(is_excluded("1password.exe", "Unlock", &ex));
        assert!(!is_excluded("notepad.exe", "Notes", &ex));

        let a = Options {
            flags: FLAG_IMMEDIATE,
            string: "==".into(),
            window: String::new(),
            group: String::new(),
        };
        let b = Options {
            flags: FLAG_IMMEDIATE,
            string: "===".into(),
            window: String::new(),
            group: String::new(),
        };
        assert_eq!(conflict_kind(&a, &b), Some(Conflict::Shadowed));
        assert_eq!(conflict_kind(&a, &a), Some(Conflict::Duplicate));
    }

    #[test]
    fn backspace_recovery() {
        let o = Options {
            flags: FLAG_IMMEDIATE,
            string: "hi".into(),
            window: String::new(),
            group: String::new(),
        };
        let mut m = Matcher::default();
        assert_eq!(m.feed(&o, b'h', true), None);
        assert_eq!(m.feed(&o, b'x', false), None);
        m.backspace();
        assert_eq!(m.feed(&o, b'i', false), Some((2, false)));
    }

    #[test]
    fn sensitive_and_risky_targets() {
        assert!(is_sensitive_app("KeePassXC.exe"));
        assert!(is_sensitive_app("1password.exe"));
        assert!(is_sensitive_app("ProtonPass.exe"));
        assert!(is_sensitive_app("LockApp.exe"));
        assert!(is_sensitive_app("CredentialUIBroker.exe"));
        assert!(!is_sensitive_app("notepad.exe"));

        assert!(!is_risky_open_target("https://example.com/docs"));
        assert!(!is_risky_open_target("mailto:test@example.com"));
        assert!(!is_risky_open_target(r"C:\Users\demo\notes.txt"));
        assert!(!is_risky_open_target(r"C:\Users\demo\report.pdf"));
        assert!(is_risky_open_target(r"\\fileserver\share\run.txt"));
        assert!(is_risky_open_target("ms-msdt:/id PCWDiagnostic"));
        assert!(is_risky_open_target("javascript:alert(1)"));
        assert!(is_risky_open_target(r"C:\Tools\setup.bat"));
        assert!(is_risky_open_target(r"C:\Tools\setup.bat."));
        assert!(is_risky_open_target("calc.exe"));
        assert!(is_risky_open_target("cmd"));
        assert!(is_risky_open_target("powershell"));
        assert!(is_risky_open_target("cmd.exe /c whoami"));
        assert!(is_risky_open_target("%COMSPEC%"));
        assert!(is_risky_open_target(r"C:\Downloads\disk.iso"));
        assert!(is_risky_open_target("invoice\u{202E}gpj.txt"));
        assert!(is_risky_open_target(r#""C:\Scripts\deploy.ps1""#));
    }

    #[test]
    fn sendfile_parsing() {
        let body = "C:\\Users\\Demo\\Documents\\Guide 1.md\r\n\"C:\\Users\\Demo\\Documents\\Guide 2.md\"\r\n请按上面2个文档操作。";
        assert_eq!(
            parse_sendfile_steps(body),
            vec![
                SendStep::File(r"C:\Users\Demo\Documents\Guide 1.md".into()),
                SendStep::File(r"C:\Users\Demo\Documents\Guide 2.md".into()),
                SendStep::Text("请按上面2个文档操作。".into()),
            ]
        );

        let mixed = "请查收：\nD:/Work/a.pdf\n\n第一行\n第二行\n";
        assert_eq!(
            parse_sendfile_steps(mixed),
            vec![
                SendStep::Text("请查收：".into()),
                SendStep::File(r"D:\Work\a.pdf".into()),
                SendStep::Text("第一行\n第二行".into()),
            ]
        );

        assert_eq!(looks_like_file_path("https://example.com/a.pdf"), None);
        assert_eq!(looks_like_file_path(r"C:\"), None);
        assert_eq!(
            looks_like_file_path(r"\\server\share\doc.pdf"),
            Some(r"\\server\share\doc.pdf".into())
        );
    }
}
