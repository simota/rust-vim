use rv_engine::{Editor, is_composing, word_class};

struct Character {
    byte: usize,
    ascii: Option<char>,
    class: u32,
}

pub(crate) fn under_cursor(editor: &Editor) -> Result<Vec<u8>, String> {
    let (row, col) = editor.cursor();
    let buffer = editor.buffer();
    let line = buffer.line_content(row).expect("cursor line");
    let mut characters = Vec::new();
    for (byte, c) in line.char_indices() {
        let raw = line.raw_byte_at(byte);
        let native_value = line.raw_utf8_at(byte);
        if !characters.is_empty() && is_composing(c) {
            continue;
        }
        let class = match (raw, native_value) {
            (_, Some((value, _))) if char::from_u32(value).is_none() => 2,
            (Some(0xa0), None) => 1,
            (None, None) if c == '\0' => 1,
            _ => word_class(c),
        };
        characters.push(Character {
            byte,
            ascii: (raw.is_none() && c.is_ascii()).then_some(c),
            class,
        });
    }

    let (first, last) = expression(&characters, col).ok_or("E348: No string under cursor")?;
    let first = characters[first].byte;
    let last = characters.get(last).map_or(line.len_bytes(), |c| c.byte);
    let mut position = editor
        .window(editor.active_window_id())
        .expect("active window")
        .cursor();
    position.byte = 0;
    let line_start = buffer.pos_to_byte(position).expect("cursor line start");
    let mut value = buffer
        .byte_text(line_start + first..line_start + last)
        .to_bytes();
    // Vim's in-memory line uses LF to represent a NUL read from the file.
    for byte in &mut value {
        if *byte == 0 {
            *byte = b'\n';
        }
    }
    Ok(value)
}

fn expression(characters: &[Character], cursor_byte: usize) -> Option<(usize, usize)> {
    let cursor = characters.partition_point(|c| c.byte < cursor_byte);
    // Prefer an identifier to the right, then fall back to non-white text.
    let (selected, keyword) = [true, false].into_iter().find_map(|keyword| {
        characters[cursor..]
            .iter()
            .position(|c| c.ascii == Some(']') || c.class >= if keyword { 2 } else { 1 })
            .map(|offset| (cursor + offset, keyword))
    })?;
    let closing_bracket = characters[selected].ascii == Some(']');
    let selected_class = if closing_bracket {
        word_class('a')
    } else {
        characters[selected].class
    };

    let mut start = selected;
    let mut brackets = usize::from(closing_bracket);
    while start > 0 {
        let previous = start - 1;
        if characters[previous].class == selected_class {
            start = previous;
        } else if previous == 0 {
            break;
        } else if let Some(first) = expression_item(characters, previous, &mut brackets, false) {
            start = first;
        } else {
            break;
        }
    }

    let start_class = characters[start].class;
    let mut end = start;
    brackets = 0;
    // Only a separator at or before the original cursor can extend the expression.
    while let Some(c) = characters.get(end) {
        if (keyword && c.class == start_class) || (!keyword && c.class != 0) {
            end += 1;
        } else if c.byte <= cursor_byte
            && let Some(last) = expression_item(characters, end, &mut brackets, true)
        {
            end = last + 1;
        } else {
            break;
        }
    }
    Some((start, end))
}

fn expression_item(
    characters: &[Character],
    at: usize,
    brackets: &mut usize,
    forward: bool,
) -> Option<usize> {
    let (open, close) = if forward { ('[', ']') } else { (']', '[') };
    let c = characters[at].ascii;
    if c == Some(open) {
        *brackets += 1;
    }
    if *brackets > 0 {
        *brackets -= usize::from(c == Some(close));
        return Some(at);
    }
    if c == Some('.') {
        return Some(at);
    }

    let hyphen = if forward { at } else { at.checked_sub(1)? };
    let left = &characters[hyphen];
    let right = characters.get(hyphen + 1)?;
    (left.ascii == Some('-') && right.ascii == Some('>') && left.byte + 1 == right.byte)
        .then_some(if forward { at + 1 } else { hyphen })
}
