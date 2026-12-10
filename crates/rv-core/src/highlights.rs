use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HighlightKind {
    Comment,
    String,
    Number,
    Boolean,
    Constant,
    Keyword,
    Label,
    Operator,
    Type,
    Function,
    Identifier,
    Property,
    Delimiter,
    Special,
    PreProc,
    Tag,
    Title,
    Underlined,
}

impl HighlightKind {
    pub const ALL: [Self; 18] = [
        Self::Comment,
        Self::String,
        Self::Number,
        Self::Boolean,
        Self::Constant,
        Self::Keyword,
        Self::Label,
        Self::Operator,
        Self::Type,
        Self::Function,
        Self::Identifier,
        Self::Property,
        Self::Delimiter,
        Self::Special,
        Self::PreProc,
        Self::Tag,
        Self::Title,
        Self::Underlined,
    ];

    /// The highlight group name `:highlight` uses for this kind.
    pub fn group(self) -> &'static str {
        match self {
            Self::Comment => "Comment",
            Self::String => "String",
            Self::Number => "Number",
            Self::Boolean => "Boolean",
            Self::Constant => "Constant",
            Self::Keyword => "Keyword",
            Self::Label => "Label",
            Self::Operator => "Operator",
            Self::Type => "Type",
            Self::Function => "Function",
            Self::Identifier => "Identifier",
            Self::Property => "Property",
            Self::Delimiter => "Delimiter",
            Self::Special => "Special",
            Self::PreProc => "PreProc",
            Self::Tag => "Tag",
            Self::Title => "Title",
            Self::Underlined => "Underlined",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HighlightSpan {
    pub range: Range<usize>,
    pub kind: HighlightKind,
}

/// Non-overlapping syntax spans in internal buffer byte coordinates.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlights(Vec<HighlightSpan>);

impl Highlights {
    pub fn new(mut spans: Vec<HighlightSpan>) -> Option<Self> {
        spans.sort_unstable_by_key(|span| span.range.start);
        if spans.iter().any(|span| span.range.is_empty())
            || spans
                .windows(2)
                .any(|pair| pair[0].range.end > pair[1].range.start)
        {
            return None;
        }
        Some(Self(spans))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn intersecting(&self, range: Range<usize>) -> Option<HighlightKind> {
        if range.is_empty() {
            return None;
        }
        let index = self.0.partition_point(|span| span.range.end <= range.start);
        self.0
            .get(index)
            .filter(|span| span.range.start < range.end)
            .map(|span| span.kind)
    }
}
