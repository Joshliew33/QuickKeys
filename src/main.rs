#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
mod keys;
mod lang;
#[cfg(any(windows, test))]
mod layout;
mod trigger;
#[derive(Debug, PartialEq)]
enum Action {
    Text(String),
    Open(String),
}
#[derive(Debug)]
struct Rule {
    opts: trigger::Options,
    key: Option<u16>,
    enabled: bool,
    name: String,
    action: Action,
}
fn parse(input: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    let mut used = std::collections::HashSet::from([keys::settings(input).1]);
    for (i, line) in input.trim_start_matches('\u{feff}').lines().enumerate() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let error = || match crate::lang::index() {
            1 => format!("請檢查第 {} 行的格式、內容或重複快捷鍵", i + 1),
            2 => format!(
                "Check line {} for invalid data or duplicate hotkeys.",
                i + 1
            ),
            _ => format!("请检查第 {} 行的格式、内容或重复快捷键", i + 1),
        };
        let mut fields = line.splitn(4, '|');
        let mut next = || {
            fields
                .next()
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .ok_or_else(error)
        };
        let token = next()?;
        let enabled = !token.starts_with('!');
        let raw = token.strip_prefix('!').unwrap_or(token);
        let key = if raw == "-" {
            None
        } else {
            let k = keys::decode(raw).ok_or_else(error)?;
            if !used.insert(k) {
                return Err(error());
            }
            Some(k)
        };
        let name = next()?.to_owned();
        if name.contains('\0') {
            return Err(error());
        }
        let kind = next()?;
        let (kind, spec) = kind.split_once(':').unwrap_or((kind, ""));
        let opts = trigger::Options::read(spec).ok_or_else(error)?;
        let value = fields
            .next()
            .filter(|v| !v.trim().is_empty() && !v.contains('\0'))
            .ok_or_else(error)?;
        let action = match kind {
            "phrase" => Action::Text(value.replace("%0A", "\n").replace("%25", "%")),
            "text" => Action::Text(value.replace("\\n", "\n")),
            "open" => Action::Open(value.trim().into()),
            _ => return Err(error()),
        };
        rules.push(Rule {
            opts,
            enabled,
            key,
            name,
            action,
        });
    }
    if rules.is_empty() && !input.contains("# QuickKeys") {
        return Err(crate::lang::tr("没有可用规则").into());
    }
    Ok(rules)
}
fn search(rules: &[Rule], q: &str) -> Vec<usize> {
    let q = q.trim().to_lowercase();
    rules
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            r.name.to_lowercase().contains(&q)
                || matches!(&r.action,Action::Text(body) if body.to_lowercase().contains(&q))
        })
        .map(|(i, _)| i)
        .collect()
}
fn expand(text: &str, date: &str, time: &str) -> String {
    text.replace("{date}", date).replace("{time}", time)
}
#[cfg(any(windows, test))]
fn encode(body: &str) -> String {
    body.replace('%', "%25").replace('\n', "%0A")
}
fn report(s: &str) {
    #[cfg(windows)]
    desktop::ui::alert(std::ptr::null_mut(), s);
    #[cfg(not(windows))]
    eprintln!("{s}");
}
#[cfg(windows)]
fn portable() -> Result<std::path::PathBuf, String> {
    use std::fs;
    use windows_sys::{Win32::UI::WindowsAndMessaging::*, core::w};
    let dir = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("Data");
    let error = |e: std::io::Error| match crate::lang::index() {
        1 => format!("無法讀寫便攜數據，請解壓到可寫目錄。{e}"),
        2 => format!("Cannot access data. Extract to a writable folder. {e}"),
        _ => format!("无法读写便携数据，请解压到可写目录。{e}"),
    };
    fs::create_dir_all(dir.join("Backups")).map_err(error)?;
    let path = dir.join("library.dat");
    if !path.try_exists().map_err(error)? {
        let mut data = include_str!("../rules.txt").to_owned();
        if let Some(root) = std::env::var_os("LOCALAPPDATA") {
            let old = std::path::PathBuf::from(root).join("QuickKeys/library.dat");
            if old.is_file() {
                let answer = unsafe {
                    MessageBoxW(
                        std::ptr::null_mut(),
                        w!(
                            "检测到旧版 QuickKeys。将本机短语、快捷键及界面设置复制到便携文件夹吗？原文件将保留。选否使用示例，取消退出。"
                        ),
                        w!("QuickKeys 便携版"),
                        MB_YESNOCANCEL | MB_ICONQUESTION,
                    )
                };
                if answer == IDCANCEL {
                    return Err(String::new());
                }
                if answer == IDYES {
                    data = fs::read_to_string(&old).map_err(error)?;
                    parse(&data)?;
                    let ui = old.with_extension("ui");
                    if ui.is_file() {
                        fs::copy(ui, path.with_extension("ui")).map_err(error)?;
                    }
                }
            }
        }
        fs::write(&path, data).map_err(error)?;
    }
    Ok(path)
}
fn main() {
    #[cfg(windows)]
    let path = match portable() {
        Ok(p) => p,
        Err(e) => {
            if !e.is_empty() {
                report(&e)
            }
            return;
        }
    };
    #[cfg(not(windows))]
    let path = std::env::current_exe().unwrap().with_file_name("rules.txt");
    let data = match std::fs::read_to_string(&path) {
        Ok(v) => v,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => include_str!("../rules.txt").into(),
        Err(e) => {
            report(&e.to_string());
            return;
        }
    };
    let rules = match parse(&data) {
        Ok(r) => r,
        Err(e) => {
            report(&e);
            std::process::exit(1)
        }
    };
    #[cfg(windows)]
    desktop::run(rules, data, path);
    #[cfg(not(windows))]
    for i in search(&rules, &std::env::args().nth(1).unwrap_or_default()) {
        let r = &rules[i];
        if !r.enabled {
            continue;
        }
        println!("触发串 {}", r.opts.string);
        println!(
            "{} {}  {}",
            r.key.map(keys::label).unwrap_or_default(),
            r.name,
            match &r.action {
                Action::Text(t) => expand(t, "{date}", "{time}"),
                Action::Open(p) => p.clone(),
            }
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample() {
        let r = parse(include_str!("../rules.txt")).unwrap();
        assert_eq!(search(&r, "HF"), [0]);
        assert_eq!(search(&r, "您的消息"), [0]);
        assert_eq!(search(&r, "计算器"), [5]);
        assert!(search(&r, "xyz").is_empty())
    }
    #[test]
    fn invalid() {
        for s in [
            "",
            "2|a|text|a\n2|b|open|b",
            "-|a|run|b",
            "xx|a|text|b",
            "-|a|open|",
        ] {
            assert!(parse(s).is_err())
        }
    }
    #[test]
    fn unicode() {
        assert_eq!(
            parse("\u{feff}-|a|text|你好|🌟\\n").unwrap()[0].action,
            Action::Text("你好|🌟\n".into())
        )
    }
    #[test]
    fn template() {
        assert_eq!(
            expand("{date} {time}", "2026-01-02", "09:00"),
            "2026-01-02 09:00"
        )
    }
}

#[cfg(any(windows, test))]
fn change(
    data: &str,
    index: Option<usize>,
    replacement: Option<String>,
) -> Result<(String, Vec<Rule>), String> {
    let mut lines: Vec<_> = data
        .trim_start_matches('\u{feff}')
        .lines()
        .map(String::from)
        .collect();
    if let Some(i) = index {
        let pos = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
            .nth(i)
            .ok_or(crate::lang::tr("规则已变化"))?
            .0;
        if let Some(line) = replacement {
            lines[pos] = line
        } else {
            lines.remove(pos);
        }
    } else {
        lines.push(replacement.ok_or(crate::lang::tr("请选择要删除的规则"))?)
    }
    if !lines
        .iter()
        .any(|x| !x.trim().is_empty() && !x.trim_start().starts_with('#'))
    {
        lines.push("# QuickKeys".into())
    }
    let out = lines.join("\r\n") + "\r\n";
    let rules = parse(&out)?;
    Ok((out, rules))
}
#[cfg(test)]
mod edits {
    #[test]
    fn literal() {
        let value = "C:\\new|%0A\n下一行";
        let rules = parse(&format!("-|测试|phrase|{}", encode(value))).unwrap();
        assert_eq!(rules[0].action, Action::Text(value.into()));
    }
    use super::*;
    #[test]
    fn duplicate() {
        assert!(change("a|甲|text|1", None, Some("A|乙|text|2".into())).is_err())
    }
    #[test]
    fn preserve() {
        let (s, r) = change(
            "# 注释\n\n1|甲|text|1",
            Some(0),
            Some("x|乙|open|calc.exe".into()),
        )
        .unwrap();
        assert!(s.starts_with("# 注释\r\n\r\n"));
        assert_eq!(r[0].key, Some(0x358))
    }
    #[test]
    fn delete() {
        let (s, _) = change("1|甲|text|1\n2|乙|text|2", Some(0), None).unwrap();
        assert_eq!(s, "2|乙|text|2\r\n");
        assert!(change(&s, Some(0), None).unwrap().1.is_empty())
    }
}
#[test]
fn disabled_rule() {
    let r = parse("!@1611|Name|text|test").unwrap();
    assert!(!r[0].enabled);
    assert!(parse("@800|a|text|b").is_err());
    assert!(parse("1|a|text|b\n@817|a|text|c").is_err());
}
#[test]
fn example_trigger() {
    let data = "1|旧版|phrase|原文%0A第二行";
    let (saved, _) = change(
        data,
        None,
        Some("@1611|通知|phrase:33:==:|你好🌟%0A第二段".into()),
    )
    .unwrap();
    let data = keys::update(&saved, false, 0x641);
    let r = parse(&data).unwrap();
    assert_eq!(keys::settings(&data), (false, 0x641));
    assert_eq!(r[0].key, Some(0x331));
    assert_eq!(r[0].action, Action::Text("原文\n第二行".into()));
    assert_eq!(r[1].opts.flags, 33);
    assert_eq!(r[1].action, Action::Text("你好🌟\n第二段".into()));
    let mut m = trigger::Matcher::default();
    assert_eq!(m.feed(&r[1].opts, b'=', true), None);
    assert_eq!(m.feed(&r[1].opts, b'=', true), Some((2, false)));
}
