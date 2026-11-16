#[path = "case_data.rs"]
mod data;

#[derive(Clone, Copy)]
pub(super) enum Case {
    Upper,
    Lower,
}
impl Case {
    pub(super) fn convert(self, character: char) -> char {
        let table = match self {
            Self::Upper => data::UPPER,
            Self::Lower => data::LOWER,
        };
        let code = character as u32;
        let index = table.partition_point(|&(first, _, _, _)| first <= code);
        if index == 0 {
            return character;
        }
        let (first, last, step, offset) = table[index - 1];
        if code > last || !(code - first).is_multiple_of(step) {
            return character;
        }
        char::from_u32((i64::from(code) + i64::from(offset)) as u32)
            .expect("fixed Native case scalar")
    }
}

#[derive(Default)]
pub(super) struct State {
    one: Option<Case>,
    all: Option<Case>,
}
impl State {
    pub(super) fn control(&mut self, control: char) {
        match control {
            'u' => self.one = Some(Case::Upper),
            'l' => self.one = Some(Case::Lower),
            'U' => self.all = Some(Case::Upper),
            'L' => self.all = Some(Case::Lower),
            'e' | 'E' => {
                self.one = None;
                self.all = None;
            }
            _ => unreachable!("replacement case control"),
        }
    }
    pub(super) fn append(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        capture: bool,
    ) {
        self.append_mode(output, text, capture, false);
    }
    pub(super) fn append_string(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        capture: bool,
    ) {
        self.append_mode(output, text, capture, true);
    }
    pub(super) fn append_quoted(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        string_mode: bool,
    ) {
        let end = super::replacement_unit_end(text, 0);
        let head = char::from(text.to_bytes()[0]).to_string().into();
        self.append_literal(output, &head, string_mode);
        output.push_text(&text.slice(end..text.len()));
    }
    fn append_literal(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        string_mode: bool,
    ) {
        let mut at = 0;
        while at < text.len() {
            let end = super::native_string_step(text, at).expect("literal unit");
            let first_end = super::replacement_unit_end(text, at);
            let mode = self.one.take().or(self.all);
            if let Some((value, _)) = text.raw_utf8_at(at) {
                let converted = char::from_u32(value)
                    .map_or(value, |c| mode.map_or(c, |mode| mode.convert(c)) as u32);
                append_native(output, converted);
            } else {
                let c = text.as_str()[at..].chars().next().unwrap();
                let c = mode.map_or(c, |mode| mode.convert(c));
                write(output, &c.to_string().into(), string_mode);
            }
            output.push_text(&text.slice(first_end..end));
            at = end;
        }
    }
    fn append_mode(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        capture: bool,
        string_mode: bool,
    ) {
        if !capture {
            self.append_literal(output, text, string_mode);
            return;
        }
        let mut previous = false;
        let mut characters = text.as_str().char_indices().peekable();
        while let Some((at, c)) = characters.next() {
            let alias = capture.then(|| text.raw_utf8_at(at)).flatten();
            if let Some((value, length)) = alias {
                for _ in 1..length / 2 {
                    characters.next().expect("raw UTF8 unit");
                }
                let mode = self.one.take().or(self.all);
                let converted = char::from_u32(value)
                    .map_or(value, |c| mode.map_or(c, |mode| mode.convert(c)) as u32);
                append_native(output, converted);
            } else {
                let skip = if capture && !string_mode {
                    matches!(c, '\n' | '\r' | '\\')
                } else {
                    previous && rv_core::is_composing(c)
                };
                if !skip && let Some(mode) = self.one.take().or(self.all) {
                    write(output, &mode.convert(c).to_string().into(), string_mode);
                } else {
                    let scalar = if capture && text.raw_byte_at(at).is_some() {
                        c.to_string().into()
                    } else {
                        text.slice(at..at + c.len_utf8())
                    };
                    write(output, &scalar, string_mode);
                }
            }
            previous = true;
        }
    }
}

fn append_native(output: &mut rv_core::ByteText, mut value: u32) {
    if let Some(c) = char::from_u32(value) {
        output.push(c);
        return;
    }
    let length = match value {
        0..=0xffff => 3,
        0x10000..=0x1fffff => 4,
        0x200000..=0x3ffffff => 5,
        _ => 6,
    };
    let mut bytes = [0; 6];
    for at in (1..length).rev() {
        bytes[at] = 0x80 | (value as u8 & 63);
        value >>= 6;
    }
    bytes[0] = ((0xffu16 << (8 - length)) as u8) | value as u8;
    output.push_bytes(&bytes[..length]);
}

fn write(output: &mut rv_core::ByteText, text: &rv_core::ByteText, string_mode: bool) {
    if string_mode {
        output.push_text(text);
    } else {
        write_quoted(output, text);
    }
}

// Native regsub quotes physical CR/backslash before the final line-splitting pass.
fn write_quoted(output: &mut rv_core::ByteText, text: &rv_core::ByteText) {
    match text.as_str().chars().next().expect("replacement scalar") {
        '\n' => output.push('\r'),
        '\0' => output.push('\n'),
        '\r' | '\\' => {
            output.push('\\');
            output.push_text(text);
        }
        _ => output.push_text(text),
    }
}

pub(super) fn finish(text: rv_core::ByteText) -> rv_core::ByteText {
    let mut output = rv_core::ByteText::from("");
    let mut characters = text.as_str().char_indices().peekable();
    while let Some((mut at, mut c)) = characters.next() {
        if c == '\0' {
            break;
        }
        let quoted = c == '\\' && characters.peek().is_some_and(|&(_, c)| c != '\0');
        if quoted {
            (at, c) = characters.next().unwrap();
        }
        if c == '\r' && !quoted {
            output.push('\n');
        } else if c == '\n' {
            output.push('\0');
        } else {
            output.push_text(&text.slice(at..at + c.len_utf8()));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;
    use rv_core::ByteText;

    #[test]
    fn captured_native_utf8_values_are_reencoded_without_proxy_characters() {
        for (raw, expected) in [
            (b"\xe0\x81\x81".as_slice(), b"A".as_slice()),
            (b"\xf8\x80\x80\x81\x81", b"A"),
            (b"\xed\xa0\x80", b"\xed\xa0\x80"),
            (b"\xf8\x84\x90\x80\x80", b"\xf4\x90\x80\x80"),
        ] {
            let mut output = ByteText::from("");
            State::default().append(&mut output, &ByteText::from_bytes(raw), true);
            assert_eq!(output.to_bytes(), expected, "{raw:?}");
        }
    }

    #[test]
    fn captured_native_values_use_the_fixed_case_table() {
        for (raw, expected) in [
            (b"\xe0\x81\x81".as_slice(), b"a".as_slice()),
            (b"\xe0\x8e\x91", b"\xce\xb1"),
        ] {
            let mut state = State::default();
            state.control('L');
            let mut output = ByteText::from("");
            state.append(&mut output, &ByteText::from_bytes(raw), true);
            assert_eq!(output.to_bytes(), expected);
        }
    }
}
