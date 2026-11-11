use crate::{Editor, Register};
use rv_core::{ByteText, Edit, Line, MarkPolicy, Pos, Transaction};

fn head(width: usize, multibyte: bool, column: usize, columns: usize) -> usize {
    usize::from(width == 2 && multibyte && columns > 0 && column % columns == columns - 1)
}
fn cells(
    text: &str,
    raw: bool,
    column: usize,
    columns: usize,
    ambiwidth: crate::Ambiwidth,
) -> (usize, usize) {
    let width = if raw {
        4
    } else if text == "\t" {
        8 - column % 8
    } else if text.chars().next().is_some_and(|c| c.is_ascii_control()) {
        2
    } else if text.chars().next().is_some_and(char::is_control) {
        4
    } else {
        ambiwidth.width(text).max(1)
    };
    let head = head(width, text.len() > 1, column, columns);
    (width + head, head)
}
// Vim 8.2のdo_putは補完幅だけをUTF-8バイトごとに数える。
fn padding(text: &ByteText, width: usize, columns: usize, ambiwidth: crate::Ambiwidth) -> usize {
    let mut occupied = 0;
    for (byte, c) in text.as_str().char_indices() {
        if text.raw_byte_at(byte).is_some() {
            occupied += 4;
            continue;
        }
        occupied += if c == '\t' {
            8
        } else if c.is_ascii_control() {
            2
        } else if c.is_ascii() {
            1
        } else {
            let first = if c.is_control() {
                4
            } else {
                let width = ambiwidth.width(c.encode_utf8(&mut [0; 4])).max(1);
                width + head(width, true, 0, columns)
            };
            first + (c.len_utf8() - 1) * 4
        };
    }
    width.saturating_sub(occupied)
}

struct Insertion {
    byte: usize,
    deleted: usize,
    before: usize,
    after: usize,
    short: bool,
}
fn insertion(
    line: Line<'_>,
    target: usize,
    columns: usize,
    ambiwidth: crate::Ambiwidth,
) -> Insertion {
    let mut column = 0;
    for (byte, g) in line.graphemes() {
        if column == target {
            return Insertion {
                byte,
                deleted: 0,
                before: 0,
                after: 0,
                short: false,
            };
        }
        let width = cells(
            &g,
            line.raw_byte_at(byte).is_some(),
            column,
            columns,
            ambiwidth,
        )
        .0;
        if column + width > target {
            let tab = g == "\t";
            return Insertion {
                byte,
                deleted: if tab { 1 } else { 0 },
                before: target - column,
                after: if tab { column + width - target } else { 0 },
                short: false,
            };
        }
        column += width;
    }
    Insertion {
        byte: line.len_bytes(),
        deleted: 0,
        before: target - column,
        after: 0,
        short: true,
    }
}
fn repeated_with_ambiwidth(
    text: &ByteText,
    width: usize,
    count: u32,
    short: bool,
    columns: usize,
    extra: usize,
    ambiwidth: crate::Ambiwidth,
) -> Option<ByteText> {
    let pad = padding(text, width, columns, ambiwidth);
    let maximum = text
        .len()
        .checked_add(pad)?
        .checked_mul(count as usize)?
        .checked_add(extra)?;
    if maximum > i32::MAX as usize {
        return None;
    }
    if text.is_empty() && pad == 0 {
        return Some("".into());
    }
    let mut output = ByteText::from("");
    for index in 0..count {
        output.push_text(text);
        if index + 1 < count || !short {
            output.push_text(&" ".repeat(pad).into());
        }
    }
    Some(output)
}

#[cfg(test)]
fn repeated(
    text: &ByteText,
    width: usize,
    count: u32,
    short: bool,
    columns: usize,
    extra: usize,
) -> Option<ByteText> {
    repeated_with_ambiwidth(
        text,
        width,
        count,
        short,
        columns,
        extra,
        crate::Ambiwidth::Single,
    )
}

#[derive(Clone)]
pub(super) struct BlockPutPlan {
    before: bool,
    count: u32,
    value: Register,
    width: usize,
    columns: usize,
    ambiwidth: crate::Ambiwidth,
}

impl Editor {
    pub(super) fn put_block(&mut self, before: bool, count: u32, value: Register, width: usize) {
        self.apply_block_put(
            BlockPutPlan {
                before,
                count,
                value,
                width,
                columns: usize::from(self.text_metrics().columns),
                ambiwidth: self.ambiwidth(),
            },
            false,
        );
    }
    pub(super) fn apply_block_put(&mut self, plan: BlockPutPlan, undo_prepared: bool) {
        let BlockPutPlan {
            before,
            count,
            ref value,
            width,
            columns,
            ambiwidth,
        } = plan;
        let pos = self.windows[self.active_window].cursor;
        let first = self.buffer().line_content(pos.line).expect("cursor line");
        let mut column = 0;
        for (byte, g) in first.graphemes() {
            if byte > pos.byte {
                break;
            }
            let (width, head) = cells(
                &g,
                first.raw_byte_at(byte).is_some(),
                column,
                columns,
                ambiwidth,
            );
            if byte == pos.byte && before {
                column += head;
                break;
            }
            column += width;
            if byte == pos.byte {
                break;
            }
        }
        let rows: Vec<_> = value.text.split('\n').collect();
        let old_count = self.buffer().line_count();
        let mut edits = Vec::new();
        let mut tail = ByteText::from("");
        let mut after = pos;
        let mut operation_end = pos;
        if !before {
            after.byte = first.next_boundary(pos.byte).unwrap_or(pos.byte);
        }
        for (index, row) in rows.iter().enumerate() {
            let line = pos.line + index;
            if line >= old_count {
                tail.push('\n');
                let Some(repeated) =
                    repeated_with_ambiwidth(row, width, count, true, columns, column, ambiwidth)
                else {
                    self.message = Some("貼り付け結果のテキストが長すぎます".into());
                    break;
                };
                tail.push_text(&" ".repeat(column).into());
                tail.push_text(&repeated);
                operation_end = Pos {
                    line,
                    byte: (column + repeated.len() + padding(row, width, columns, ambiwidth))
                        .saturating_sub(1),
                };
                continue;
            }
            let content = self.buffer().line_content(line).unwrap();
            let at = insertion(content, column, columns, ambiwidth);
            let Some(repeated) = repeated_with_ambiwidth(
                row,
                width,
                count,
                at.short,
                columns,
                at.before + at.after,
                ambiwidth,
            ) else {
                self.message = Some("貼り付け結果のテキストが長すぎます".into());
                break;
            };
            let mut text = ByteText::from(" ".repeat(at.before));
            text.push_text(&repeated);
            text.push_text(&" ".repeat(at.after).into());
            operation_end = Pos {
                line,
                byte: (at.byte
                    + text.len()
                    + if at.short {
                        padding(row, width, columns, ambiwidth)
                    } else {
                        0
                    })
                .saturating_sub(1),
            };
            if index == 0 {
                after.byte = at.byte + at.before;
                if text.is_empty() && at.byte == content.len_bytes() {
                    after.byte = content.previous_boundary(at.byte).unwrap_or(0);
                }
            }
            let start = self
                .buffer()
                .pos_to_byte(Pos {
                    line,
                    byte: at.byte,
                })
                .unwrap();
            edits.push(Edit {
                range: start..start + at.deleted,
                text,
            });
        }
        if edits.is_empty() && tail.is_empty() {
            let first = self.buffer().line_content(pos.line).unwrap();
            if after.byte >= first.len_bytes() {
                after.byte = first.previous_boundary(after.byte).unwrap_or(0);
            }
        }
        edits.reverse();
        if !tail.is_empty() {
            let end = self.buffer().len_bytes();
            edits.insert(
                0,
                Edit {
                    range: end..end,
                    text: tail,
                },
            );
        }
        if !undo_prepared {
            let saved_lines = (rows.len() + 1).min(old_count - pos.line);
            self.with_context_marks(|buffer| buffer.save_undo_lines(pos.line, saved_lines, pos));
            if !edits.is_empty() && self.defer_startup_block_put(&plan) {
                return;
            }
        }
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                undo_save: rv_core::UndoSave::Continue,
                edits,
                mark_policy: MarkPolicy::Text,
                cursor_before: pos,
                cursor_after: after,
            })
        });
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(after, operation_end);
        self.buffers[id].set_change_mark(Pos {
            line: pos.line,
            byte: 0,
        });
        let line = self.buffer().line_content(after.line).unwrap();
        if after.byte >= line.len_bytes() {
            after.byte = line.previous_boundary(after.byte).unwrap_or(0);
        }
        self.set_cursor(after);
    }
}

#[cfg(test)]
mod tests {
    use super::repeated;
    #[test]
    fn oversized_count_is_rejected_before_allocating() {
        assert!(repeated(&"X".into(), 3, 999_999_999, false, 80, 0).is_none());
    }
}
