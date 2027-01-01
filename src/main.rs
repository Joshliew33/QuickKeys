#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
mod keys;
mod lang;
#[cfg(any(windows, test))]
mod layout;
mod trigger;

#[cfg(any(windows, test))]
use std::collections::HashMap;

#[derive(Debug, PartialEq)]
enum Action {
    Text(String),
    Open(String),
    SendFile(String),
}

#[derive(Debug)]
struct Rule {
    opts: trigger::Options,
    key: Option<u16>,
    enabled: bool,
    name: String,
    action: Action,
}

#[cfg(any(windows, test))]
struct TemplateCtx<'a> {
    year: u16,
    month: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    weekday: u16,
    clipboard: &'a str,
    lang_idx: usize,
}

fn parse(input: &str) -> Result<Vec<Rule>, String> {
    let mut rules = Vec::new();
    let (_, launcher, pause) = keys::settings_ext(input);
    let mut used = std::collections::HashSet::from([launcher]);
    if let Some(p) = pause {
        used.insert(p);
    }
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
            "sendfile" => Action::SendFile(value.replace("%0A", "\n").replace("%25", "%")),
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
    let terms: Vec<String> = q
        .split_whitespace()
        .map(|t| t.to_lowercase())
        .filter(|t| !t.is_empty())
        .collect();
    rules
        .iter()
        .enumerate()
        .filter(|(_, r)| {
            if terms.is_empty() {
                return true;
            }
            let name = r.name.to_lowercase();
            let trig = r.opts.string.to_lowercase();
            let group = r.opts.group.to_lowercase();
            let body = match &r.action {
                Action::Text(t) | Action::Open(t) | Action::SendFile(t) => t.to_lowercase(),
            };
            terms.iter().all(|term| {
                name.contains(term)
                    || body.contains(term)
                    || trig.contains(term)
                    || group.contains(term)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

#[cfg(any(windows, test))]
fn rank_search(rules: &[Rule], q: &str, usage: &HashMap<String, u32>) -> Vec<usize> {
    let mut hits = search(rules, q);
    hits.sort_by(|&a, &b| {
        let pin_a = rules[a].opts.flags & trigger::FLAG_PINNED != 0;
        let pin_b = rules[b].opts.flags & trigger::FLAG_PINNED != 0;
        pin_b.cmp(&pin_a).then_with(|| {
            let ua = usage.get(&rules[a].name).copied().unwrap_or(0);
            let ub = usage.get(&rules[b].name).copied().unwrap_or(0);
            ub.cmp(&ua).then_with(|| a.cmp(&b))
        })
    });
    hits
}

#[cfg(any(windows, test))]
fn format_date_pattern(fmt: &str, ctx: &TemplateCtx<'_>) -> String {
    fmt.replace("YYYY", &format!("{:04}", ctx.year))
        .replace("YY", &format!("{:02}", ctx.year % 100))
        .replace("MM", &format!("{:02}", ctx.month))
        .replace("DD", &format!("{:02}", ctx.day))
        .replace("HH", &format!("{:02}", ctx.hour))
        .replace("mm", &format!("{:02}", ctx.minute))
        .replace("ss", &format!("{:02}", ctx.second))
}

#[cfg(any(windows, test))]
fn weekday_name(day: u16, lang_idx: usize) -> &'static str {
    const ZH: [&str; 7] = [
        "星期日",
        "星期一",
        "星期二",
        "星期三",
        "星期四",
        "星期五",
        "星期六",
    ];
    const EN: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let idx = (day as usize) % 7;
    if lang_idx == 2 { EN[idx] } else { ZH[idx] }
}

#[cfg(any(windows, test))]
fn expand_template(text: &str, ctx: &TemplateCtx<'_>) -> (String, Option<usize>) {
    let date = format!("{:04}-{:02}-{:02}", ctx.year, ctx.month, ctx.day);
    let time = format!("{:02}:{:02}", ctx.hour, ctx.minute);
    let time_sec = format!("{:02}:{:02}:{:02}", ctx.hour, ctx.minute, ctx.second);
    let datetime = format!("{date} {time}");
    let weekday = weekday_name(ctx.weekday, ctx.lang_idx);

    let mut out = String::with_capacity(text.len());
    let mut cursor_pos: Option<usize> = None;
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else {
            out.push('{');
            rest = after;
            break;
        };
        let token = &after[..close];
        match token {
            "date" => out.push_str(&date),
            "time" => out.push_str(&time),
            "time_sec" => out.push_str(&time_sec),
            "datetime" => out.push_str(&datetime),
            "weekday" => out.push_str(weekday),
            "clipboard" => out.push_str(ctx.clipboard),
            "cursor" => {
                if cursor_pos.is_none() {
                    cursor_pos = Some(out.len());
                }
            }
            _ if token.starts_with("date:") => {
                let fmt = &token[5..];
                out.push_str(&format_date_pattern(fmt, ctx));
            }
            _ => {
                out.push('{');
                out.push_str(token);
                out.push('}');
            }
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    let back = cursor_pos.map(|pos| out[pos..].replace("\r\n", "\n").chars().count());
    (out, back)
}

#[cfg(any(not(windows), test))]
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
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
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
                let msg = crate::lang::tr(
                    "检测到旧版 QuickKeys。将本机短语、快捷键及界面设置复制到便携文件夹吗？原文件将保留。选否使用示例，取消退出。",
                );
                let title = crate::lang::tr("QuickKeys 便携版");
                let msg_w: Vec<u16> = msg.encode_utf16().chain([0]).collect();
                let title_w: Vec<u16> = title.encode_utf16().chain([0]).collect();
                let answer = unsafe {
                    MessageBoxW(
                        std::ptr::null_mut(),
                        msg_w.as_ptr(),
                        title_w.as_ptr(),
                        MB_YESNOCANCEL | MB_ICONQUESTION,
                    )
                };
                if answer == IDCANCEL {
                    return Err(String::new());
                }
                if answer == IDYES {
                    data = desktop::vault::read_text(&old)?.0;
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
    unsafe {
        // Restrict DLL search order to System32 to prevent DLL hijacking in portable folders.
        windows_sys::Win32::System::LibraryLoader::SetDefaultDllDirectories(0x0000_0800);
    }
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
    #[cfg(windows)]
    let (data, encrypted) = match desktop::vault::read_text(&path) {
        Ok(v) => v,
        Err(e) => {
            report(&e);
            return;
        }
    };
    #[cfg(not(windows))]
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
    {
        let minimized = std::env::args().any(|a| a == "--minimized");
        desktop::run(rules, data, path, minimized, encrypted);
    }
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
                Action::Open(p) | Action::SendFile(p) => p.clone(),
            }
        );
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

#[cfg(any(windows, test))]
fn reorder(data: &str, index: usize, delta: isize) -> Result<(String, Vec<Rule>, usize), String> {
    let mut lines: Vec<String> = data
        .trim_start_matches('\u{feff}')
        .lines()
        .map(String::from)
        .collect();
    let rule_positions: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty() && !l.trim_start().starts_with('#'))
        .map(|(i, _)| i)
        .collect();
    let target = index as isize + delta;
    if index >= rule_positions.len() || target < 0 || target as usize >= rule_positions.len() {
        return Err(crate::lang::tr("已到边界").into());
    }
    let target = target as usize;
    lines.swap(rule_positions[index], rule_positions[target]);
    let out = lines.join("\r\n") + "\r\n";
    let rules = parse(&out)?;
    Ok((out, rules, target))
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
        assert_eq!(search(&r, "rust doc"), [6]);
        assert_eq!(search(&r, "calc.exe"), [5]);
        assert!(search(&r, "xyz").is_empty());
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
            assert!(parse(s).is_err());
        }
    }

    #[test]
    fn unicode() {
        assert_eq!(
            parse("\u{feff}-|a|text|你好|🌟\\n").unwrap()[0].action,
            Action::Text("你好|🌟\n".into())
        );
    }

    #[test]
    fn template() {
        assert_eq!(
            expand("{date} {time}", "2026-01-02", "09:00"),
            "2026-01-02 09:00"
        );
        let ctx = TemplateCtx {
            year: 2026,
            month: 12,
            day: 27,
            hour: 9,
            minute: 5,
            second: 8,
            weekday: 0,
            clipboard: "https://example.com",
            lang_idx: 2,
        };
        let (out, back) = expand_template(
            "[{cursor}]({clipboard}) on {date:YYYY/MM/DD} {time_sec} {weekday}",
            &ctx,
        );
        assert_eq!(
            out,
            "[](https://example.com) on 2026/12/27 09:05:08 Sunday"
        );
        assert_eq!(back, Some(out.chars().count() - 1));
    }

    #[test]
    fn rank_and_reorder() {
        let raw = "# header\n-|A|phrase:1/Work:aa:|hello\n-|B|phrase:1025:bb:|world\n";
        let rules = parse(raw).unwrap();
        let mut usage = HashMap::new();
        usage.insert("A".to_string(), 10);
        assert_eq!(rank_search(&rules, "", &usage), vec![1, 0]);
        assert_eq!(search(&rules, "aa work"), vec![0]);

        let (moved, next, new_idx) = reorder(raw, 0, 1).unwrap();
        assert_eq!(new_idx, 1);
        assert_eq!(next[0].name, "B");
        assert_eq!(next[1].name, "A");
        assert!(moved.starts_with("# header\r\n"));
    }
}

#[cfg(test)]
mod edits {
    use super::*;

    #[test]
    fn literal() {
        let value = "C:\\new|%0A\n下一行";
        let rules = parse(&format!("-|测试|phrase|{}", encode(value))).unwrap();
        assert_eq!(rules[0].action, Action::Text(value.into()));
    }

    #[test]
    fn duplicate() {
        assert!(change("a|甲|text|1", None, Some("A|乙|text|2".into())).is_err());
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
        assert_eq!(r[0].key, Some(0x358));
    }

    #[test]
    fn delete() {
        let (s, _) = change("1|甲|text|1\n2|乙|text|2", Some(0), None).unwrap();
        assert_eq!(s, "2|乙|text|2\r\n");
        assert!(change(&s, Some(0), None).unwrap().1.is_empty());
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

    let sf_body = "C:\\Users\\Demo\\a.md\nC:\\Users\\Demo\\b.md\n请查收以上文档。";
    let sf_line = format!(
        "@117|发送文档|sendfile:{}::|{}",
        trigger::FLAG_IMMEDIATE | trigger::FLAG_AUTO_ENTER,
        encode(sf_body)
    );
    let sf_rules = parse(&sf_line).unwrap();
    assert_eq!(sf_rules[0].action, Action::SendFile(sf_body.into()));
    assert_ne!(sf_rules[0].opts.flags & trigger::FLAG_AUTO_ENTER, 0);
}
