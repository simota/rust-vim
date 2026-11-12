use MappingMode::{Command, Insert, Normal, Operator, Select, Visual};
use rv_engine::{Editor, Key, MappingMode, MappingOptions, MappingScope};

pub(super) fn handles(name: &str) -> bool {
    name.ends_with("map") || name.ends_with("mapclear")
}
fn modes(name: &str, force: bool) -> Result<Vec<MappingMode>, String> {
    if matches!(name, "map" | "noremap" | "unmap" | "mapclear") {
        return Ok(if force {
            vec![Insert, Command]
        } else {
            vec![Normal, Visual, Select, Operator]
        });
    }
    if force {
        return Err("モード指定のマッピングに!は指定できません".into());
    }
    if name.starts_with('v') {
        return Ok(vec![Visual, Select]);
    }
    Ok(vec![match name.as_bytes()[0] {
        b'n' => Normal,
        b'x' => Visual,
        b's' => Select,
        b'o' => Operator,
        b'i' => Insert,
        b'c' => Command,
        _ => return Err("不正なマッピングモードです".into()),
    }])
}
fn display_modes(modes: &[MappingMode]) -> String {
    let has = |mode| modes.contains(&mode);
    if has(Insert) && has(Command) {
        return "!".into();
    }
    if has(Insert) {
        return "i".into();
    }
    if has(Command) {
        return "c".into();
    }
    if [Normal, Visual, Select, Operator].into_iter().all(has) {
        return " ".into();
    }
    let mut result = String::new();
    if has(Normal) {
        result.push('n');
    }
    if has(Operator) {
        result.push('o');
    }
    if has(Visual) && has(Select) {
        result.push('v');
    } else {
        if has(Visual) {
            result.push('x');
        }
        if has(Select) {
            result.push('s');
        }
    }
    result
}
fn key(c: char) -> Key {
    match c {
        '\r' => Key::Enter,
        '\x1b' => Key::Escape,
        _ => Key::Char(c),
    }
}
fn keys(editor: &mut Editor, text: &str, simplify: bool) -> Result<Vec<Key>, String> {
    let mut out = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x16' {
            out.push(key(chars.next().unwrap_or(c)));
            continue;
        }
        if c == '\\' && chars.clone().next() == Some('|') {
            chars.next();
            out.push(Key::Char('|'));
            continue;
        }
        if c == '<' {
            let tail = chars.as_str();
            let raw = &text[text.len() - tail.len() - 1..];
            if let Some((name, suffix)) = crate::options::mapping_key_name(raw) {
                let lower = name.to_ascii_lowercase();
                let special = match lower.as_str() {
                    "esc" => Some(Key::Escape),
                    "cr" | "return" | "enter" => Some(Key::Enter),
                    "tab" => Some(Key::Char('\t')),
                    "nl" | "lf" => Some(Key::Char('\n')),
                    "bs" => Some(Key::Backspace),
                    "left" => Some(Key::Left),
                    "right" => Some(Key::Right),
                    "up" => Some(Key::Up),
                    "down" => Some(Key::Down),
                    "space" => Some(Key::Char(' ')),
                    "bar" => Some(Key::Char('|')),
                    "bslash" => Some(Key::Char('\\')),
                    "lt" => Some(Key::Char('<')),
                    "nul" => Some(Key::Char('\0')),
                    "c-space" => Some(Key::Control(' ')),
                    _ if lower.starts_with("c-") && name[2..].chars().count() == 1 => {
                        let c = name[2..].chars().next().unwrap();
                        if simplify && (c.is_ascii_alphabetic() || ('?'..='_').contains(&c)) {
                            Some(if c == '?' {
                                Key::Char('\x7f')
                            } else {
                                key(((c.to_ascii_uppercase() as u8) & 0x1f) as char)
                            })
                        } else {
                            Some(Key::Control(c.to_ascii_uppercase()))
                        }
                    }
                    _ if (lower.starts_with("m-") || lower.starts_with("a-"))
                        && name[2..].chars().count() == 1 =>
                    {
                        let c = name[2..].chars().next().unwrap();
                        Some(if simplify && c.is_ascii() {
                            Key::Char(char::from(c as u8 | 0x80))
                        } else {
                            Key::Alt(c)
                        })
                    }
                    _ => crate::options::mapping_special_key(editor, name, simplify),
                };
                if let Some(key) = special {
                    out.push(key);
                    chars = suffix.chars();
                    continue;
                }
                if matches!(
                    lower.as_str(),
                    "left"
                        | "right"
                        | "up"
                        | "down"
                        | "home"
                        | "end"
                        | "pageup"
                        | "pagedown"
                        | "insert"
                        | "del"
                        | "delete"
                ) || lower
                    .strip_prefix('f')
                    .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
                {
                    return Err(format!("この特殊キーはまだ扱えません: <{name}>"));
                }
            }
        }
        let raw = &text[text.len() - chars.as_str().len() - c.len_utf8()..];
        if let Some((name, _)) = editor
            .effective_terminal_codes()
            .filter(|(_, bytes)| !bytes.is_empty() && *bytes == raw.as_bytes())
            .min_by_key(|(name, _)| *name)
        {
            out.push(match &name {
                b"kb" => Key::Backspace,
                b"kl" => Key::Left,
                b"kr" => Key::Right,
                b"ku" => Key::Up,
                b"kd" => Key::Down,
                [255, 88] => Key::Char('\0'),
                _ => Key::Special { name, modifiers: 0 },
            });
            break;
        }
        out.push(key(c));
    }
    Ok(out)
}
fn display(keys: &[Key]) -> String {
    if keys.is_empty() {
        return "<Nop>".into();
    }
    keys.iter()
        .map(|key| match key {
            Key::Escape => "<Esc>".into(),
            Key::Enter => "<CR>".into(),
            Key::Backspace => "<BS>".into(),
            Key::Left => "<Left>".into(),
            Key::Right => "<Right>".into(),
            Key::Up => "<Up>".into(),
            Key::Down => "<Down>".into(),
            Key::Special { name, modifiers } => {
                crate::options::display_special_key(*name, *modifiers)
            }
            Key::Modified {
                character,
                modifiers,
            } => {
                let mut prefix = String::new();
                for (bit, name) in [(8, "M-"), (16, "T-"), (4, "C-"), (2, "S-")] {
                    if modifiers & bit != 0 {
                        prefix.push_str(name);
                    }
                }
                match modifiers & 96 {
                    32 => prefix.push_str("2-"),
                    64 => prefix.push_str("3-"),
                    96 => prefix.push_str("4-"),
                    _ => {}
                }
                let name = match *character {
                    ' ' => "Space".into(),
                    '\t' => "Tab".into(),
                    '\n' => "NL".into(),
                    '\r' => "CR".into(),
                    '\x1b' => "Esc".into(),
                    '<' => "lt".into(),
                    '\\' => "Bslash".into(),
                    '|' => "Bar".into(),
                    c if c.is_ascii_control() => format!("C-{}", char::from(c as u8 ^ 64)),
                    c => c.to_string(),
                };
                format!("<{prefix}{name}>")
            }
            Key::Alt(c) => format!("<M-{c}>"),
            Key::Control(c) => format!("<C-{c}>"),
            Key::Char(' ') => "<Space>".into(),
            Key::Char('\t') => "<Tab>".into(),
            Key::Char(c) if c.is_control() => format!("<C-{}>", char::from((*c as u8) ^ 0x40)),
            Key::Char(c) => c.to_string(),
        })
        .collect()
}
pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), String> {
    let name = command.command.name;
    let modes = modes(name, command.force)?;
    let mut text = command.arguments;
    if name.ends_with("mapclear") {
        let scope = if let Some(rest) = text.strip_prefix("<buffer>") {
            text = rest.trim_start_matches([' ', '\t']);
            MappingScope::Buffer
        } else {
            MappingScope::Global
        };
        if !text.is_empty() {
            return Err("mapclearに余分な引数があります".into());
        }
        editor.clear_mappings_in_scope(scope, &modes);
        return Ok(());
    }
    let mut options = MappingOptions {
        remap: !name.contains("noremap"),
        ..MappingOptions::default()
    };
    loop {
        let rest = if let Some(rest) = text.strip_prefix("<buffer>") {
            options.scope = MappingScope::Buffer;
            rest
        } else if let Some(rest) = text.strip_prefix("<silent>") {
            options.silent = true;
            rest
        } else if let Some(rest) = text.strip_prefix("<script>") {
            options.script = true;
            rest
        } else if let Some(rest) = text.strip_prefix("<nowait>") {
            options.nowait = true;
            rest
        } else if let Some(rest) = text.strip_prefix("<unique>") {
            options.unique = true;
            rest
        } else if let Some(rest) = text.strip_prefix("<special>") {
            rest
        } else {
            break;
        };
        text = rest.trim_start_matches([' ', '\t']);
    }
    if text.starts_with("<expr>") {
        return Err("VimL式のマッピングには対応しません".into());
    }
    if name.contains("unmap") {
        if text.is_empty() {
            return Err("unmapには左辺が必要です".into());
        }
        let simplified = keys(editor, text, true)?;
        let primary = keys(editor, text, false)?;
        let first = editor.remove_mapping_in_scope(options.scope, &modes, &simplified);
        return if primary == simplified {
            first
        } else {
            let second = editor.remove_mapping_in_scope(options.scope, &modes, &primary);
            first.and(second)
        };
    }
    let mut chars = text.char_indices();
    let mut end = text.len();
    while let Some((at, c)) = chars.next() {
        if c == '\x16' {
            chars.next();
        } else if matches!(c, ' ' | '\t') {
            end = at;
            break;
        }
    }
    let lhs = keys(editor, &text[..end], false)?;
    let rhs = text[end..].trim_start_matches([' ', '\t']);
    if lhs.is_empty() || rhs.is_empty() {
        let mut lines = Vec::new();
        let scopes: &[MappingScope] = if options.scope == MappingScope::Buffer {
            &[MappingScope::Buffer]
        } else {
            &[MappingScope::Buffer, MappingScope::Global]
        };
        for &scope in scopes {
            for &mode in &modes {
                for (from, to, remap) in editor.mapping_definitions_in_scope(scope, mode) {
                    let shared = editor.mapping_modes_in_scope(scope, mode, &from);
                    if modes.iter().find(|requested| shared.contains(requested)) != Some(&mode) {
                        continue;
                    }
                    if from.starts_with(&lhs) || lhs.starts_with(&from) {
                        lines.push(format!(
                            "{} {} {}{} {}",
                            display_modes(&shared),
                            display(&from),
                            if editor.mapping_is_script_only(scope, mode, &from) {
                                "&"
                            } else if remap {
                                " "
                            } else {
                                "*"
                            },
                            if scope == MappingScope::Buffer {
                                "@"
                            } else {
                                " "
                            },
                            display(&to)
                        ));
                    }
                }
            }
        }
        editor.report_message(if lines.is_empty() {
            "マッピングがありません".into()
        } else {
            lines.join("\n")
        });
        return Ok(());
    }
    let rhs = if rhs.eq_ignore_ascii_case("<nop>") {
        Vec::new()
    } else {
        keys(editor, rhs, true)?
    };
    let simplified = keys(editor, &text[..end], true)?;
    editor.set_mapping_pair_with_options(&modes, simplified, lhs, rhs, options)
}
