use MappingMode::{Command, Insert, Normal, Operator, Select, Visual};
use rv_engine::{
    ByteText, Editor, ExSilence, Key, MappingMode, MappingOptions, MappingScope, MessageLine,
};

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
#[derive(Clone, Copy)]
struct MappingSyntax {
    quote_backslash: bool,
    special_keys: bool,
    raw_keycodes: bool,
    silence: ExSilence,
}

fn literal_key(source: &ByteText, character: char, chars: &mut std::str::Chars<'_>) -> Key {
    let start = source.len() - chars.as_str().len() - character.len_utf8();
    if let Some((codepoint, len)) = source.raw_codepoint_at(start) {
        for _ in 1..len / 2 {
            chars.next();
        }
        Key::Native(codepoint)
    } else {
        key(character)
    }
}

fn keys(
    editor: &mut Editor,
    source: &ByteText,
    simplify: bool,
    left_hand_side: bool,
    syntax: MappingSyntax,
    messages: &mut Vec<MessageLine>,
) -> Vec<Key> {
    let mut out = Vec::new();
    let text = source.as_str();
    let original = source.has_raw_bytes().then(|| source.to_bytes());
    let mut chars = text.chars();
    if left_hand_side
        && let [b'#', digit, ..] = text.as_bytes()
        && digit.is_ascii_digit()
    {
        let code = if *digit == b'0' { b';' } else { *digit };
        out.push(Key::from_terminal_code([b'k', code], 0));
        chars = text[2..].chars();
    }
    while let Some(c) = chars.next() {
        let start = text.len() - chars.as_str().len() - c.len_utf8();
        let raw = original
            .as_deref()
            .map_or(&text.as_bytes()[start..], |bytes| {
                &bytes[source.native_offset(start)..]
            });
        if c == '<' && syntax.special_keys {
            if let Some((name, modifiers, end)) =
                crate::options::terminal_codes::bracketed_terminal_alias(raw)
            {
                if let Some(key) = crate::options::terminal_codes::mapping_terminal_key(
                    editor,
                    name,
                    modifiers,
                    messages,
                    syntax.silence,
                ) {
                    let spelling = original
                        .as_ref()
                        .map_or(end, |_| ByteText::from_bytes(&raw[..end]).len());
                    out.push(key);
                    chars = text[start + spelling..].chars();
                    continue;
                }
            } else if let Some((name, suffix)) = crate::options::mapping_key_name(&text[start..]) {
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
                    _ => crate::options::mapping_special_key(name, simplify),
                };
                if let Some(key) = special {
                    out.push(key);
                    chars = suffix.chars();
                    continue;
                }
            }
        }
        if syntax.raw_keycodes
            && let Some((name, _)) = editor
                .effective_terminal_codes()
                .filter(|(_, bytes)| !bytes.is_empty() && *bytes == raw)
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
        if c == '<'
            && syntax.special_keys
            && let Some(leader) =
                [b"<Leader>".as_slice(), b"<LocalLeader>"]
                    .into_iter()
                    .find(|leader| {
                        raw.get(..leader.len())
                            .is_some_and(|prefix| prefix.eq_ignore_ascii_case(leader))
                    })
        {
            out.push(Key::Char('\\'));
            chars = text[start + leader.len()..].chars();
            continue;
        }
        if c == '\x16' || (c == '\\' && syntax.quote_backslash) {
            if let Some(quoted) = chars.next() {
                out.push(literal_key(source, quoted, &mut chars));
            } else if left_hand_side {
                out.push(key(c));
            }
            continue;
        }
        out.push(literal_key(source, c, &mut chars));
    }
    out
}

fn lhs_keys(
    editor: &mut Editor,
    source: &ByteText,
    syntax: MappingSyntax,
    messages: &mut Vec<MessageLine>,
) -> (Vec<Key>, Vec<Key>) {
    let simplified = keys(editor, source, true, true, syntax, messages);
    let mut alternate_messages = Vec::new();
    let primary = keys(editor, source, false, true, syntax, &mut alternate_messages);
    if primary != simplified {
        messages.extend(alternate_messages);
    }
    (simplified, primary)
}
fn display_native(value: rv_engine::NativeCodepoint, from: bool) -> rv_engine::ByteText {
    let encoded = rv_engine::ByteText::from(value);
    let bytes = encoded.to_bytes();
    if let [byte @ 0x80..=0x9f] = bytes.as_slice() {
        return if from && *byte == 0x80 {
            "X".into()
        } else {
            format!("<{}>", char::from(*byte)).into()
        };
    }
    let unescaped_special = bytes.contains(&0x80);
    if bytes.len() <= 4 && (from || !unescaped_special) {
        return encoded;
    }
    if !from && rv_engine::native_unprintable(value.value()) {
        return crate::options::terminal_codes::command_line_special_key(value.value() as i32, 0);
    }
    // Vim 8.2 mb_unescape collects at most four bytes (src/mbyte.c).
    if !from || !unescaped_special {
        return if value.value() as u8 == 0 {
            rv_engine::ByteText::default()
        } else {
            rv_engine::ByteText::from_bytes(&[value.value() as u8])
        };
    }
    let mut text = rv_engine::ByteText::from(format!("<{:02x}>", bytes[0]));
    for &byte in &bytes[1..] {
        match byte {
            0x80 => text.push('X'),
            0x81..=0x9f => text.push_text(
                &crate::options::terminal_codes::command_line_special_key(i32::from(byte), 0),
            ),
            _ => text.push_bytes(&[byte]),
        }
    }
    text
}
fn display(keys: &[Key], from: bool) -> rv_engine::ByteText {
    if keys.is_empty() {
        return "<Nop>".into();
    }
    let mut result = rv_engine::ByteText::default();
    let mut keys_iter = keys.iter().enumerate().peekable();
    while let Some((index, key)) = keys_iter.next() {
        let edge_space = matches!(key, Key::Char(' ')) && (index == 0 || index + 1 == keys.len());
        let text = match key {
            Key::Native(value) => {
                result.push_text(&display_native(*value, from));
                continue;
            }
            Key::Escape => "<Esc>".into(),
            Key::Enter => "<CR>".into(),
            Key::Backspace => "<BS>".into(),
            Key::Left => "<Left>".into(),
            Key::Right => "<Right>".into(),
            Key::Up => "<Up>".into(),
            Key::Down => "<Down>".into(),
            Key::Special { name, modifiers } => {
                result.push_text(&crate::options::display_special_key(*name, *modifiers));
                continue;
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
            Key::Alt(' ') => "<M-Space>".into(),
            Key::Alt(c) => format!("<M-{c}>"),
            Key::Control(' ') => "<C-Space>".into(),
            Key::Control(c) => format!("<C-{c}>"),
            Key::Char(' ') if from || edge_space => "<Space>".into(),
            Key::Char('\t') => "<Tab>".into(),
            Key::Char('\0') => "<Nul>".into(),
            Key::Char('\n') => "<NL>".into(),
            Key::Char('\x7f') => "<Del>".into(),
            Key::Char(c) if c.is_ascii_control() => {
                format!("<C-{}>", char::from((*c as u8) ^ 0x40))
            }
            Key::Char(c) => c.to_string(),
        };
        result.push_text(&text.into());
        let ascii = match key {
            Key::Char(c) | Key::Control(c) | Key::Alt(c) | Key::Modified { character: c, .. } => {
                c.is_ascii()
            }
            Key::Enter | Key::Escape => true,
            _ => false,
        };
        // str2special consumes an ASCII character with its composing suffix.
        if ascii && !edge_space {
            while keys_iter
                .peek()
                .is_some_and(|(_, key)| matches!(key, Key::Char(c) if rv_engine::is_composing(*c)))
            {
                keys_iter.next();
            }
        }
    }
    result
}
fn display_width(editor: &Editor, text: &rv_engine::ByteText) -> usize {
    let mut width = 0;
    let mut chars = text.as_str().char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            while chars.peek().is_some_and(|(next, _)| *next < at + length) {
                chars.next();
            }
            width += if rv_engine::native_unprintable(value) {
                format!("<{value:04x}>").len()
            } else {
                1
            };
        } else if text.raw_byte_at(at).is_some() {
            width += 4;
        } else {
            width += if c.is_control() || rv_engine::native_unprintable(c as u32) {
                if (c as u32) <= 0xff {
                    4
                } else if (c as u32) <= 0xffff {
                    6
                } else {
                    8
                }
            } else {
                editor.ambiwidth().width(c.encode_utf8(&mut [0; 4]))
            };
        }
    }
    width
}

pub(super) fn report_error(editor: &mut Editor, error: &str) {
    if error.starts_with("E225: ") || error.starts_with("E227: ") {
        if display_width(editor, &error.into()) >= usize::from(editor.dimensions().0) {
            editor.show_message_output(vec![error.to_owned()]);
            return;
        }
    } else if !matches!(error, "E31: No such mapping" | "E474: Invalid argument") {
        return;
    }
    crate::address::report_error(editor, error);
}

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    arguments: &ByteText,
    silence: ExSilence,
    messages: &mut Vec<MessageLine>,
) -> Result<(), String> {
    let name = command.command.name;
    let modes = modes(name, command.force)?;
    let mut text = arguments.as_str();
    if name.ends_with("mapclear") {
        let scope = if let Some(rest) = text.strip_prefix("<buffer>") {
            text = rest.trim_start_matches([' ', '\t']);
            MappingScope::Buffer
        } else {
            MappingScope::Global
        };
        if !text.is_empty() {
            return Err("E474: Invalid argument".into());
        }
        editor.clear_mappings_in_scope(scope, &modes);
        return Ok(());
    }
    let unquoted = if editor.cpoptions_contains(b'b') {
        std::borrow::Cow::Borrowed(arguments)
    } else {
        crate::dequote_mapping_separators(arguments)
    };
    text = unquoted.as_str();
    let mut options = MappingOptions {
        remap: !name.contains("noremap"),
        ..MappingOptions::default()
    };
    let mut syntax = MappingSyntax {
        quote_backslash: !editor.cpoptions_contains(b'B'),
        special_keys: !editor.cpoptions_contains(b'<'),
        raw_keycodes: !editor.cpoptions_contains(b'k'),
        silence,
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
            syntax.special_keys = true;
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
            return Err("E474: Invalid argument".into());
        }
        let argument = crate::text_part(&unquoted, text);
        let (simplified, primary) = lhs_keys(editor, &argument, syntax, messages);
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
        if c == '\x16' || (c == '\\' && syntax.quote_backslash) {
            chars.next();
        } else if matches!(c, ' ' | '\t') {
            end = at;
            break;
        }
    }
    let lhs_text = crate::text_part(&unquoted, &text[..end]);
    let prior_messages = messages.len();
    let (simplified, lhs) = lhs_keys(editor, &lhs_text, syntax, messages);
    let rhs = text[end..].trim_start_matches([' ', '\t']);
    if lhs.is_empty() || rhs.is_empty() {
        if !lhs.is_empty() {
            rv_engine::validate_mapping_lhs(&lhs)?;
        }
        if silence != ExSilence::Inherit {
            return Ok(());
        }
        let mut lines = Vec::new();
        let scopes: &[MappingScope] = if options.scope == MappingScope::Buffer {
            &[MappingScope::Buffer]
        } else {
            &[MappingScope::Buffer, MappingScope::Global]
        };
        for &scope in scopes {
            for entry in editor.mapping_listing_in_scope(scope, &modes) {
                if entry.lhs.starts_with(&lhs) || lhs.starts_with(&entry.lhs) {
                    let from = display(&entry.lhs, true);
                    let padding = 12_usize.saturating_sub(display_width(editor, &from)).max(1);
                    let mut line =
                        rv_engine::ByteText::from(format!("{:<3}", display_modes(&entry.modes)));
                    line.push_text(&from);
                    line.push_text(
                        &format!(
                            "{}{}{}",
                            " ".repeat(padding),
                            if entry.script {
                                "&"
                            } else if entry.remap {
                                " "
                            } else {
                                "*"
                            },
                            if scope == MappingScope::Buffer {
                                "@"
                            } else {
                                " "
                            }
                        )
                        .into(),
                    );
                    line.push_text(&display(&entry.rhs, false));
                    lines.push(line);
                }
            }
        }
        let found = !lines.is_empty();
        if !found {
            lines.push("No mapping found".into());
        }
        let has_diagnostic = !messages[prior_messages..].is_empty();
        if has_diagnostic || lines.iter().any(rv_engine::ByteText::has_raw_bytes) {
            use std::os::unix::ffi::OsStrExt;
            let lines = lines.into_iter().map(|line| {
                let bytes = line.to_bytes();
                let display = crate::options::display_string_option(
                    std::ffi::OsStr::from_bytes(&bytes),
                    false,
                )
                .display()
                .to_owned();
                MessageLine::new(bytes, display)
            });
            if has_diagnostic {
                messages.extend(lines);
            } else {
                editor.report_text_cursor_message_lines(lines.collect());
            }
        } else if lines.len() == 1
            && display_width(editor, &lines[0]) < usize::from(editor.dimensions().0)
        {
            let line = lines.pop().unwrap();
            if found {
                editor.report_short_mapping_listing(line);
            } else {
                editor.report_raw_text_cursor_message(line.as_str().to_owned());
            }
        } else {
            editor.show_message_output(
                lines
                    .into_iter()
                    .map(|line| line.as_str().to_owned())
                    .collect(),
            );
        }
        return Ok(());
    }
    let rhs = if rhs.eq_ignore_ascii_case("<nop>") {
        Vec::new()
    } else {
        keys(
            editor,
            &crate::text_part(&unquoted, rhs),
            true,
            false,
            syntax,
            messages,
        )
    };
    editor.set_mapping_pair_with_options(&modes, simplified, lhs, rhs, options)
}
