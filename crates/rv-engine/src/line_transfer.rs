use crate::{Editor, history_output::HistoryOutput};
use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineTransfer {
    Move,
    Copy,
}

fn line_text(buffer: &Buffer, first: usize, end: usize) -> ByteText {
    let start = buffer
        .pos_to_byte(Pos {
            line: first,
            byte: 0,
        })
        .expect("source line");
    let finish = if end == buffer.line_count() {
        buffer.len_bytes()
    } else {
        buffer
            .pos_to_byte(Pos { line: end, byte: 0 })
            .expect("source end")
    };
    let mut text = buffer.byte_text(start..finish);
    if end == buffer.line_count() {
        text.push('\n');
    }
    text
}
impl Editor {
    pub(super) fn interrupt_readonly_transfer(
        &mut self,
        operation: LineTransfer,
        source: std::ops::Range<usize>,
        destination: usize,
    ) {
        if operation == LineTransfer::Copy {
            self.transfer_lines(operation, source, destination)
                .expect("resolved copy");
            return;
        }
        let background = self.capture_readonly_background();
        let original = self.windows[self.active_window].cursor;
        let count = source.len();
        let mut text = line_text(self.buffer(), source.start, source.end);
        let insertion = if destination == self.buffer().line_count() {
            text = text.slice(0..text.len() - 1);
            let mut appended = ByteText::from("\n");
            appended.push_text(&text);
            text = appended;
            self.buffer().len_bytes()
        } else {
            self.buffer()
                .pos_to_byte(Pos {
                    line: destination,
                    byte: 0,
                })
                .unwrap()
        };
        self.with_context_marks(|buffer| {
            buffer.save_undo_lines(destination, 0, original);
            buffer.apply_unreported(Transaction {
                edits: vec![Edit {
                    range: insertion..insertion,
                    text,
                }],
                mark_policy: MarkPolicy::MoveInsert {
                    first: source.start,
                    end: source.end,
                    destination,
                },
                undo_save: UndoSave::Continue,
                cursor_before: original,
                cursor_after: original,
            })
        });
        let target = if destination >= source.end {
            destination - count
        } else {
            destination
        };
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: target,
                byte: 0,
            },
            Pos {
                line: target + count - 1,
                byte: 0,
            },
        );
        self.set_cursor(original);
        self.unreported_move = Some(crate::readonly_warning::UnreportedMove {
            owner: id,
            version: self.buffer().version(),
            background,
        });
    }

    pub fn transfer_lines(
        &mut self,
        operation: LineTransfer,
        source: std::ops::Range<usize>,
        destination: usize,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        let total = self.buffer().line_count();
        if source.start >= source.end || source.end > total || destination > total {
            return Err("行番号が範囲外です".into());
        }
        let count = source.len();
        if operation == LineTransfer::Move && destination > source.start && destination < source.end
        {
            return Err("移動元の内部へは移動できません".into());
        }
        let target = if operation == LineTransfer::Move && destination >= source.end {
            destination - count
        } else {
            destination
        };
        let after = Pos {
            line: target + count - 1,
            byte: 0,
        };
        if operation == LineTransfer::Move
            && (destination == source.start || destination == source.end)
        {
            self.set_cursor(after);
            self.execute_motion(crate::Motion::FirstNonBlank, None);
            return Ok(());
        }
        if let Some(request) = self.readonly_warning_request() {
            if operation == LineTransfer::Copy {
                let id = self.windows[self.active_window].buffer;
                self.buffers[id].set_operation_marks(
                    Pos {
                        line: destination,
                        byte: 0,
                    },
                    Pos {
                        line: destination + count - 1,
                        byte: 0,
                    },
                );
            }
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::Transfer {
                    operation,
                    source,
                    destination,
                    print: None,
                },
                false,
            );
            return Ok(());
        }
        let original = self.windows[self.active_window].cursor;
        let mut text = line_text(self.buffer(), source.start, source.end);
        let insertion = if destination == total {
            text = text.slice(0..text.len() - 1);
            let mut appended = ByteText::from("\n");
            appended.push_text(&text);
            text = appended;
            self.buffer().len_bytes()
        } else {
            self.buffer()
                .pos_to_byte(Pos {
                    line: destination,
                    byte: 0,
                })
                .expect("destination line")
        };
        let inserted_bytes = text.len();
        let mut edits = vec![Edit {
            range: insertion..insertion,
            text,
        }];
        let policy = if operation == LineTransfer::Copy {
            MarkPolicy::Linewise {
                at: destination,
                deleted: 0,
                inserted: count,
            }
        } else {
            let mut start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: source.start,
                    byte: 0,
                })
                .expect("move start");
            let finish = if source.end == total {
                start -= 1;
                self.buffer().len_bytes()
            } else {
                self.buffer()
                    .pos_to_byte(Pos {
                        line: source.end,
                        byte: 0,
                    })
                    .expect("move end")
            };
            let shift = if destination < source.start {
                inserted_bytes
            } else {
                0
            };
            edits.push(Edit {
                range: start + shift..finish + shift,
                text: "".into(),
            });
            MarkPolicy::Move {
                first: source.start,
                end: source.end,
                destination,
            }
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits,
                mark_policy: policy,
                undo_save: UndoSave::Save,
                cursor_before: original,
                cursor_after: after,
            })
        });
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: target,
                byte: 0,
            },
            after,
        );
        self.buffers[id].set_change_mark(Pos {
            line: if operation == LineTransfer::Move {
                source.start.min(destination)
            } else {
                destination
            },
            byte: 0,
        });
        self.set_cursor(after);
        self.execute_motion(crate::Motion::FirstNonBlank, None);
        Ok(())
    }
}

impl Editor {
    fn formatted_report_line(&self, row: usize, numbered: bool, list: bool) -> String {
        let line = self.buffer().line_content(row).expect("current line");
        let mut text = String::new();
        let mut column = 0;
        for (byte, grapheme) in line.graphemes() {
            let first = grapheme.chars().next().expect("grapheme");
            let display = if grapheme == "\t" {
                if list {
                    "^I".to_owned()
                } else {
                    " ".repeat(8 - column % 8)
                }
            } else if let Some(raw) = line.raw_byte_at(byte) {
                format!("<{raw:02x}>{}", &grapheme[first.len_utf8()..])
            } else if first.is_ascii_control() {
                if first == '\x7f' {
                    "^?".to_owned()
                } else {
                    format!("^{}", char::from(first as u8 + 64))
                }
            } else if first.is_control() {
                format!("<{:02x}>", first as u32)
            } else {
                grapheme.into_owned()
            };
            column += self.ambiwidth().width(&display).max(1);
            text.push_str(&display);
        }
        if list {
            text.push('$');
        }
        if numbered {
            text = format!("{:>3} {text}", row + 1);
        }
        text
    }
    pub(super) fn report_substitute_line(&mut self, options: &crate::SubstituteOptions) {
        let text = self.formatted_report_line(self.cursor().0, options.numbered, options.list);
        if !self.record_global_read_print(&text) {
            self.report_substitute_message(text);
        }
    }

    pub fn report_current_line(&mut self, numbered: bool, list: bool) {
        let text = self.formatted_report_line(self.cursor().0, numbered, list);
        if !self.record_global_read_print(&text) {
            self.report_message(text);
        }
    }
    pub fn execute_print_range(&mut self, range: std::ops::Range<usize>) -> Result<(), String> {
        if self.buffer().is_empty_buffer() {
            let message = "E749: empty buffer".to_owned();
            self.report_text_cursor_message(message.clone());
            return Err(message);
        }
        if range.is_empty() {
            return Ok(());
        }
        self.clear_ex_line_context();
        let print_cursor = self.cursor();
        self.set_pcmark();
        self.set_cursor(Pos {
            line: range.end - 1,
            byte: 0,
        });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
        let columns = usize::from(self.cols).max(1);
        let mut output = Vec::new();
        for row in range {
            let line = self.formatted_report_line(row, false, false);
            let wrapped =
                HistoryOutput::wrap(std::slice::from_ref(&line), self.cols, self.ambiwidth());
            let full_row = wrapped
                .last()
                .is_some_and(|row| self.ambiwidth().width(row) == columns);
            if self.record_global_read_print(&line) {
                if full_row && self.global_print_follows_read() {
                    self.record_global_read_print("");
                }
            } else {
                output.push(line);
            }
        }
        if output.len() == 1 && self.ambiwidth().width(&output[0]) < columns {
            self.report_text_cursor_message(output.pop().unwrap());
        } else if !output.is_empty() {
            self.show_print_output(output, print_cursor);
        }
        self.check_pcmark();
        Ok(())
    }
}
