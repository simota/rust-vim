use rv_engine::{ByteText, Editor, MessageLine};

pub(super) fn execute(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    input: &str,
    source: &ByteText,
    messages: &mut Vec<MessageLine>,
    silence: rv_engine::ExSilence,
) -> Result<(), String> {
    let range = crate::address::resolve(editor, &command.range, source)
        .map_err(|error| super::report_command_error(editor, messages, error))?;
    let offset = command.arguments.as_ptr() as usize - input.as_ptr() as usize;
    let arguments = unquote(&crate::text_part(source, command.arguments).to_bytes());
    let mut rest = arguments.as_slice();
    let last = range.last.max(1);
    let mut lines = range.first.max(1) - 1..last;
    let digits = rest.iter().take_while(|byte| byte.is_ascii_digit()).count();
    if digits > 0 {
        let count = rest[..digits].iter().fold(0_usize, |count, digit| {
            count
                .saturating_mul(10)
                .saturating_add(usize::from(digit - b'0'))
        });
        if count == 0 {
            return Err(super::report_source_command_error(
                editor,
                messages,
                "E939: Positive count required".into(),
                &crate::text_part(source, &input[..offset + command.arguments.len()]),
            ));
        }
        lines = last - 1
            ..(last - 1)
                .saturating_add(count)
                .min(editor.buffer().line_count());
        rest = trim_space(&rest[digits..]);
    }
    let mut numbered = matches!(command.command.name, "number" | "#");
    let mut list = command.command.name == "list";
    while let [flag @ (b'l' | b'p' | b'#'), tail @ ..] = rest {
        numbered |= *flag == b'#';
        list |= *flag == b'l';
        rest = trim_space(tail);
    }
    if !matches!(rest.first(), None | Some(b'"' | b'|')) {
        let mut error = ByteText::from("E488: Trailing characters: ");
        error.push_text(&ByteText::from_bytes(rest));
        let mut command_text = crate::text_part(source, &input[..offset]);
        command_text.push_text(&ByteText::from_bytes(&arguments));
        return Err(super::report_source_command_error(
            editor,
            messages,
            error,
            &command_text,
        ));
    }
    editor.execute_print_with_silence(
        lines,
        numbered,
        list,
        messages,
        silence != rv_engine::ExSilence::Inherit,
    )
}

fn trim_space(bytes: &[u8]) -> &[u8] {
    let first = bytes
        .iter()
        .take_while(|&&byte| matches!(byte, b' ' | b'\t'))
        .count();
    &bytes[first..]
}

fn unquote(bytes: &[u8]) -> Vec<u8> {
    let mut result = Vec::with_capacity(bytes.len());
    let mut bytes = bytes.iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        if byte == 0x16 || (byte == b'\\' && matches!(bytes.peek(), Some(b'|' | b'"' | b'\n'))) {
            result.extend(bytes.next());
        } else {
            result.push(byte);
        }
    }
    result
}
