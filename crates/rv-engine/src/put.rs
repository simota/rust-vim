use crate::{Editor, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};
impl Editor {
    pub(super) fn put(&mut self, before: bool, count: u32, register: Option<RegisterName>) {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        if name.as_char() == '_' {
            return;
        }
        if name.as_char() == '.' {
            self.put_last_insert(before, count);
            return;
        }
        let Some(mut value) = self.register(name).map(std::borrow::Cow::into_owned) else {
            self.flush_generated_input();
            self.message = Some("レジスタが空です".into());
            return;
        };
        if ":/%#".contains(name.as_char()) {
            value.text = value.text.replace('\n', "\0");
        }
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let (start, text, policy, mut after) = match value.kind {
            RegisterKind::Linewise => {
                let target = pos.line + usize::from(!before);
                let lines =
                    value.text.as_str().bytes().filter(|&b| b == b'\n').count() * count as usize;
                let repeated = value.text.repeat(count as usize);
                let (start, text) = if target < self.buffer().line_count() {
                    (
                        self.buffer()
                            .pos_to_byte(Pos {
                                line: target,
                                byte: 0,
                            })
                            .unwrap(),
                        repeated,
                    )
                } else {
                    let mut text = rv_core::ByteText::from("\n");
                    text.push_text(
                        &repeated
                            .strip_suffix('\n')
                            .expect("linewise trailing newline"),
                    );
                    (self.buffer().len_bytes(), text)
                };
                let first = value.text.split('\n').next().unwrap();
                let byte = first
                    .as_str()
                    .char_indices()
                    .find(|(_, c)| !matches!(c, ' ' | '\t'))
                    .map_or_else(|| line_end(first.as_str()), |(byte, _)| byte);
                (
                    start,
                    text,
                    MarkPolicy::Linewise {
                        at: target,
                        deleted: 0,
                        inserted: lines,
                    },
                    Pos { line: target, byte },
                )
            }
            RegisterKind::Charwise => {
                if value.text.is_empty() {
                    return;
                }
                let byte = if before {
                    pos.byte
                } else {
                    line.next_boundary(pos.byte).unwrap_or(pos.byte)
                };
                let start = self.buffer().pos_to_byte(Pos { byte, ..pos }).unwrap();
                let text = value.text.repeat(count as usize);
                let after = if text.starts_with('\n') {
                    Pos {
                        byte: line.previous_boundary(byte).unwrap_or(0),
                        ..pos
                    }
                } else if text.contains('\n') {
                    Pos { byte, ..pos }
                } else {
                    Pos {
                        byte: byte + line_end(text.as_str()),
                        ..pos
                    }
                };
                (start, text, MarkPolicy::Text, after)
            }
            RegisterKind::Blockwise { width } => {
                self.put_block(before, count, value, width);
                return;
            }
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].apply(Transaction {
            edits: vec![Edit {
                range: start..start,
                text,
            }],
            mark_policy: policy,
            cursor_before: pos,
            cursor_after: after,
        });
        let line = self
            .buffer()
            .line_content(after.line)
            .expect("put cursor line");
        if after.byte >= line.len_bytes() {
            after.byte = line.previous_boundary(line.len_bytes()).unwrap_or(0);
        }
        self.set_cursor(after);
    }
}
fn line_end(text: &str) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    text.grapheme_indices(true)
        .next_back()
        .map_or(0, |(byte, _)| byte)
}
