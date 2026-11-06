//! Vim 8.2.3995 utf_class_buf/emoji_allの分類区間を基準にした既定文字クラス。
//! 分類表の出典とライセンスは docs/third-party.md と licenses/Vim.txt を参照。
use rv_core::{Buffer, Pos};
use unicode_segmentation::UnicodeSegmentation;

/// 0:空白、1:記号、2:通常の単語、3:絵文字。それ以外は文字種の識別値。
pub fn word_class(c: char) -> u32 {
    let code = c as u32;
    if code < 256 {
        return if matches!(c, ' ' | '\t' | '\0' | '\u{a0}') {
            0
        } else if c.is_alphabetic() || c.is_ascii_digit() || c == '_' || code >= 192 {
            2
        } else {
            1
        };
    }
    const EMOJI: &[(u32, u32)] = &[
        (0x203c, 0x203c),
        (0x2049, 0x2049),
        (0x2122, 0x2122),
        (0x2139, 0x2139),
        (0x2194, 0x2199),
        (0x21a9, 0x21aa),
        (0x231a, 0x231b),
        (0x2328, 0x2328),
        (0x23cf, 0x23cf),
        (0x23e9, 0x23f3),
        (0x23f8, 0x23fa),
        (0x24c2, 0x24c2),
        (0x25aa, 0x25ab),
        (0x25b6, 0x25b6),
        (0x25c0, 0x25c0),
        (0x25fb, 0x25fe),
        (0x2600, 0x2604),
        (0x260e, 0x260e),
        (0x2611, 0x2611),
        (0x2614, 0x2615),
        (0x2618, 0x2618),
        (0x261d, 0x261d),
        (0x2620, 0x2620),
        (0x2622, 0x2623),
        (0x2626, 0x2626),
        (0x262a, 0x262a),
        (0x262e, 0x262f),
        (0x2638, 0x263a),
        (0x2640, 0x2640),
        (0x2642, 0x2642),
        (0x2648, 0x2653),
        (0x265f, 0x2660),
        (0x2663, 0x2663),
        (0x2665, 0x2666),
        (0x2668, 0x2668),
        (0x267b, 0x267b),
        (0x267e, 0x267f),
        (0x2692, 0x2697),
        (0x2699, 0x2699),
        (0x269b, 0x269c),
        (0x26a0, 0x26a1),
        (0x26a7, 0x26a7),
        (0x26aa, 0x26ab),
        (0x26b0, 0x26b1),
        (0x26bd, 0x26be),
        (0x26c4, 0x26c5),
        (0x26c8, 0x26c8),
        (0x26ce, 0x26cf),
        (0x26d1, 0x26d1),
        (0x26d3, 0x26d4),
        (0x26e9, 0x26ea),
        (0x26f0, 0x26f5),
        (0x26f7, 0x26fa),
        (0x26fd, 0x26fd),
        (0x2702, 0x2702),
        (0x2705, 0x2705),
        (0x2708, 0x270d),
        (0x270f, 0x270f),
        (0x2712, 0x2712),
        (0x2714, 0x2714),
        (0x2716, 0x2716),
        (0x271d, 0x271d),
        (0x2721, 0x2721),
        (0x2728, 0x2728),
        (0x2733, 0x2734),
        (0x2744, 0x2744),
        (0x2747, 0x2747),
        (0x274c, 0x274c),
        (0x274e, 0x274e),
        (0x2753, 0x2755),
        (0x2757, 0x2757),
        (0x2763, 0x2764),
        (0x2795, 0x2797),
        (0x27a1, 0x27a1),
        (0x27b0, 0x27b0),
        (0x27bf, 0x27bf),
        (0x2934, 0x2935),
        (0x2b05, 0x2b07),
        (0x2b1b, 0x2b1c),
        (0x2b50, 0x2b50),
        (0x2b55, 0x2b55),
        (0x3030, 0x3030),
        (0x303d, 0x303d),
        (0x3297, 0x3297),
        (0x3299, 0x3299),
        (0x1f004, 0x1f004),
        (0x1f0cf, 0x1f0cf),
        (0x1f170, 0x1f171),
        (0x1f17e, 0x1f17f),
        (0x1f18e, 0x1f18e),
        (0x1f191, 0x1f19a),
        (0x1f1e6, 0x1f1ff),
        (0x1f201, 0x1f202),
        (0x1f21a, 0x1f21a),
        (0x1f22f, 0x1f22f),
        (0x1f232, 0x1f23a),
        (0x1f250, 0x1f251),
        (0x1f300, 0x1f321),
        (0x1f324, 0x1f393),
        (0x1f396, 0x1f397),
        (0x1f399, 0x1f39b),
        (0x1f39e, 0x1f3f0),
        (0x1f3f3, 0x1f3f5),
        (0x1f3f7, 0x1f4fd),
        (0x1f4ff, 0x1f53d),
        (0x1f549, 0x1f54e),
        (0x1f550, 0x1f567),
        (0x1f56f, 0x1f570),
        (0x1f573, 0x1f57a),
        (0x1f587, 0x1f587),
        (0x1f58a, 0x1f58d),
        (0x1f590, 0x1f590),
        (0x1f595, 0x1f596),
        (0x1f5a4, 0x1f5a5),
        (0x1f5a8, 0x1f5a8),
        (0x1f5b1, 0x1f5b2),
        (0x1f5bc, 0x1f5bc),
        (0x1f5c2, 0x1f5c4),
        (0x1f5d1, 0x1f5d3),
        (0x1f5dc, 0x1f5de),
        (0x1f5e1, 0x1f5e1),
        (0x1f5e3, 0x1f5e3),
        (0x1f5e8, 0x1f5e8),
        (0x1f5ef, 0x1f5ef),
        (0x1f5f3, 0x1f5f3),
        (0x1f5fa, 0x1f64f),
        (0x1f680, 0x1f6c5),
        (0x1f6cb, 0x1f6d2),
        (0x1f6d5, 0x1f6d7),
        (0x1f6e0, 0x1f6e5),
        (0x1f6e9, 0x1f6e9),
        (0x1f6eb, 0x1f6ec),
        (0x1f6f0, 0x1f6f0),
        (0x1f6f3, 0x1f6fc),
        (0x1f7e0, 0x1f7eb),
        (0x1f90c, 0x1f93a),
        (0x1f93c, 0x1f945),
        (0x1f947, 0x1f978),
        (0x1f97a, 0x1f9cb),
        (0x1f9cd, 0x1f9ff),
        (0x1fa70, 0x1fa74),
        (0x1fa78, 0x1fa7a),
        (0x1fa80, 0x1fa86),
        (0x1fa90, 0x1faa8),
        (0x1fab0, 0x1fab6),
        (0x1fac0, 0x1fac2),
        (0x1fad0, 0x1fad6),
    ];
    if EMOJI
        .binary_search_by(|&(start, end)| {
            if code < start {
                std::cmp::Ordering::Greater
            } else if code > end {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
    {
        return 3;
    }
    const CLASSES: &[(u32, u32, u32)] = &[
        (0x037e, 0x037e, 1),
        (0x0387, 0x0387, 1),
        (0x055a, 0x055f, 1),
        (0x0589, 0x0589, 1),
        (0x05be, 0x05be, 1),
        (0x05c0, 0x05c0, 1),
        (0x05c3, 0x05c3, 1),
        (0x05f3, 0x05f4, 1),
        (0x060c, 0x060c, 1),
        (0x061b, 0x061b, 1),
        (0x061f, 0x061f, 1),
        (0x066a, 0x066d, 1),
        (0x06d4, 0x06d4, 1),
        (0x0700, 0x070d, 1),
        (0x0964, 0x0965, 1),
        (0x0970, 0x0970, 1),
        (0x0df4, 0x0df4, 1),
        (0x0e4f, 0x0e4f, 1),
        (0x0e5a, 0x0e5b, 1),
        (0x0f04, 0x0f12, 1),
        (0x0f3a, 0x0f3d, 1),
        (0x0f85, 0x0f85, 1),
        (0x104a, 0x104f, 1),
        (0x10fb, 0x10fb, 1),
        (0x1361, 0x1368, 1),
        (0x166d, 0x166e, 1),
        (0x1680, 0x1680, 0),
        (0x169b, 0x169c, 1),
        (0x16eb, 0x16ed, 1),
        (0x1735, 0x1736, 1),
        (0x17d4, 0x17dc, 1),
        (0x1800, 0x180a, 1),
        (0x2000, 0x200b, 0),
        (0x200c, 0x2027, 1),
        (0x2028, 0x2029, 0),
        (0x202a, 0x202e, 1),
        (0x202f, 0x202f, 0),
        (0x2030, 0x205e, 1),
        (0x205f, 0x205f, 0),
        (0x2060, 0x27ff, 1),
        (0x2070, 0x207f, 0x2070),
        (0x2080, 0x2094, 0x2080),
        (0x20a0, 0x27ff, 1),
        (0x2800, 0x28ff, 0x2800),
        (0x2900, 0x2998, 1),
        (0x29d8, 0x29db, 1),
        (0x29fc, 0x29fd, 1),
        (0x2e00, 0x2e7f, 1),
        (0x3000, 0x3000, 0),
        (0x3001, 0x3020, 1),
        (0x3030, 0x3030, 1),
        (0x303d, 0x303d, 1),
        (0x3040, 0x309f, 0x3040),
        (0x30a0, 0x30ff, 0x30a0),
        (0x3300, 0x9fff, 0x4e00),
        (0xac00, 0xd7a3, 0xac00),
        (0xf900, 0xfaff, 0x4e00),
        (0xfd3e, 0xfd3f, 1),
        (0xfe30, 0xfe6b, 1),
        (0xff00, 0xff0f, 1),
        (0xff1a, 0xff20, 1),
        (0xff3b, 0xff40, 1),
        (0xff5b, 0xff65, 1),
        (0x1d000, 0x1d24f, 1),
        (0x1d400, 0x1d7ff, 1),
        (0x1f000, 0x1f2ff, 1),
        (0x1f300, 0x1f9ff, 1),
        (0x20000, 0x2a6df, 0x4e00),
        (0x2a700, 0x2b73f, 0x4e00),
        (0x2b740, 0x2b81f, 0x4e00),
        (0x2f800, 0x2fa1f, 0x4e00),
    ];
    let (mut low, mut high) = (0, CLASSES.len());
    while low < high {
        let mid = (low + high) / 2;
        let (start, end, class) = CLASSES[mid];
        if code < start {
            high = mid;
        } else if code > end {
            low = mid + 1;
        } else {
            return class;
        }
    }
    2
}

const EMPTY: u32 = u32::MAX;
struct Walker<'a> {
    buffer: &'a Buffer,
    line: usize,
    items: Vec<(usize, u32)>,
    index: usize,
    past_end: bool,
}
impl<'a> Walker<'a> {
    fn new(buffer: &'a Buffer, pos: Pos) -> Self {
        let mut walker = Self {
            buffer,
            line: pos.line,
            items: Vec::new(),
            index: 0,
            past_end: false,
        };
        walker.load();
        walker.index = walker
            .items
            .iter()
            .position(|&(byte, _)| byte >= pos.byte)
            .unwrap_or(walker.items.len() - 1);
        walker
    }
    fn at_operator(buffer: &'a Buffer, pos: Pos) -> Self {
        let mut walker = Self::new(buffer, pos);
        walker.past_end = true;
        walker.load();
        walker.index = walker
            .items
            .iter()
            .position(|&(byte, _)| byte >= pos.byte)
            .unwrap_or(walker.items.len() - 1);
        walker
    }
    fn load(&mut self) {
        let text = self.buffer.line(self.line).expect("valid walker line");
        let text = text.strip_suffix('\n').unwrap_or(&text);
        self.items = text
            .grapheme_indices(true)
            .map(|(byte, g)| (byte, word_class(g.chars().next().expect("grapheme"))))
            .collect();
        if text.is_empty() {
            self.items.push((0, EMPTY));
        } else if self.past_end || self.line + 1 < self.buffer.line_count() {
            self.items.push((text.len(), 0));
        }
    }
    fn step(&mut self, forward: bool) -> bool {
        if forward {
            if self.index + 1 < self.items.len() {
                self.index += 1;
            } else if self.line + 1 < self.buffer.line_count() {
                self.line += 1;
                self.load();
                self.index = 0;
            } else {
                return false;
            }
        } else if self.index > 0 {
            self.index -= 1;
        } else if self.line > 0 {
            self.line -= 1;
            self.load();
            self.index = self.items.len() - 1;
        } else {
            return false;
        }
        true
    }
    fn class(&self) -> u32 {
        self.items[self.index].1
    }
    fn pos(&self) -> Pos {
        Pos {
            line: self.line,
            byte: self.items[self.index].0,
        }
    }
}

pub(super) fn destination(buffer: &Buffer, pos: Pos, key: char) -> Pos {
    let mut walker = Walker::new(buffer, pos);
    match key {
        'w' => {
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
        'b' => {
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
        'e' => {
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
    let changing_word =
        motion == crate::Motion::WordForward && change && !matches!(walker.class(), 0 | EMPTY);
    if motion == crate::Motion::WordEnd || changing_word {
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
                walker.pos().byte > 0
                    && walker.pos().byte == buffer.line_content(walker.line).unwrap().len_bytes()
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
    let success = normal_words(&mut walker, key, count);
    (walker.pos(), success)
}
pub(super) fn normal_destination(buffer: &Buffer, pos: Pos, key: char, count: u32) -> (Pos, bool) {
    let mut walker = Walker::at_operator(buffer, pos);
    let success = normal_words(&mut walker, key, count);
    let mut pos = walker.pos();
    let line = buffer
        .line_content(pos.line)
        .expect("word destination line");
    if pos.byte >= line.len_bytes() {
        pos.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0);
    }
    (pos, success)
}
fn normal_words(walker: &mut Walker<'_>, key: char, count: u32) -> bool {
    for _ in 0..count {
        let class = walker.class();
        match key {
            'w' => {
                let last_line = walker.line + 1 == walker.buffer.line_count();
                if !walker.step(true)
                    || (last_line
                        && walker.class() == 0
                        && walker.pos().byte
                            == walker.buffer.line_content(walker.line).unwrap().len_bytes())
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
            'b' => {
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
            'e' => {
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
