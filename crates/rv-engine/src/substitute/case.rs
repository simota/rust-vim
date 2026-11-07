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
        if self.one.is_none() && self.all.is_none() {
            output.push_text(text);
            return;
        }
        let mut previous = false;
        for (at, c) in text.as_str().char_indices() {
            let skip = if capture {
                matches!(c, '\n' | '\r' | '\\')
            } else {
                previous && rv_core::is_composing(c)
            };
            if skip {
                output.push_text(&text.slice(at..at + c.len_utf8()));
            } else if let Some(mode) = self.one.take().or(self.all) {
                output.push(mode.convert(c));
            } else {
                output.push_text(&text.slice(at..at + c.len_utf8()));
            }
            previous = true;
        }
    }
}
