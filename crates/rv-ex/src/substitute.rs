use rv_engine::{Editor, SubstituteOptions, search_pattern_end};

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), String> {
    let range = crate::address::resolve(editor, &command.range)?;
    if command.force {
        return Err("この置換コマンドに!は指定できません".into());
    }
    let input = command.arguments;
    let mut rest = input;
    let mut pattern = None;
    let mut replacement = None;
    let mut use_search_pattern = false;
    if command.command.name == "substitute"
        && let Some(delimiter) = input
            .chars()
            .next()
            .filter(|c| !"0123456789cegriIp|\"".contains(*c))
    {
        let delimiter = if delimiter == '\\' {
            let delimiter = input[1..]
                .chars()
                .next()
                .filter(|c| matches!(c, '/' | '?' | '&'))
                .ok_or("置換のbackslashの後には/か?か&が必要です")?;
            use_search_pattern = delimiter != '&';
            rest = &input[2..];
            delimiter
        } else {
            if delimiter.is_alphanumeric() || delimiter.is_whitespace() {
                return Err("置換の区切り文字が不正です".into());
            }
            let start = delimiter.len_utf8();
            let end = search_pattern_end(input, start, delimiter)
                .unwrap_or(input.len() + delimiter.len_utf8());
            pattern = Some(&input[start..end - delimiter.len_utf8()]);
            rest = input.get(end..).unwrap_or("");
            delimiter
        };
        let mut chars = rest.char_indices();
        let mut close = None;
        while let Some((at, c)) = chars.next() {
            if c == '\\' {
                chars.next();
            } else if c == delimiter {
                close = Some(at);
                break;
            }
        }
        replacement = Some(close.map_or(rest, |end| &rest[..end]));
        rest = close.map_or("", |end| &rest[end + delimiter.len_utf8()..]);
    }
    if pattern == Some(r"\n")
        && command.terminator.is_none()
        && replacement == Some("")
        && matches!(rest, "" | "g" | "p" | "l" | "#")
    {
        return editor.substitute_join(range.first.max(1) - 1..range.last.max(1), rest);
    }
    let mut options = if let Some(flags) = rest.strip_prefix('&') {
        rest = flags;
        editor.previous_substitute_options()
    } else {
        SubstituteOptions::default()
    };
    options.use_search_pattern = use_search_pattern;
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
    editor.prepare_substitute(replacement, options.clone())?;
    rest = rest.trim_start_matches([' ', '\t']);
    let count_len = rest.bytes().take_while(u8::is_ascii_digit).count();
    let mut first = range.first.max(1) - 1;
    let mut end = range.last.max(1);
    if count_len != 0 {
        let count = rest[..count_len]
            .parse::<usize>()
            .map_err(|_| "置換件数が大きすぎます")?;
        if count == 0 && !options.suppress_error {
            return Err("置換件数は正の数にしてください".into());
        }
        first = end - 1;
        end = first
            .saturating_add(count)
            .min(editor.buffer().line_count());
        rest = rest[count_len..].trim_start_matches([' ', '\t']);
    }
    if !rest.is_empty() {
        return Err("置換に余分な引数があります".into());
    }
    editor.substitute(first..end, pattern, None, options)
}
