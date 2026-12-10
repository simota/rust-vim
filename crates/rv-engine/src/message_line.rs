#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageStyle {
    Title,
    SpecialKey,
    Syntax(rv_core::HighlightKind),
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
    details: Option<Box<MessageDetails>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct MessageDetails {
    terminal_breaks: Box<[usize]>,
    listing_echo: Option<ListingEcho>,
    ex_error: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ListingEcho {
    scrollback: Option<String>,
    wrapped_rows: Vec<String>,
    scrolled: bool,
}
impl MessageLine {
    pub fn new(bytes: Vec<u8>, display: String) -> Self {
        Self {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            bytes,
            display,
            print_controls: Box::default(),
            highlights: Box::default(),
            details: None,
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
    pub fn with_ex_error(mut self) -> Self {
        self.details.get_or_insert_default().ex_error = true;
        self
    }
    pub fn is_ex_error(&self) -> bool {
        self.details
            .as_ref()
            .is_some_and(|details| details.ex_error)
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
        if let Some(details) = &mut self.details {
            for offset in &mut details.terminal_breaks {
                *offset += prefix.len();
            }
        }
        self
    }
    pub fn with_terminal_breaks(mut self, breaks: Vec<usize>) -> Self {
        self.details.get_or_insert_default().terminal_breaks = breaks.into_boxed_slice();
        self
    }
    pub(super) fn terminal_breaks(&self) -> &[usize] {
        self.details
            .as_ref()
            .map_or(&[], |details| &details.terminal_breaks)
    }
    pub fn with_highlights(mut self, highlights: Vec<MessageHighlight>) -> Self {
        self.highlights = highlights.into_boxed_slice();
        self
    }
    pub fn highlights(&self) -> &[MessageHighlight] {
        &self.highlights
    }
    pub(super) fn with_scrollback(mut self, scrollback: Option<String>) -> Self {
        if let Some(text) = scrollback {
            self.details.get_or_insert_default().listing_echo = Some(ListingEcho {
                scrollback: Some(text),
                wrapped_rows: Vec::new(),
                scrolled: false,
            });
        } else if let Some(details) = &mut self.details {
            details.listing_echo = None;
        }
        self
    }
    fn listing_echo(&self) -> Option<&ListingEcho> {
        self.details.as_ref()?.listing_echo.as_ref()
    }
    pub(super) fn scrollback(&self) -> Option<&str> {
        self.listing_echo()?.scrollback.as_deref()
    }
    pub(super) fn is_listing_echo(&self) -> bool {
        self.listing_echo().is_some()
    }
    pub(super) fn from_wrapped_listing(
        wrapped_rows: Vec<String>,
        scrollback: Option<String>,
        scrolled: bool,
    ) -> Self {
        let mut line = Self::new(wrapped_rows[0].as_bytes().to_vec(), String::new());
        line.details.get_or_insert_default().listing_echo = Some(ListingEcho {
            scrollback,
            wrapped_rows,
            scrolled,
        });
        line
    }
    pub(super) fn wrapped_listing_rows(&self) -> &[String] {
        self.listing_echo().map_or(&[], |echo| &echo.wrapped_rows)
    }
    pub(super) fn listing_echo_scrolled(&self) -> bool {
        self.listing_echo().is_some_and(|echo| echo.scrolled)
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
