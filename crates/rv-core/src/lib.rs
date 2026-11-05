//! テキストの所有境界。編集操作はM1でBuffer::applyへ集約する。
#[derive(Default)]
pub struct Buffer {
    text: String,
}

impl Buffer {
    pub fn new(text: String) -> Self {
        Self { text }
    }
    pub fn text(&self) -> &str {
        &self.text
    }
}
