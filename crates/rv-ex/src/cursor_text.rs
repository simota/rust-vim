use rv_engine::{Editor, FilenameCharacters, Line, OptionValue, word_class};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CursorText {
    Word,
    NonWhite,
    Expression,
}

pub(crate) fn under_cursor(editor: &Editor, kind: CursorText) -> Result<Vec<u8>, String> {
    let (row, column) = editor.cursor();
    let line = editor.buffer().line_content(row).expect("cursor line");
    let (start, end) = find_text(line, column, kind).ok_or("E348: No string under cursor")?;
    Ok(read_range(editor, start..end))
}

pub(crate) fn filename_under_cursor(editor: &Editor) -> Result<Vec<u8>, String> {
    let (row, column) = editor.cursor();
    let line = editor.buffer().line_content(row).expect("cursor line");
    let Some(OptionValue::Str(value)) = editor.option("isfname") else {
        unreachable!("isfname option");
    };
    let filenames = FilenameCharacters::parse(value)?;

    let mut start = column;
    loop {
        let byte = line
            .native_byte_at(start)
            .ok_or("E446: No file name under cursor")?;
        if filenames.contains(u32::from(byte)) {
            break;
        }
        start = line
            .native_next_byte(start)
            .expect("next filename scan position");
    }
    while let Some((at, byte)) = line.native_byte_before(start) {
        let head = line.native_head(at).expect("filename scan position");
        if head == at && !filenames.contains(u32::from(byte)) && !is_url_separator(line, at) {
            break;
        }
        start = head;
    }

    let mut end = start;
    let mut in_scheme = true;
    let mut is_url = false;
    while let Some(byte) = line.native_byte_at(end) {
        let escaped_space = byte == b'\\' && line.native_byte_at(end + 1) == Some(b' ');
        if !(filenames.contains(u32::from(byte))
            || escaped_space
            || is_url_separator(line, end)
            || is_url && b":?&=".contains(&byte))
        {
            break;
        }
        if byte.is_ascii_alphabetic() {
            is_url |= in_scheme && is_url_separator(line, end + 1);
        } else {
            in_scheme = false;
        }
        let next = end + usize::from(byte == b'\\');
        end = line.native_next_byte(next).unwrap_or(next);
    }
    if end == start {
        return Err(String::new());
    }
    let mut value = read_range(editor, start..end);
    if value.len() > 2
        && value.last().is_some_and(|byte| b".,:;!".contains(byte))
        && value[value.len() - 2] != b'.'
    {
        value.pop();
    }
    Ok(value)
}

fn is_url_separator(line: Line<'_>, at: usize) -> bool {
    line.native_byte_at(at) == Some(b':')
        && matches!(line.native_byte_at(at + 1), Some(b'/' | b'\\'))
        && line.native_byte_at(at + 1) == line.native_byte_at(at + 2)
}

fn read_range(editor: &Editor, range: Range<usize>) -> Vec<u8> {
    let mut position = editor
        .window(editor.active_window_id())
        .expect("active window")
        .cursor();
    let buffer = editor.buffer();
    position.byte = range.start;
    let start = buffer
        .native_position(position)
        .expect("start of cursor text");
    position.byte = range.end;
    let end = buffer
        .native_position(position)
        .expect("end of cursor text");
    let mut value = buffer
        .native_byte_text(start..end)
        .expect("cursor text in buffer")
        .to_bytes();
    // Vim's in-memory line uses LF to represent a NUL read from the file.
    for byte in &mut value {
        if *byte == 0 {
            *byte = b'\n';
        }
    }
    value
}

struct Character {
    ascii: Option<u8>,
    class: u32,
}

fn character_at(line: Line<'_>, at: usize) -> Option<Character> {
    let (value, scalar_end) = line.native_character(at)?;
    Some(Character {
        ascii: (value < 128 && scalar_end == at + 1).then_some(value as u8),
        class: if line.raw_byte_at(at) == Some(0xa0) {
            1
        } else {
            char::from_u32(value).map_or(2, word_class)
        },
    })
}

fn find_text(line: Line<'_>, cursor: usize, kind: CursorText) -> Option<(usize, usize)> {
    let expression = kind == CursorText::Expression;
    let prefer_keyword = kind != CursorText::NonWhite;
    // Word and expression expansion prefer an identifier, then try non-white text.
    let (selected, keyword, selected_class, closing_bracket) = [true, false]
        .into_iter()
        .filter(|keyword| !keyword || prefer_keyword)
        .find_map(|keyword| {
            let mut at = cursor;
            while let Some(c) = character_at(line, at) {
                if expression && c.ascii == Some(b']') {
                    return Some((at, keyword, word_class('a'), true));
                }
                if c.class >= if keyword { 2 } else { 1 } {
                    return Some((at, keyword, c.class, false));
                }
                at = line.native_next_byte(at)?;
            }
            None
        })?;

    let mut start = selected;
    let mut brackets = usize::from(closing_bracket);
    while let Some(previous) = line.native_previous_byte(start) {
        let c = character_at(line, previous)?;
        if c.class == selected_class || (!prefer_keyword && c.class != 0) {
            start = previous;
        } else if expression
            && previous > 0
            && let Some(first) = expression_item(line, previous, c.ascii, &mut brackets, false)
        {
            start = first;
        } else {
            break;
        }
    }

    let start_class = character_at(line, start)?.class;
    let mut end = start;
    brackets = 0;
    while let Some(c) = character_at(line, end) {
        let last = if (keyword && c.class == start_class) || (!keyword && c.class != 0) {
            end
        } else if expression
            && end <= cursor
            && let Some(last) = expression_item(line, end, c.ascii, &mut brackets, true)
        {
            // Only separators at or before the original cursor can extend the expression.
            last
        } else {
            break;
        };
        end = line.native_next_byte(last)?;
    }
    Some((start, end))
}

fn expression_item(
    line: Line<'_>,
    at: usize,
    byte: Option<u8>,
    brackets: &mut usize,
    forward: bool,
) -> Option<usize> {
    let (open, close) = if forward { (b'[', b']') } else { (b']', b'[') };
    if byte == Some(open) {
        *brackets += 1;
    }
    if *brackets > 0 {
        *brackets -= usize::from(byte == Some(close));
        return Some(at);
    }
    match (byte, forward) {
        (Some(b'.'), _) => Some(at),
        (Some(b'-'), true) if character_at(line, at + 1)?.ascii == Some(b'>') => Some(at + 1),
        (Some(b'>'), false) if character_at(line, at - 1)?.ascii == Some(b'-') => Some(at - 1),
        _ => None,
    }
}
