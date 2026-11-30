mod string_list;
pub(super) mod terminal_codes;
use rv_engine::ByteText;
use rv_engine::{
    Editor, MessageLine, OptionDef, OptionScope, OptionTarget, OptionValue, option_definition,
};
use std::os::unix::ffi::{OsStrExt, OsStringExt};

const SID_CONTEXT_ERROR: &str = "E81: Using <SID> not in a script context";

// Keep original offsets for continuations: Ex quoting is consumed before :set
// scans words, but a deferred environment expansion must reparse the source.
fn set_arguments(arguments: &ByteText) -> (ByteText, Vec<usize>) {
    let mut text = ByteText::from("");
    let mut positions = vec![0];
    let mut chars = arguments.as_str().char_indices();
    while let Some((mut at, mut c)) = chars.next() {
        if c == '\u{16}' {
            let Some(next) = chars.next() else { break };
            (at, c) = next;
        } else if matches!(c, '|' | '"' | '\n') && text.as_str().ends_with('\\') {
            text.truncate(text.len() - 1);
            positions.pop();
        }
        text.push_text(&arguments.slice(at..at + c.len_utf8()));
        positions.extend(at + 1..=at + c.len_utf8());
    }
    (text, positions)
}

fn set_words_indexed(arguments: &ByteText, split_special: bool) -> Vec<(ByteText, usize, bool)> {
    let mut words = Vec::new();
    let mut word = ByteText::from("");
    let mut separated_operator = false;
    let mut chars = arguments.as_str().char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let keyword = split_special
            .then(|| &arguments.as_str().as_bytes()[at..])
            .filter(|_| word.is_empty())
            .and_then(|bytes| match bytes {
                [b't', b'e', b'r', b'm', b'c', b'a', b'p', ..] => Some("termcap"),
                [b'a', b'l', b'l', b'&', ..] => Some("all&"),
                [b'a', b'l', b'l', tail @ ..]
                    if !tail.first().is_some_and(u8::is_ascii_alphabetic) =>
                {
                    Some("all")
                }
                _ => None,
            });
        if let Some(keyword) = keyword {
            let end = at + keyword.len();
            words.push((arguments.slice(at..end), end, false));
            chars.nth(keyword.len() - 2);
        } else if c == '\\' {
            if let Some((next_at, next)) = chars.next() {
                word.push_text(&arguments.slice(next_at..next_at + next.len_utf8()));
            } else {
                word.push(c);
            }
        } else if matches!(c, ' ' | '\t') {
            if word.is_empty() {
                continue;
            }
            let next = arguments.as_str()[at..].trim_start_matches([' ', '\t']);
            if !separated_operator && starts_spaced_set_operator(&word, next) {
                while chars.next_if(|&(_, c)| matches!(c, ' ' | '\t')).is_some() {}
                separated_operator = true;
            } else {
                words.push((
                    std::mem::replace(&mut word, ByteText::from("")),
                    at,
                    separated_operator,
                ));
                separated_operator = false;
            }
        } else {
            word.push_text(&arguments.slice(at..at + c.len_utf8()));
        }
    }
    if !word.is_empty() {
        words.push((word, arguments.len(), separated_operator));
    }
    words
}

fn starts_spaced_set_operator(word: &ByteText, next: &str) -> bool {
    if matches!(word.as_str(), "all" | "termcap") {
        return false;
    }
    match next.as_bytes() {
        [b'=', ..]
            if word
                .as_str()
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_') =>
        {
            true
        }
        [b'=' | b':' | b'?' | b'!' | b'&' | b'<', ..] | [b'+' | b'^' | b'-', b'=', ..] => {
            find_set_option(word.as_str()).is_some() || terminal_codes::is_name(word)
        }
        _ => false,
    }
}

fn set_words(arguments: &str) -> Vec<String> {
    set_words_indexed(&arguments.into(), false)
        .into_iter()
        .map(|(word, _, _)| word.as_str().to_owned())
        .collect()
}

pub(super) fn accepts_quoted_tab(mut input: &str) -> bool {
    loop {
        let Ok(Some((command, remaining))) = crate::parse_next(input) else {
            return false;
        };
        if !remaining.is_empty() {
            input = remaining;
            continue;
        }
        if !matches!(command.command.name, "set" | "setlocal" | "setglobal") {
            return false;
        }
        let words = set_words(command.arguments);
        let Some(word) = words.last() else {
            return false;
        };
        if terminal_codes::accepts_quoted_tab(word) {
            return true;
        }
        let Some(at) = word.find(['=', ':']) else {
            return false;
        };
        let name = word[..at].trim_end_matches(['+', '^', '-']);
        return option_definition(name).is_some_and(|def| !def.expands_environment);
    }
}

fn number_value(input: &str) -> Result<i64, String> {
    let (negative, digits) = input
        .strip_prefix('-')
        .map_or((false, input), |digits| (true, digits));
    let (radix, digits) = if let Some(digits) = digits
        .strip_prefix("0x")
        .or_else(|| digits.strip_prefix("0X"))
    {
        (16, digits)
    } else if let Some(digits) = digits
        .strip_prefix("0b")
        .or_else(|| digits.strip_prefix("0B"))
    {
        (2, digits)
    } else if digits.len() > 1
        && digits.starts_with('0')
        && digits.bytes().all(|byte| matches!(byte, b'0'..=b'7'))
    {
        (8, digits)
    } else {
        (10, digits)
    };
    if digits.is_empty() {
        return Err("数値が必要です".into());
    }
    let maximum = i64::MAX as u64 + u64::from(negative);
    let mut value = 0_u64;
    for byte in digits.bytes() {
        let digit = char::from(byte).to_digit(radix).ok_or("数値が必要です")?;
        value = value
            .saturating_mul(u64::from(radix))
            .saturating_add(u64::from(digit))
            .min(maximum);
    }
    Ok(if negative {
        value.wrapping_neg() as i64
    } else {
        value as i64
    })
}

// option_value2string uses home_replace(..., FALSE) before translating controls.
pub(super) fn replace_option_home(value: &std::ffi::OsStr, editor: &Editor) -> std::ffi::OsString {
    let homes = editor.option_home_directories();
    let mut input = value.as_bytes();
    while input
        .first()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t'))
    {
        input = &input[1..];
    }
    let mut output = Vec::new();
    while !input.is_empty() && output.len() < 4095 {
        for home in homes.into_iter().flatten() {
            let home = home.as_os_str().as_bytes();
            if !home.is_empty()
                && input.starts_with(home)
                && input
                    .get(home.len())
                    .is_none_or(|byte| matches!(byte, b'/' | b',' | b' '))
            {
                input = &input[home.len()..];
                output.push(b'~');
                break;
            }
        }
        let end = input
            .iter()
            .position(|byte| matches!(byte, b',' | b' '))
            .unwrap_or(input.len());
        let count = end.min(4095 - output.len());
        output.extend_from_slice(&input[..count]);
        input = &input[count..];
        while input
            .first()
            .is_some_and(|byte| matches!(byte, b',' | b' '))
            && output.len() < 4095
        {
            output.push(input[0]);
            input = &input[1..];
        }
    }
    std::ffi::OsString::from_vec(output)
}

pub(super) fn display_string_option(value: &std::ffi::OsStr, mac: bool) -> rv_engine::MessageLine {
    rv_engine::format_native_message(value.as_bytes(), mac)
}

fn set_error_report(error: &str, argument: &ByteText, mac: bool) -> rv_engine::MessageLine {
    rv_engine::format_native_error(error, argument, mac)
}

fn option_report(editor: &Editor, def: &OptionDef, value: &OptionValue) -> MessageLine {
    let name = def.name;
    let report = match value {
        OptionValue::Bool(true) => MessageLine::from(format!("  {name}")),
        OptionValue::Bool(false) => MessageLine::from(format!("no{name}")),
        OptionValue::Int(value) if matches!(name, "wildchar" | "wildcharm") => {
            let bytes = terminal_codes::option_key_text(*value);
            display_string_option(std::ffi::OsStr::from_bytes(&bytes), false)
                .with_prefix(&format!("  {name}="))
        }
        OptionValue::Int(value) => format!("  {name}={value}").into(),
        OptionValue::Str(value) if name == "pastetoggle" => {
            let decoded = terminal_codes::pastetoggle_text(value.as_bytes());
            display_string_option(std::ffi::OsStr::from_bytes(&decoded), false)
                .with_prefix("  pastetoggle=")
        }
        OptionValue::Str(value) => {
            let shortened;
            let value = if def.expands_environment {
                shortened = replace_option_home(value, editor);
                &shortened
            } else {
                value
            };
            display_string_option(
                value,
                editor.file_options().format == rv_engine::FileFormat::Mac,
            )
            .with_prefix(&format!("  {name}="))
        }
    };
    let terminal_breaks = [2, 2 + name.len(), 3 + name.len()]
        .into_iter()
        .take_while(|&offset| offset < report.display().len())
        .collect();
    report.with_terminal_breaks(terminal_breaks)
}

fn emit_option_report(editor: &mut Editor, messages: &mut Vec<MessageLine>, report: MessageLine) {
    if !editor.record_global_output_line(&report) {
        messages.push(report);
    }
}

fn emit_option_title(editor: &mut Editor, messages: &mut Vec<MessageLine>, title: &str) {
    if messages.is_empty()
        && !editor.global_is_active()
        && editor.input_context().is_some()
        && let Some(echo) = editor.take_option_listing_echo()
    {
        emit_option_report(editor, messages, echo);
    }
    emit_option_report(editor, messages, MessageLine::title(title));
}

fn emit_option_columns(
    editor: &mut Editor,
    messages: &mut Vec<MessageLine>,
    reports: &[MessageLine],
    column_width: usize,
    gutter: usize,
) {
    let width = editor.ambiwidth();
    let columns = ((usize::from(editor.dimensions().0) + gutter) / column_width).max(1);
    let rows = reports.len().div_ceil(columns);
    for row in 0..rows {
        let mut bytes = Vec::new();
        let mut display = String::new();
        let mut highlights = Vec::new();
        for (column, report) in reports.iter().skip(row).step_by(rows).enumerate() {
            let padding = (column * column_width).saturating_sub(width.width(&display));
            bytes.extend(std::iter::repeat_n(b' ', padding));
            display.extend(std::iter::repeat_n(' ', padding));
            let offset = display.len();
            highlights.extend(report.highlights().iter().map(|highlight| {
                rv_engine::MessageHighlight {
                    display: highlight.display.start + offset..highlight.display.end + offset,
                    style: highlight.style,
                }
            }));
            bytes.extend_from_slice(report.bytes());
            display.push_str(report.display());
        }
        emit_option_report(
            editor,
            messages,
            MessageLine::new(bytes, display).with_highlights(highlights),
        );
    }
}

fn list_options(
    editor: &mut Editor,
    messages: &mut Vec<MessageLine>,
    target: OptionTarget,
    all: bool,
    one_column: bool,
) {
    const COLUMN_WIDTH: usize = 20;
    const SHORT_WIDTH: usize = 17;
    let title = match target {
        OptionTarget::Both => "--- Options ---",
        OptionTarget::Local => "--- Local option values ---",
        OptionTarget::Global => "--- Global option values ---",
    };
    emit_option_title(editor, messages, title);
    let mut definitions: Vec<_> = rv_engine::OPTION_DEFS.iter().collect();
    definitions.sort_unstable_by_key(|def| def.name);
    let width = editor.ambiwidth();
    let mut short = Vec::new();
    let mut long = Vec::new();
    for def in definitions {
        if target != OptionTarget::Both && def.scope == OptionScope::Global {
            continue;
        }
        let current = if target == OptionTarget::Global {
            editor.global_option(def.name)
        } else {
            editor.option(def.name)
        };
        let Some(value) = current else { continue };
        if !all && editor.option_is_default(def.name, target) {
            continue;
        }
        let report = option_report(editor, def, value);
        if !one_column
            && (matches!(value, OptionValue::Bool(_))
                || width.width(report.display()).saturating_sub(2) <= SHORT_WIDTH)
        {
            short.push(report);
        } else {
            long.push(report);
        }
    }
    emit_option_columns(editor, messages, &short, COLUMN_WIDTH, 0);
    for report in long {
        emit_option_report(editor, messages, report);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Prefix {
    Plain,
    No,
    Invert,
}

fn find_set_option(raw_name: &str) -> Option<(Prefix, &str, &'static OptionDef)> {
    option_definition(raw_name)
        .map(|def| (Prefix::Plain, raw_name, def))
        .or_else(|| {
            [("no", Prefix::No), ("inv", Prefix::Invert)]
                .into_iter()
                .find_map(|(text, prefix)| {
                    let name = raw_name.strip_prefix(text)?;
                    option_definition(name).map(|def| (prefix, name, def))
                })
        })
}

#[derive(Clone, Copy)]
pub(super) struct SetMode<'a> {
    pub name: &'a str,
    pub one_column: bool,
    pub silence: rv_engine::ExSilence,
}

pub(super) fn apply_modeline(
    editor: &mut Editor,
    arguments: &ByteText,
) -> Result<(), rv_engine::MessageLine> {
    let mut argument = ByteText::default();
    let effects = execute_set_words(
        editor,
        arguments,
        &ByteText::default(),
        &mut Vec::new(),
        SetMode {
            name: "modeline",
            one_column: false,
            silence: rv_engine::ExSilence::Inherit,
        },
        &mut argument,
    )
    .map_err(|error| {
        set_error_report(
            &error,
            &argument,
            editor.file_options().format == rv_engine::FileFormat::Mac,
        )
    })?;
    debug_assert!(effects.is_none(), "modeline options cannot request effects");
    Ok(())
}

pub(super) fn execute_set(
    editor: &mut Editor,
    arguments: &ByteText,
    remaining: &ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    mode: SetMode<'_>,
    continuing: bool,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let initial = messages.len();
    let mut error_argument = ByteText::from("");
    let result = if continuing && arguments.as_str().trim_ascii().is_empty() {
        if mode.silence == rv_engine::ExSilence::Inherit {
            report_set_messages(editor, messages);
        }
        Ok(None)
    } else {
        execute_set_words(
            editor,
            arguments,
            remaining,
            messages,
            mode,
            &mut error_argument,
        )
    };
    match result {
        Ok(None) if messages.iter().any(MessageLine::is_ex_error) => {
            editor.report_text_cursor_message_lines(messages.clone());
            Err(editor.message().expect("set error report").to_owned())
        }
        Ok(effects) => Ok(effects),
        Err(_) if mode.silence == rv_engine::ExSilence::MessagesAndErrors => Ok(None),
        Err(error) if error == SID_CONTEXT_ERROR => {
            if !messages.is_empty() {
                editor.report_text_cursor_message_lines(messages.clone());
            }
            Err(error)
        }
        Err(error) => {
            let newlines = usize::from(!continuing && initial > 0 && messages.len() == initial)
                + usize::from(error.starts_with("E846:") && !messages.is_empty());
            let report = set_error_report(
                &error,
                &error_argument,
                editor.file_options().format == rv_engine::FileFormat::Mac,
            );
            let mut bytes = "\n".repeat(newlines).into_bytes();
            bytes.extend_from_slice(report.bytes());
            messages.push(rv_engine::MessageLine::new(
                bytes,
                report.display().to_owned(),
            ));
            editor.report_text_cursor_message_lines(messages.clone());
            Err(editor.message().expect("set error report").to_owned())
        }
    }
}

fn report_set_messages(editor: &mut Editor, messages: &[MessageLine]) {
    if !messages.is_empty() && !messages.iter().any(MessageLine::is_ex_error) {
        editor.report_option_messages(messages.to_vec());
    }
}
fn execute_set_words(
    editor: &mut Editor,
    arguments: &ByteText,
    remaining: &ByteText,
    messages: &mut Vec<rv_engine::MessageLine>,
    mode: SetMode<'_>,
    error_argument: &mut ByteText,
) -> Result<Option<Vec<rv_engine::Effect>>, String> {
    let SetMode {
        name: command_name,
        one_column,
        silence,
    } = mode;
    let hidden = silence != rv_engine::ExSilence::Inherit;
    let target = match command_name {
        "setlocal" | "modeline" => rv_engine::OptionTarget::Local,
        "setglobal" => rv_engine::OptionTarget::Global,
        _ => rv_engine::OptionTarget::Both,
    };
    let original_arguments = arguments;
    let (set_arguments, original_positions) = set_arguments(arguments);
    let arguments = &set_arguments;
    let words = set_words_indexed(arguments, command_name != "modeline");
    if words.is_empty() && command_name != "modeline" && !hidden {
        list_options(editor, messages, target, false, one_column);
    }
    let mut failed_sid_expansion = false;
    let mut start = 0;
    for (word_bytes, end, separated_operator) in words {
        let word = word_bytes.as_str();
        let raw =
            arguments.as_str()[start..end].trim_start_matches(|c: char| c.is_ascii_whitespace());
        start = end;
        let separators = arguments.as_str()[end..]
            .bytes()
            .take_while(u8::is_ascii_whitespace)
            .count();
        *error_argument = crate::text_part(arguments, raw);
        error_argument.push_text(&crate::text_part(
            arguments,
            &arguments.as_str()[end..end + separators],
        ));
        if raw == "termcap" && command_name != "modeline" {
            if !hidden {
                terminal_codes::list(editor, messages, target, one_column);
            }
            continue;
        }
        if word == "all" && command_name != "modeline" {
            if !hidden {
                list_options(editor, messages, target, true, one_column);
            }
            continue;
        }
        if word == "all&" {
            if command_name == "modeline" {
                return Err("E518: Unknown option".into());
            }
            editor.reset_all_options(target)?;
            continue;
        }
        if command_name != "modeline"
            && terminal_codes::execute(
                editor,
                &crate::text_part(arguments, raw),
                &word_bytes,
                messages,
                silence,
            )?
        {
            continue;
        }
        let split = word
            .find(['=', ':', '?', '&', '<', '+', '^', '-', '!'])
            .unwrap_or(word.len());
        let raw_name = &word[..split];
        let Some((prefix, name, def)) = find_set_option(raw_name) else {
            return Err("E518: Unknown option".into());
        };
        if command_name == "modeline"
            && !matches!(
                def.name,
                "ambiwidth"
                    | "autoindent"
                    | "nrformats"
                    | "shiftround"
                    | "smarttab"
                    | "softtabstop"
                    | "autowrite"
                    | "autowriteall"
                    | "backspace"
                    | "binary"
                    | "cpoptions"
                    | "edcompatible"
                    | "endofline"
                    | "esckeys"
                    | "expandtab"
                    | "fileencoding"
                    | "fileencodings"
                    | "fileformat"
                    | "fileformats"
                    | "fileignorecase"
                    | "gdefault"
                    | "history"
                    | "hlsearch"
                    | "ignorecase"
                    | "incsearch"
                    | "isfname"
                    | "isident"
                    | "joinspaces"
                    | "laststatus"
                    | "magic"
                    | "maxmapdepth"
                    | "modeline"
                    | "modelines"
                    | "modifiable"
                    | "modified"
                    | "more"
                    | "number"
                    | "numberwidth"
                    | "paste"
                    | "pastetoggle"
                    | "readonly"
                    | "report"
                    | "ruler"
                    | "scroll"
                    | "shelltemp"
                    | "shiftwidth"
                    | "shortmess"
                    | "showmode"
                    | "smartcase"
                    | "suffixes"
                    | "tabstop"
                    | "textwidth"
                    | "timeout"
                    | "timeoutlen"
                    | "ttimeout"
                    | "ttimeoutlen"
                    | "warn"
                    | "wildchar"
                    | "wildcharm"
                    | "wildignore"
                    | "wildignorecase"
                    | "wildmenu"
                    | "wildmode"
                    | "wrapmargin"
                    | "wrapscan"
            )
        {
            return Err("E520: Not allowed in a modeline".into());
        }
        let suffix = &word[split..];
        if matches!(suffix.as_bytes().first(), Some(b'?' | b'!' | b'&' | b'<'))
            && !matches!(suffix, "?" | "!" | "&" | "&vi" | "&vim" | "<")
        {
            return Err("E488: Trailing characters".into());
        }
        let old = if target == rv_engine::OptionTarget::Global {
            editor.global_option(name)
        } else {
            editor.option(name)
        }
        .expect("declared option")
        .clone();
        if suffix == "?"
            || ((suffix.is_empty() || separated_operator && suffix == "!")
                && prefix == Prefix::Plain
                && !matches!(old, OptionValue::Bool(_)))
        {
            if !hidden {
                emit_option_report(editor, messages, option_report(editor, def, &old));
            }
            continue;
        }
        if suffix == "<" {
            if prefix != Prefix::Plain && !matches!(old, OptionValue::Bool(_)) {
                return Err("E474: Invalid argument".into());
            }
            let value = editor.global_option(name).expect("declared option").clone();
            editor
                .set_option_with_target(name, value, target)
                .map_err(|error| {
                    if def.name == "scroll" || error.starts_with("E487:") {
                        error
                    } else {
                        "E474: Invalid argument".into()
                    }
                })?;
            continue;
        }
        if matches!(suffix, "&" | "&vi" | "&vim") {
            if prefix != Prefix::Plain && !matches!(old, OptionValue::Bool(_)) {
                return Err("E474: Invalid argument".into());
            }
            let default_override = match (def.name, suffix) {
                ("wildchar", "&vi") => Some(OptionValue::Int(5)),
                ("history", "&vi") => Some(OptionValue::Int(0)),
                ("more" | "modeline" | "esckeys", "&vi") => Some(OptionValue::Bool(false)),
                ("backspace" | "fileformats", "&vi") => Some(OptionValue::Str("".into())),
                ("viminfo", "&vi") => Some(OptionValue::Str("".into())),
                ("shortmess", "&vi") => Some(OptionValue::Str("S".into())),
                ("cpoptions", "&vi") => Some(OptionValue::Str(
                    "aAbBcCdDeEfFgHiIjJkKlLmMnoOpPqrRsStuvwWxXyZ$!%*-+<>;".into(),
                )),
                _ => None,
            };
            if let Some(value) = default_override {
                editor.set_option_with_target(name, value, target)?;
            } else {
                editor.reset_option_with_target(name, target)?;
            }
            continue;
        }
        if let OptionValue::Bool(old) = old {
            let value = match suffix {
                "!" => !old,
                "" => match prefix {
                    Prefix::Plain => true,
                    Prefix::No => false,
                    Prefix::Invert => !old,
                },
                _ => return Err("E474: Invalid argument".into()),
            };
            editor.set_option_with_target(name, OptionValue::Bool(value), target)?;
            continue;
        }
        if prefix != Prefix::Plain {
            return Err("E474: Invalid argument".into());
        }
        if let OptionValue::Int(old) = old {
            let mut number = |input: &str| -> Result<i64, String> {
                let raw_value;
                let mut input = input;
                if matches!(def.name, "wildchar" | "wildcharm") {
                    raw_value = crate::text_part(
                        arguments,
                        raw.find(['=', ':']).map_or(input, |at| &raw[at + 1..]),
                    );
                    if let Some(value) =
                        terminal_codes::option_key(editor, &raw_value, messages, silence)
                    {
                        return if value == 0 && def.name == "wildchar" {
                            Err("E474: Invalid argument".into())
                        } else {
                            Ok(value)
                        };
                    }
                    input = raw_value.as_str();
                }
                number_value(input).map_err(|_| "E521: Number required after =".into())
            };
            let value = if suffix.starts_with('=') || suffix.starts_with(':') {
                number(&suffix[1..])?
            } else if let Some(input) = suffix.strip_prefix("+=") {
                old.wrapping_add(number(input)?)
            } else if let Some(input) = suffix.strip_prefix("^=") {
                old.wrapping_mul(number(input)?)
            } else if let Some(input) = suffix.strip_prefix("-=") {
                old.wrapping_sub(number(input)?)
            } else {
                return Err("E474: Invalid argument".into());
            };
            if let Err(error) = editor.set_option_with_target(name, OptionValue::Int(value), target)
            {
                if def.name == "scroll" || error.starts_with("E487:") {
                    return Err(error);
                }
                if matches!(def.name, "history" | "textwidth") {
                    let message = if value < 0 {
                        "E487: Argument must be positive".to_owned()
                    } else {
                        "E474: Invalid argument".to_owned()
                    };
                    return Err(message);
                }
                return Err("E474: Invalid argument".into());
            }
            continue;
        }
        let OptionValue::Str(old) = old else {
            unreachable!("handled option types")
        };
        let suffix_bytes = word_bytes.slice(split..word_bytes.len()).to_bytes();
        let mut value = if matches!(
            def.name,
            "suffixes"
                | "backspace"
                | "wildignore"
                | "isfname"
                | "isident"
                | "fileencodings"
                | "fileformats"
                | "nrformats"
                | "viminfo"
                | "viminfofile"
                | "wildmode"
        ) && ["+=", "^=", "-="]
            .iter()
            .any(|operator| suffix.starts_with(operator))
        {
            string_list::modify(
                old.as_bytes(),
                &suffix_bytes[2..],
                suffix_bytes[0],
                def.name != "fileencodings",
            )
        } else {
            match suffix {
                _ if suffix.starts_with('=') || suffix.starts_with(':') => {
                    suffix_bytes[1..].to_vec()
                }
                _ if suffix.starts_with("+=") => [old.as_bytes(), &suffix_bytes[2..]].concat(),
                _ if suffix.starts_with("^=") => [&suffix_bytes[2..], old.as_bytes()].concat(),
                _ if suffix.starts_with("-=") => {
                    let mut bytes = old.as_bytes().to_vec();
                    let needle = &suffix_bytes[2..];
                    if !needle.is_empty()
                        && let Some(at) =
                            bytes.windows(needle.len()).position(|part| part == needle)
                    {
                        bytes.drain(at..at + needle.len());
                    }
                    bytes
                }
                _ => return Err("E474: Invalid argument".into()),
            }
        };
        if def.name == "pastetoggle" {
            let (encoded, missing_script) = terminal_codes::encode_pastetoggle(
                &ByteText::from_bytes(&value),
                editor.active_startup_script_id(),
            );
            value = encoded;
            if missing_script {
                failed_sid_expansion = true;
                let report = SID_CONTEXT_ERROR.to_owned().into();
                if silence != rv_engine::ExSilence::MessagesAndErrors
                    && !editor.record_global_output_line(&report)
                {
                    messages.push(report);
                }
            }
        }
        if def.expands_environment
            && value.len() <= 4096
            && (suffix.starts_with('=') || suffix.starts_with(':'))
        {
            let leading = value
                .iter()
                .take_while(|byte| matches!(byte, b' ' | b'\t'))
                .count();
            value.drain(..leading);
            if value.iter().any(|byte| matches!(byte, b'$' | b'~')) {
                let original_end = original_positions[end];
                let rest = crate::text_part(
                    original_arguments,
                    original_arguments.as_str()[original_end..].trim_start(),
                );
                let bang = if one_column { "!" } else { "" };
                let modifier = match silence {
                    rv_engine::ExSilence::Inherit => "",
                    rv_engine::ExSilence::Messages => "silent ",
                    rv_engine::ExSilence::MessagesAndErrors => "silent! ",
                };
                let mut continuation = ByteText::from(format!("{modifier}{command_name}{bang} "));
                continuation.push_text(&rest);
                if !failed_sid_expansion
                    && !messages.iter().any(MessageLine::is_ex_error)
                    && !remaining.is_empty()
                {
                    continuation.push_text(&" | ".into());
                    continuation.push_text(remaining);
                }
                return editor
                    .expand_ex_option_with_silence(
                        def.name,
                        std::ffi::OsString::from_vec(value),
                        continuation,
                        std::mem::take(messages),
                        silence,
                        remaining.clone(),
                    )
                    .map(Some);
            }
            value.truncate(4095);
        }
        editor
            .set_option_with_target(
                name,
                OptionValue::Str(std::ffi::OsString::from_vec(value)),
                target,
            )
            .map_err(|error| {
                if ["E21:", "E526:", "E527:", "E528:", "E539:"]
                    .iter()
                    .any(|code| error.starts_with(code))
                {
                    error
                } else {
                    "E474: Invalid argument".into()
                }
            })?;
    }
    if failed_sid_expansion {
        return Err(SID_CONTEXT_ERROR.into());
    }
    if !hidden {
        report_set_messages(editor, messages);
    }
    Ok(None)
}

pub(crate) fn mapping_key_name(text: &str) -> Option<(&str, &str)> {
    terminal_codes::mapping_name(text)
}
pub(crate) fn mapping_special_key(name: &str, simplify: bool) -> Option<rv_engine::Key> {
    terminal_codes::mapping_special(name, simplify)
}
pub(crate) fn display_special_key(name: [u8; 2], modifiers: u8) -> ByteText {
    let code = -i32::from(u16::from_le_bytes(name));
    terminal_codes::command_line_special_key(code, modifiers)
}
