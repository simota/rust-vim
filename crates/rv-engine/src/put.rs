use crate::{Editor, RegisterKind, RegisterName};
use rv_core::{Edit, MarkPolicy, Pos, Transaction};
impl Editor {
    pub(super) fn put(&mut self, before: bool, count: u32, register: Option<RegisterName>) {
        let name = register.unwrap_or_else(|| RegisterName::new('"').unwrap());
        if name.as_char() == '.' {
            self.put_last_insert(before, count);
            return;
        }
        let pos = self.windows[self.active_window].cursor;
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(pos, pos);
        self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line + 1, 0, pos));
        let value = if name.as_char() == '_' {
            Some(crate::Register {
                text: "".into(),
                kind: RegisterKind::Charwise,
            })
        } else {
            self.register(name).map(std::borrow::Cow::into_owned)
        };
        let Some(mut value) = value else {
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
                    .map_or_else(|| line_end(&first), |(byte, _)| byte);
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
                    let changed = if before {
                        pos
                    } else {
                        Pos {
                            byte: line.next_boundary(pos.byte).unwrap_or(pos.byte),
                            ..pos
                        }
                    };
                    let at = self.buffer().pos_to_byte(pos).unwrap();
                    self.with_context_marks(|buffer| {
                        buffer.apply(Transaction {
                            undo_save: rv_core::UndoSave::Save,
                            edits: vec![Edit {
                                range: at..at,
                                text: "".into(),
                            }],
                            mark_policy: MarkPolicy::Text,
                            cursor_before: pos,
                            cursor_after: pos,
                        })
                    });
                    self.buffers[id].set_change_mark(changed);
                    return;
                }
                let byte = if before
                    || line
                        .raw_utf8_at(pos.byte)
                        .is_some_and(|(value, _)| value == 0)
                {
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
                    let byte = if text.has_raw_bytes() {
                        let inserted = rv_core::Buffer::with_empty_buffer(text.clone(), false);
                        let inserted = inserted.line_content(0).unwrap();
                        let end = inserted
                            .previous_boundary(inserted.len_bytes())
                            .unwrap_or(0);
                        if inserted
                            .raw_utf8_at(end)
                            .is_some_and(|(value, _)| value == 0)
                        {
                            inserted.previous_boundary(end).map_or_else(
                                || line.previous_boundary(byte).unwrap_or(0),
                                |previous| byte + previous,
                            )
                        } else {
                            byte + end
                        }
                    } else {
                        byte + line_end(&text)
                    };
                    Pos { byte, ..pos }
                };
                (start, text, MarkPolicy::Text, after)
            }
            RegisterKind::Blockwise { width } => {
                self.put_block(before, count, value, width);
                return;
            }
        };
        let inserted_len = text.len();
        let operation_start = match policy {
            MarkPolicy::Linewise { at, .. } => Pos { line: at, byte: 0 },
            _ => self.buffer().byte_to_pos(start).unwrap(),
        };
        let undo_save =
            if matches!(policy, MarkPolicy::Linewise { .. }) && self.buffer().is_empty_buffer() {
                self.with_context_marks(|buffer| buffer.save_undo_lines(0, 1, pos));
                rv_core::UndoSave::Continue
            } else {
                rv_core::UndoSave::Save
            };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save,
                edits: vec![Edit {
                    range: start..start,
                    text,
                }],
                mark_policy: policy,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let operation_end = match policy {
            MarkPolicy::Linewise { at, inserted, .. } => {
                let row = at + inserted - 1;
                let byte = self
                    .buffer()
                    .line_content(row)
                    .unwrap()
                    .char_indices()
                    .last()
                    .map_or(0, |(byte, _)| byte);
                Pos { line: row, byte }
            }
            _ => {
                let mut end = self.buffer().byte_to_pos(start + inserted_len).unwrap();
                if end.byte > 0 {
                    end.byte = self
                        .buffer()
                        .line_content(end.line)
                        .unwrap()
                        .char_indices()
                        .take_while(|(byte, _)| *byte < end.byte)
                        .last()
                        .map_or(0, |(byte, _)| byte);
                }
                end
            }
        };
        self.buffers[id].set_operation_marks(operation_start, operation_end);
        self.buffers[id].set_change_mark(operation_start);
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
fn line_end(text: &rv_core::ByteText) -> usize {
    use unicode_segmentation::UnicodeSegmentation;
    if text.has_raw_bytes() {
        let buffer = rv_core::Buffer::with_empty_buffer(text.clone(), false);
        let line = buffer.line_content(0).unwrap();
        return line.previous_boundary(line.len_bytes()).unwrap_or(0);
    }
    text.as_str()
        .grapheme_indices(true)
        .next_back()
        .map_or(0, |(byte, _)| byte)
}
