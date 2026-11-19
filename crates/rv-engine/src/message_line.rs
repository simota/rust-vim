#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageStyle {
    Title,
    SpecialKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageHighlight {
    pub display: std::ops::Range<usize>,
    pub style: MessageStyle,
}

/// Message bytes, their UTF-8 projection, and the cells written by the producer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageLine {
    bytes: Vec<u8>,
    text: String,
    display: String,
    print_controls: Box<[crate::print_screen::PrintControl]>,
    highlights: Box<[MessageHighlight]>,
    scrollback: Option<Box<str>>,
}
impl MessageLine {
    pub fn new(bytes: Vec<u8>, display: String) -> Self {
        Self {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            bytes,
            display,
            print_controls: Box::default(),
            highlights: Box::default(),
            scrollback: None,
        }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn display(&self) -> &str {
        &self.display
    }
    pub fn with_prefix(mut self, prefix: &str) -> Self {
        self.bytes.splice(..0, prefix.bytes());
        self.text.insert_str(0, prefix);
        self.display.insert_str(0, prefix);
        for control in &mut self.print_controls {
            control.display.start += prefix.len();
            control.display.end += prefix.len();
        }
        for highlight in &mut self.highlights {
            highlight.display.start += prefix.len();
            highlight.display.end += prefix.len();
        }
        self
    }
    pub fn with_highlights(mut self, highlights: Vec<MessageHighlight>) -> Self {
        self.highlights = highlights.into_boxed_slice();
        self
    }
    pub fn highlights(&self) -> &[MessageHighlight] {
        &self.highlights
    }
    pub(super) fn with_scrollback(mut self, scrollback: Option<String>) -> Self {
        self.scrollback = scrollback.map(String::into_boxed_str);
        self
    }
    pub(super) fn scrollback(&self) -> Option<&str> {
        self.scrollback.as_deref()
    }
    pub fn title(title: &str) -> Self {
        Self::from(title.to_owned()).with_highlights(vec![MessageHighlight {
            display: 0..title.len(),
            style: MessageStyle::Title,
        }])
    }
    pub(super) fn with_print_controls(
        mut self,
        controls: Vec<crate::print_screen::PrintControl>,
    ) -> Self {
        self.print_controls = controls.into_boxed_slice();
        self
    }
    pub(super) fn print_controls(&self) -> &[crate::print_screen::PrintControl] {
        &self.print_controls
    }
    pub(super) fn wrap_print(
        &self,
        columns: u16,
        ambiwidth: crate::Ambiwidth,
    ) -> Option<(Vec<String>, Vec<usize>)> {
        crate::print_screen::wrap_print_controls(
            &self.display,
            &self.print_controls,
            0,
            columns,
            ambiwidth,
        )
    }
    pub(super) fn fits_footer(&self, columns: u16, ambiwidth: crate::Ambiwidth) -> bool {
        self.wrap_print(columns, ambiwidth).map_or_else(
            || ambiwidth.width(&self.display) < usize::from(columns).max(1),
            |(rows, _)| rows.len() == 1,
        )
    }
}
impl From<String> for MessageLine {
    fn from(text: String) -> Self {
        Self::new(text.as_bytes().to_vec(), text)
    }
}

#[derive(Default)]
pub(super) struct MessageLines {
    lines: Vec<MessageLine>,
    text: Vec<String>,
}
impl MessageLines {
    pub(super) fn lines(&self) -> &[MessageLine] {
        &self.lines
    }
    pub(super) fn text(&self) -> &[String] {
        &self.text
    }
    pub(super) fn push(&mut self, line: MessageLine) {
        self.text.push(line.text().to_owned());
        self.lines.push(line);
    }
}
impl From<Vec<MessageLine>> for MessageLines {
    fn from(lines: Vec<MessageLine>) -> Self {
        Self {
            text: lines.iter().map(|line| line.text().to_owned()).collect(),
            lines,
        }
    }
}
