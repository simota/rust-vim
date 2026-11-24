use rv_engine::{Editor, Line, word_class};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CursorText {
    Word,
    NonWhite,
    Expression,
}

pub(crate) fn under_cursor(editor: &Editor, kind: CursorText) -> Result<Vec<u8>, String> {
    let mut position = editor
        .window(editor.active_window_id())
        .expect("active window")
        .cursor();
    let buffer = editor.buffer();
    let line = buffer.line_content(position.line).expect("cursor line");
    let (start, end) =
        find_text(line, position.byte, kind).ok_or("E348: No string under cursor")?;

    position.byte = start;
    let start = buffer
        .native_position(position)
        .expect("start of cursor text");
    position.byte = end;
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
    Ok(value)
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
