//! Vim 8.2.3995 utf_class_buf/emoji_allの分類区間を基準にした既定文字クラス。
//! 分類表の出典とライセンスは docs/third-party.md と licenses/Vim.txt を参照。
use rv_core::{Buffer, Line, Pos};

pub use rv_core::word_class;

const EMPTY: u32 = u32::MAX;
struct Walker<'a> {
    buffer: &'a Buffer,
    line: usize,
    /// `buffer.line_content(line)`, kept so each step does not slice the
    /// rope again; long lines made that cost proportional to their length.
    text: Option<Line<'a>>,
    byte: usize,
    past_end: bool,
    big: bool,
}
impl<'a> Walker<'a> {
    fn new(buffer: &'a Buffer, pos: Pos) -> Self {
        Self {
            buffer,
            line: pos.line,
            text: buffer.line_content(pos.line),
            byte: pos.byte,
            past_end: false,
            big: false,
        }
    }
    fn at_operator(buffer: &'a Buffer, pos: Pos) -> Self {
        let mut walker = Self::new(buffer, pos);
        walker.past_end = true;
        walker
    }
    fn set_line(&mut self, line: usize) {
        self.line = line;
        self.text = self.buffer.line_content(line);
    }
    fn step(&mut self, forward: bool) -> bool {
        let text = self.text.expect("walker line");
        if forward {
            if let Some(next) = text.editing_next_boundary(self.byte) {
                if next == text.len_bytes()
                    && !self.past_end
                    && self.line + 1 == self.buffer.line_count()
                {
                    return false;
                }
                self.byte = next;
            } else if self.line + 1 < self.buffer.line_count() {
                self.set_line(self.line + 1);
                self.byte = 0;
            } else {
                return false;
            }
        } else if let Some(previous) = text.editing_previous_boundary(self.byte) {
            self.byte = previous;
        } else if self.line > 0 {
            self.set_line(self.line - 1);
            self.byte = self.text.unwrap().len_bytes();
        } else {
            return false;
        }
        true
    }
    fn class(&self) -> u32 {
        let text = self.text.expect("walker line");
        let class = if text.is_empty() {
            EMPTY
        } else {
            text.native_character(self.byte)
                .map_or(0, |(value, _)| char::from_u32(value).map_or(2, word_class))
        };
        if self.big && !matches!(class, 0 | EMPTY) {
            1
        } else {
            class
        }
    }
    fn pos(&self) -> Pos {
        Pos {
            line: self.line,
            byte: self.byte,
        }
    }
}

pub(super) fn destination(buffer: &Buffer, pos: Pos, key: char) -> Pos {
    let mut walker = Walker::new(buffer, pos);
    walker.big = matches!(key, 'W' | 'B' | 'E');
    match key {
        'w' | 'W' => {
            let class = walker.class();
            if !walker.step(true) {
                return walker.pos();
            }
            if class != 0 && class != EMPTY {
                while walker.class() == class {
                    if !walker.step(true) {
                        return walker.pos();
                    }
                }
            }
            while walker.class() == 0 {
                if !walker.step(true) {
                    break;
                }
            }
        }
        'b' | 'B' => {
            if !walker.step(false) {
                return walker.pos();
            }
            while walker.class() == 0 {
                if !walker.step(false) {
                    return walker.pos();
                }
            }
            let class = walker.class();
            if class != EMPTY {
                loop {
                    let previous = walker.pos();
                    if !walker.step(false) {
                        break;
                    }
                    if walker.class() != class {
                        return previous;
                    }
                }
            }
        }
        'e' | 'E' => {
            if !walker.step(true) {
                return walker.pos();
            }
            while matches!(walker.class(), 0 | EMPTY) {
                if !walker.step(true) {
                    return walker.pos();
                }
            }
            let class = walker.class();
            loop {
                let previous = walker.pos();
                if !walker.step(true) {
                    break;
                }
                if walker.class() != class {
                    return previous;
                }
            }
        }
        _ => unreachable!("word motion"),
    }
    walker.pos()
}

pub(super) fn operator_destination(
    buffer: &Buffer,
    pos: Pos,
    motion: crate::Motion,
    count: u32,
    change: bool,
) -> (Pos, bool) {
    let mut walker = Walker::at_operator(buffer, pos);
    walker.big = matches!(
        motion,
        crate::Motion::WordForwardBig | crate::Motion::WordEndBig
    );
    let changing_word = matches!(
        motion,
        crate::Motion::WordForward | crate::Motion::WordForwardBig
    ) && change
        && !matches!(walker.class(), 0 | EMPTY);
    if matches!(motion, crate::Motion::WordEnd | crate::Motion::WordEndBig) || changing_word {
        for iteration in 0..count {
            let class = walker.class();
            let stop = changing_word && iteration == 0;
            if !stop || matches!(class, 0 | EMPTY) {
                if !walker.step(true) {
                    break;
                }
                while matches!(walker.class(), 0 | EMPTY) {
                    if !walker.step(true) {
                        return (walker.pos(), true);
                    }
                }
            }
            let class = walker.class();
            loop {
                let previous = walker.pos();
                if !walker.step(true) {
                    return (previous, true);
                }
                if walker.class() != class {
                    walker.step(false);
                    break;
                }
            }
        }
        (walker.pos(), true)
    } else {
        for iteration in 0..count {
            let class = walker.class();
            if !walker.step(true) {
                break;
            }
            let final_step = iteration + 1 == count;
            let at_end = |walker: &Walker<'_>| {
                walker.pos().byte > 0 && walker.pos().byte == walker.text.unwrap().len_bytes()
            };
            if final_step && (class == EMPTY || at_end(&walker)) {
                break;
            }
            if !matches!(class, 0 | EMPTY) {
                while walker.class() == class {
                    if !walker.step(true) {
                        return (walker.pos(), false);
                    }
                    if final_step && at_end(&walker) {
                        return (walker.pos(), false);
                    }
                }
            }
            while walker.class() == 0 {
                if !walker.step(true) {
                    return (walker.pos(), false);
                }
                if final_step && at_end(&walker) {
                    return (walker.pos(), false);
                }
            }
        }
        (walker.pos(), false)
    }
}

pub(super) fn visual_destination(buffer: &Buffer, pos: Pos, key: char, count: u32) -> (Pos, bool) {
    let mut walker = Walker::at_operator(buffer, pos);
    walker.big = matches!(key, 'W' | 'B' | 'E');
    let success = normal_words(&mut walker, key, count);
    (walker.pos(), success)
}
pub(super) fn normal_destination(buffer: &Buffer, pos: Pos, key: char, count: u32) -> (Pos, bool) {
    let mut walker = Walker::at_operator(buffer, pos);
    walker.big = matches!(key, 'W' | 'B' | 'E');
    let success = normal_words(&mut walker, key, count);
    let mut pos = walker.pos();
    let line = buffer
        .line_content(pos.line)
        .expect("word destination line");
    if pos.byte >= line.len_bytes() {
        pos.byte = line
            .editing_previous_boundary(line.len_bytes())
            .unwrap_or(0);
    }
    (pos, success)
}
fn normal_words(walker: &mut Walker<'_>, key: char, count: u32) -> bool {
    for _ in 0..count {
        let class = walker.class();
        match key {
            'w' | 'W' => {
                let last_line = walker.line + 1 == walker.buffer.line_count();
                if !walker.step(true)
                    || (last_line
                        && walker.class() == 0
                        && walker.pos().byte == walker.text.unwrap().len_bytes())
                {
                    return false;
                }
                if !matches!(class, 0 | EMPTY) {
                    while walker.class() == class {
                        if !walker.step(true) {
                            return true;
                        }
                    }
                }
                while walker.class() == 0 {
                    if !walker.step(true) {
                        return true;
                    }
                }
            }
            'b' | 'B' => {
                if !walker.step(false) {
                    return false;
                }
                while walker.class() == 0 {
                    if !walker.step(false) {
                        return true;
                    }
                }
                let class = walker.class();
                if class != EMPTY {
                    while walker.class() == class {
                        if !walker.step(false) {
                            return true;
                        }
                    }
                    walker.step(true);
                }
            }
            'e' | 'E' => {
                if !walker.step(true) {
                    return false;
                }
                if walker.class() != class || matches!(class, 0 | EMPTY) {
                    while matches!(walker.class(), 0 | EMPTY) {
                        if !walker.step(true) {
                            return false;
                        }
                    }
                }
                let class = walker.class();
                while walker.class() == class {
                    if !walker.step(true) {
                        return false;
                    }
                }
                walker.step(false);
            }
            _ => unreachable!("normal word motion"),
        }
    }
    true
}
