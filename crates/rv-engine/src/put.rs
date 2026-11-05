use crate::{Editor, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};
impl Editor {
    pub(super) fn put(&mut self, before: bool, count: u32, register: Option<RegisterName>) {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        if name.as_char() == '_' {
            return;
        }
        let Some(value) = self.register(name).cloned() else {
            self.message = Some("レジスタが空です".into());
            return;
        };
        let pos = self.windows[self.active_window].cursor;
        let line = self.buffer().line_content(pos.line).expect("cursor line");
        let (start, text, policy, mut after) = match value.kind {
            RegisterKind::Linewise => {
                let target = pos.line + usize::from(!before);
                let lines = value.text.bytes().filter(|&b| b == b'\n').count() * count as usize;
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
                    (
                        self.buffer().len_bytes(),
                        format!(
                            "\n{}",
                            repeated
                                .strip_suffix('\n')
                                .expect("linewise trailing newline")
                        ),
                    )
                };
                let first = value.text.split('\n').next().unwrap();
                let byte = first
                    .char_indices()
                    .find(|(_, c)| !matches!(c, ' ' | '\t'))
                    .map_or_else(|| line_end(first), |(byte, _)| byte);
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
                        byte: byte + line_end(&text),
                        ..pos
                    }
                };
                (start, text, MarkPolicy::Text, after)
            }
            // #TODO(agent): DEFERRED M2 Blockwise put, including cell-width padding and tabs.
            RegisterKind::Blockwise { .. } => {
                self.message = Some("矩形貼り付けは未実装です".into());
                return;
            }
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].apply(Transaction {
            edits: vec![Edit {
                range: start..start,
                text: text.into(),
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
