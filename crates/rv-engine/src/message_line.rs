/// Message bytes, their UTF-8 projection, and the cells written by the producer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageLine {
    bytes: Vec<u8>,
    text: String,
    display: String,
}
impl MessageLine {
    pub fn new(bytes: Vec<u8>, display: String) -> Self {
        Self {
            text: String::from_utf8_lossy(&bytes).into_owned(),
            bytes,
            display,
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
    pub fn with_prefix(self, prefix: &str) -> Self {
        let mut bytes = prefix.as_bytes().to_vec();
        bytes.extend(self.bytes);
        Self::new(bytes, format!("{prefix}{}", self.display))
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
