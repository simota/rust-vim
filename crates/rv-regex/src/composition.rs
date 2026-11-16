use crate::word_assertions::composing_class;

pub(super) fn arabic_pair(previous: char, next: char) -> bool {
    previous == '\u{644}' && matches!(next, '\u{622}' | '\u{623}' | '\u{625}' | '\u{627}')
}
pub(super) fn joins(previous: char, next: char) -> bool {
    rv_core::is_composing(next) || arabic_pair(previous, next)
}
#[derive(Clone, Debug)]
pub(super) struct Atom {
    pub base: regex_cursor::engines::meta::Regex,
    pub marks: Option<Vec<char>>,
    pub chance: u8,
    /// Bit 0: surrogates; bit 1: values above Unicode.
    pub non_scalar: u8,
    pub native: Option<NativePredicate>,
}
#[derive(Clone, Debug)]
pub(super) enum NativePredicate {
    Exact(rv_core::NativeCodepoint),
    Class {
        items: Vec<crate::ClassItem>,
        negated: bool,
    },
}
impl NativePredicate {
    pub fn matches(&self, value: u32) -> bool {
        match self {
            Self::Exact(expected) => expected.value() == value,
            Self::Class { items, negated } => {
                items.iter().any(|item| match item {
                    crate::ClassItem::Char(c) => *c as u32 == value,
                    crate::ClassItem::Range(a, b) => (*a as u32..=*b as u32).contains(&value),
                    crate::ClassItem::NativeChar(c) => c.value() == value,
                    crate::ClassItem::NativeRange(a, b) => (a.value()..=b.value()).contains(&value),
                    crate::ClassItem::Named(name) => name == "print" && value > 0x10ffff,
                }) != *negated
            }
        }
    }
}
#[derive(Clone, Debug)]
pub(super) enum Guard {
    Never,
    StringEnd,
    Atom(Atom),
    Transition,
    Chance(u8),
    AtomEnd(usize),
    Visual,
    Backreference {
        id: usize,
        ignore_case: bool,
    },
    Look {
        kind: crate::Look,
        width: Option<usize>,
        program: std::sync::Arc<crate::word_nfa::WordNfa>,
    },
    ClusterEnd,
    Scalar(regex_cursor::engines::meta::Regex),
    ShortStep,
    LongStep,
    ArabicTail,
    MatchEdge,
    Marks(Vec<char>),
}
impl Guard {
    pub fn assertion(&self) -> String {
        let composing = composing_class();
        match self {
            Self::AtomEnd(_) | Self::Atom(_) | Self::Transition | Self::Never | Self::Visual | Self::Backreference { .. } | Self::Look { .. } => unreachable!("coordinator guard"),
            Self::Scalar(_) | Self::LongStep | Self::Chance(_) => String::new(),
            Self::StringEnd => r"\z".to_owned(),
            Self::ShortStep => "(?!)".to_owned(),
            Self::ClusterEnd => format!(r"(?-i:(?!{composing})(?!(?<=\x{{644}})[\x{{622}}\x{{623}}\x{{625}}\x{{627}}]))"),
            Self::ArabicTail => r"(?<=\x{644})".to_owned(),
            Self::MatchEdge => format!(r"(?-i:(?:(?<=\A)|(?!{composing})))"),
            Self::Marks(marks) if marks.iter().any(|c| !rv_core::is_composing(*c) && !arabic_pair('\u{644}', *c)) => "(?!)".to_owned(),
            Self::Marks(marks) => marks
                .iter()
                .map(|mark| {
                    let joined = if rv_core::is_composing(*mark) { "" } else { r"(?<=\x{644})" };
                    format!(r"(?-i:(?=[^\n](?:{composing}|(?<=\x{{644}})[\x{{622}}\x{{623}}\x{{625}}\x{{627}}]){{0,5}}{joined}\x{{{:x}}}))", *mark as u32)
                })
                .collect(),
        }
    }
}
