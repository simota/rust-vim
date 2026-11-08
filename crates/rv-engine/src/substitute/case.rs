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
    fn append_mode(
        &mut self,
        output: &mut rv_core::ByteText,
        text: &rv_core::ByteText,
        capture: bool,
        string_mode: bool,
    ) {
        let mut previous = false;
        let mut characters = text.as_str().char_indices().peekable();
        while let Some((at, c)) = characters.next() {
            let alias = capture
                && matches!(text.raw_byte_at(at), Some(0xc0 | 0xc1))
                && characters.peek().is_some_and(|&(next, _)| {
                    text.raw_byte_at(next)
                        .is_some_and(|byte| (0x80..=0xbf).contains(&byte))
                });
            if alias {
                let first = text.raw_byte_at(at).unwrap();
                let (next, _) = characters.next().unwrap();
                let second = text.raw_byte_at(next).unwrap();
                let c = char::from(((first & 1) << 6) | (second & 63));
                let converted = self
                    .one
                    .take()
                    .or(self.all)
                    .map_or(c, |mode| mode.convert(c));
                output.push(converted);
            } else {
                let skip = if capture && !string_mode {
                    matches!(c, '\n' | '\r' | '\\')
                } else {
                    previous && rv_core::is_composing(c)
                };
                if !skip && let Some(mode) = self.one.take().or(self.all) {
                    write(output, &mode.convert(c).to_string().into(), string_mode);
                } else {
                    let scalar = if capture && string_mode && text.raw_byte_at(at).is_some() {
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
