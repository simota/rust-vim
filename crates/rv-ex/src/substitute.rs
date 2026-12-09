use rv_engine::{
    ByteText, Editor, ExSilence, normalize_search_pattern_text_with_magic,
    replacement_byte_delimiter, search_pattern_byte_delimiter, search_pattern_end_with_magic,
};
use std::ops::Range;

pub(super) enum Failure {
    InvalidCommand(String),
    Execution(String),
}

impl From<String> for Failure {
    fn from(message: String) -> Self {
        Self::InvalidCommand(message)
    }
}

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    source: &rv_engine::ByteText,
    silence: ExSilence,
    whole: bool,
) -> Result<(), Failure> {
    let range = crate::address::resolve(editor, &command.range, source).map_err(|message| {
        if message == crate::LINE_OUT_OF_RANGE {
            report_error(editor, "E16: Invalid range".into())
        } else {
            message
        }
    })?;
    if command.force {
        return Err(Failure::InvalidCommand(
            "この置換コマンドに!は指定できません".into(),
        ));
    }
    let Fields {
        pattern,
        replacement,
        tail,
        use_search_pattern,
    } = parse_fields(editor, command, source)?;
    let mut rest = tail.as_str();
    let reuse_replacement = replacement
        .as_ref()
        .is_some_and(|field| field.as_str() == "%")
        && editor.cpoptions_contains(b'/');
    let empty_replacement = if reuse_replacement {
        let Some(previous) = editor.previous_substitute_replacement() else {
            return Err(report_error(
                editor,
                "E33: No previous substitute regular expression".into(),
            )
            .into());
        };
        previous.is_empty()
    } else {
        replacement.as_ref().is_some_and(ByteText::is_empty)
    };
    if pattern
        .as_ref()
        .is_some_and(|field| field.as_str() == r"\n")
        && command.terminator.is_none()
        && empty_replacement
        && matches!(rest, "" | "g" | "p" | "l" | "#")
    {
        return editor
            .substitute_join_with_silence(range.first.max(1) - 1..range.last.max(1), rest, silence)
            .map_err(Failure::Execution);
    }
    // `&` reads the flags that each :global step stores for the next one.
    let keeps_flags = rest.starts_with('&');
    let mut options = if let Some(flags) = rest.strip_prefix('&') {
        rest = flags;
        editor.previous_substitute_options()
    } else {
        editor.default_substitute_options()
    };
    options.use_search_pattern = use_search_pattern;
    options.silence = silence;
    options.keep_end_column =
        pattern.is_none() && replacement.is_none() && editor.cursor_prefers_line_end();
    while let Some(c) = rest.chars().next() {
        match c {
            'g' => options.global = !options.global,
            'c' => options.confirm = !options.confirm,
            'r' => options.use_last_pattern = true,
            'e' => options.suppress_error = !options.suppress_error,
            'i' => options.ignore_case = Some(true),
            'I' => options.ignore_case = Some(false),
            'n' => options.count_only = true,
            'p' => options.print = true,
            '#' => {
                options.print = true;
                options.numbered = true;
            }
            'l' => {
                options.print = true;
                options.list = true;
            }
            _ => break,
        }
        rest = &rest[c.len_utf8()..];
    }
    if command.command.name == "~" {
        options.use_last_pattern = true;
    }
    if options.count_only {
        options.confirm = false;
    }
    editor
        .prepare_substitute_text(
            replacement.as_ref().filter(|_| !reuse_replacement),
            options.clone(),
        )
        .map_err(|message| report_error(editor, message))?;
    rest = rest.trim_start_matches([' ', '\t']);
    let count_len = rest.bytes().take_while(u8::is_ascii_digit).count();
    let mut lines = Some(range.first.max(1) - 1..range.last.max(1));
    if count_len != 0 {
        let count = rest[..count_len].bytes().fold(0_isize, |count, digit| {
            count
                .saturating_mul(10)
                .saturating_add(isize::from(digit - b'0'))
        });
        if count == 0 && !options.suppress_error {
            return Err(report_error(editor, "E939: Positive count required".into()).into());
        }
        let after = range.last.max(1);
        let first = after - 1;
        let end = (after as isize).wrapping_add(count - 1);
        lines = (end >= 0).then(|| first..(end as usize).min(editor.buffer().line_count()));
        rest = rest[count_len..].trim_start_matches([' ', '\t']);
    }
    if !rest.is_empty() {
        let start = tail.len() - rest.len();
        let after_arguments = command.arguments.as_ptr() as usize
            - source.as_str().as_ptr() as usize
            + command.arguments.len();
        let mut bytes = b"E488: Trailing characters: ".to_vec();
        bytes.extend(tail.slice(start..tail.len()).to_bytes());
        bytes.extend(source.slice(after_arguments..source.len()).to_bytes());
        let display = rv_engine::format_native_message(&bytes, false);
        let line = rv_engine::MessageLine::new(bytes, display.display().to_owned());
        let message = line.text().to_owned();
        editor.report_text_cursor_message_lines(vec![line]);
        return Err(message.into());
    }
    // A cursor-line :s that is a whole command may be a :global step.
    let global_step = (whole
        && !keeps_flags
        && command.range == crate::RangeSpec::Default
        && count_len == 0
        && command.terminator.is_none()
        && !command.keep_marks
        && command.command.name == "substitute")
        .then_some(source);
    match lines {
        Some(lines) => editor
            .substitute_command_bytes(lines, pattern.as_ref(), None, options, global_step)
            .inspect_err(|message| {
                crate::address::report_error(editor, message);
            }),
        None => editor
            .substitute_without_lines_bytes(pattern.as_ref(), None, options)
            .inspect_err(|message| {
                crate::address::report_error(editor, message);
                if command.terminator == Some('|') {
                    editor.preserve_ex_command_register();
                }
            }),
    }
    .map_err(Failure::Execution)
}

struct Fields {
    pattern: Option<ByteText>,
    replacement: Option<ByteText>,
    tail: ByteText,
    use_search_pattern: bool,
}

pub(super) fn replacement_delimiter(text: &str, delimiter: char) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((at, c)) = chars.next() {
        if c == delimiter {
            return Some(at);
        }
        if c == '\\' {
            chars.next();
        }
    }
    None
}

fn parse_fields(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    source: &ByteText,
) -> Result<Fields, String> {
    let input = command.arguments;
    if command.command.name == "substitute"
        && input
            .as_bytes()
            .first()
            .is_some_and(|byte| !byte.is_ascii())
    {
        let bytes = crate::text_part(source, input).to_bytes();
        let fields = byte_fields(&bytes, editor.magic());
        return Ok(Fields {
            pattern: Some(ByteText::from_bytes(&bytes[fields.pattern])),
            replacement: Some(ByteText::from_bytes(&bytes[fields.replacement])),
            tail: ByteText::from_bytes(&bytes[fields.tail..]),
            use_search_pattern: false,
        });
    }
    let mut rest = input;
    let mut pattern = None;
    let mut replacement = None;
    let mut use_search_pattern = false;
    if command.command.name == "substitute"
        && let Some(delimiter) = input
            .chars()
            .next()
            .filter(|c| !" \t0123456789cegriIp|\"".contains(*c))
    {
        let delimiter = if delimiter == '\\' {
            let delimiter = input[1..]
                .chars()
                .next()
                .filter(|c| matches!(c, '/' | '?' | '&'))
                .ok_or_else(|| {
                    report_error(editor, r"E10: \ should be followed by /, ? or &".into())
                })?;
            use_search_pattern = delimiter != '&';
            rest = &input[2..];
            delimiter
        } else {
            if delimiter.is_ascii_alphabetic() {
                return Err(report_error(
                    editor,
                    "E146: Regular expressions can't be delimited by letters".into(),
                ));
            }
            let start = delimiter.len_utf8();
            let end = search_pattern_end_with_magic(input, start, delimiter, editor.magic())
                .unwrap_or(input.len() + delimiter.len_utf8());
            pattern = Some(&input[start..end - delimiter.len_utf8()]);
            rest = input.get(end..).unwrap_or("");
            delimiter
        };
        let close = replacement_delimiter(rest, delimiter);
        replacement = Some(close.map_or(rest, |end| &rest[..end]));
        rest = close.map_or("", |end| &rest[end + delimiter.len_utf8()..]);
    }
    if source.has_raw_bytes() {
        let mut other_arguments = crate::text_part(source, &input[..input.len() - rest.len()]);
        for field in [replacement, pattern]
            .into_iter()
            .flatten()
            .filter(|field| !field.is_empty())
        {
            let at = field.as_ptr() as usize - input.as_ptr() as usize;
            other_arguments.replace_range(at..at + field.len(), &rv_engine::ByteText::default());
        }
        if other_arguments.has_raw_bytes() {
            return Err("置換引数の原バイト処理は未対応です".into());
        }
    }
    let pattern = pattern.map(|pattern| {
        let pattern = crate::text_part(source, pattern);
        if input.starts_with('?') {
            normalize_search_pattern_text_with_magic(&pattern, false, editor.magic())
        } else {
            pattern
        }
    });
    Ok(Fields {
        pattern,
        replacement: replacement.map(|field| crate::text_part(source, field)),
        tail: crate::text_part(source, rest),
        use_search_pattern,
    })
}

pub(super) struct ByteFields {
    pattern: Range<usize>,
    replacement: Range<usize>,
    pub(super) tail: usize,
}

pub(super) fn byte_fields(bytes: &[u8], magic: bool) -> ByteFields {
    let delimiter = bytes[0];
    let pattern_text = ByteText::from_bytes(&bytes[1..]);
    let pattern_end = search_pattern_byte_delimiter(&pattern_text, delimiter, magic)
        .map(|end| end + 1)
        .unwrap_or(bytes.len());
    let replacement_start = (pattern_end + 1).min(bytes.len());
    let replacement_text = ByteText::from_bytes(&bytes[replacement_start..]);
    let replacement_end = replacement_byte_delimiter(&replacement_text, delimiter)
        .map_or(bytes.len(), |offset| replacement_start + offset);
    ByteFields {
        pattern: 1..pattern_end,
        replacement: replacement_start..replacement_end,
        tail: (replacement_end + 1).min(bytes.len()),
    }
}

// An Ex separator must start at a representable boundary in the borrowed input.
pub(super) fn internal_byte_boundary(text: &ByteText, native: usize) -> Option<usize> {
    let mut offset = 0;
    for (at, c) in text.as_str().char_indices() {
        if offset >= native {
            return (offset == native).then_some(at);
        }
        offset += if text.raw_byte_at(at).is_some() {
            1
        } else {
            c.len_utf8()
        };
    }
    (offset == native).then_some(text.len())
}

fn report_error(editor: &mut Editor, message: String) -> String {
    crate::address::report_error(editor, &message);
    message
}
