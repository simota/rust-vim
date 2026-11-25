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
    pub fn ex_transfer_line_report(
        &self,
        operation: LineTransfer,
        count: usize,
        silence: crate::ExSilence,
    ) -> Option<crate::MessageLine> {
        if silence != crate::ExSilence::Inherit || self.global_is_active() {
            return None;
        }
        match operation {
            LineTransfer::Copy => self.line_delta_report(count as isize),
            LineTransfer::Move => (count > self.report_threshold()).then(|| {
                let label = if count == 1 { "line" } else { "lines" };
                format!("{count} {label} moved")
            }),
        }
        .map(Into::into)
    }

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
        self.transfer_lines_with_silence(operation, source, destination, crate::ExSilence::Inherit)
    }

    pub fn transfer_lines_with_silence(
        &mut self,
        operation: LineTransfer,
        source: std::ops::Range<usize>,
        destination: usize,
        silence: crate::ExSilence,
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
        if let Some(request) = self.readonly_warning_with_silence(silence) {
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
    pub fn set_startup_print_buffering(&mut self, enabled: bool) {
        if !enabled {
            self.startup_terminal_resets.clear();
        }
        self.startup_prints = enabled.then(Vec::new);
        self.startup_edit_snapshot = None;
    }
    pub fn take_startup_prints(&mut self) -> Vec<Vec<u8>> {
        self.startup_prints
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }
    fn buffer_startup_print(&mut self, line: &crate::MessageLine) -> bool {
        let Some(prints) = self
            .startup_prints
            .as_mut()
            .filter(|_| self.startup_source.is_some())
        else {
            return false;
        };
        prints.push(if line.bytes().is_empty() {
            vec![b' ']
        } else {
            line.bytes().to_vec()
        });
        true
    }
    pub(super) fn formatted_report_line(
        &self,
        row: usize,
        numbered: bool,
        list: bool,
    ) -> crate::MessageLine {
        let buffer = self.buffer();
        let line = buffer.line_content(row).expect("current line");
        let start = buffer
            .pos_to_byte(Pos { line: row, byte: 0 })
            .expect("line start");
        let text = buffer.byte_text(start..start + line.len_bytes());
        let message = crate::native_message::format_print_line(
            &text.to_bytes(),
            self.text_metrics(),
            list,
            self.file_options().format == crate::FileFormat::Mac,
        );
        if numbered || self.option("number") == Some(&crate::OptionValue::Bool(true)) {
            let gutter =
                Self::gutter_for_lines(buffer.line_count(), Some(self.number_width_option()));
            // An out-of-range global setting can be inherited by a new buffer.
            // Vim uses a 30-byte number prefix buffer, including its NUL.
            const MAX_PREFIX_BYTES: usize = 29;
            let number = (row + 1).to_string();
            let width = usize::from(gutter - 1).min(MAX_PREFIX_BYTES + number.len());
            let mut prefix = format!("{number:>width$} ");
            prefix.truncate(MAX_PREFIX_BYTES);
            message.with_prefix(&prefix)
        } else {
            message
        }
    }

    pub(super) fn report_substitute_line(&mut self, options: &crate::SubstituteOptions) {
        if !options.shows_reports() {
            return;
        }
        let line = self.formatted_report_line(self.cursor().0, options.numbered, options.list);
        if !self.buffer_startup_print(&line) && !self.record_global_output_line(&line) {
            self.substitute_reports = vec![line.clone()];
            self.report_text_cursor_message_lines(vec![line]);
        }
    }

    pub fn report_current_line(&mut self, numbered: bool, list: bool) {
        self.report_current_line_with_messages(numbered, list, &mut Vec::new());
    }

    pub fn report_current_line_with_messages(
        &mut self,
        numbered: bool,
        list: bool,
        messages: &mut Vec<crate::MessageLine>,
    ) {
        let line = self.formatted_report_line(self.cursor().0, numbered, list);
        if !self.buffer_startup_print(&line) && !self.record_global_output_line(&line) {
            messages.push(line);
            self.report_text_cursor_message_lines(messages.clone());
            if messages.len() == 1 {
                self.text_cursor_message.as_mut().unwrap().keep_cursor = false;
            }
        }
    }
    pub fn execute_print_range(&mut self, range: std::ops::Range<usize>) -> Result<(), String> {
        self.execute_print_range_with_messages(range, &mut Vec::new())
    }

    pub fn execute_print_range_with_messages(
        &mut self,
        range: std::ops::Range<usize>,
        output: &mut Vec<crate::MessageLine>,
    ) -> Result<(), String> {
        self.execute_formatted_print_range(range, false, false, output)
    }

    pub fn execute_formatted_print_range(
        &mut self,
        range: std::ops::Range<usize>,
        numbered: bool,
        list: bool,
        output: &mut Vec<crate::MessageLine>,
    ) -> Result<(), String> {
        self.execute_print_with_silence(range, numbered, list, output, false)
    }

    pub fn execute_print_with_silence(
        &mut self,
        range: std::ops::Range<usize>,
        numbered: bool,
        list: bool,
        output: &mut Vec<crate::MessageLine>,
        silent: bool,
    ) -> Result<(), String> {
        if self.buffer().is_empty_buffer() {
            let message = "E749: empty buffer".to_owned();
            if output.is_empty() {
                self.report_text_cursor_message(message.clone());
                return Err(message);
            }
            output.push(message.into());
            self.report_text_cursor_message_lines(output.clone());
            return Err(self.message().expect("print error").to_owned());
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
        if silent {
            self.silent_print_moves_message_cursor();
            self.check_pcmark();
            return Ok(());
        }
        let columns = usize::from(self.cols).max(1);
        let initial = output.len();
        for row in range {
            let line = self.formatted_report_line(row, numbered, list);
            if self.buffer_startup_print(&line) {
                continue;
            }
            if self.record_global_output_line(&line) {
                if self.global_print_follows_read()
                    && line.wrap_print(self.cols, self.ambiwidth()).map_or_else(
                        || {
                            HistoryOutput::wrap(
                                &[line.display().to_owned()],
                                self.cols,
                                self.ambiwidth(),
                            )
                            .last()
                            .is_some_and(|row| self.ambiwidth().width(row) == columns)
                        },
                        |(_, offsets)| offsets.last() == Some(&line.display().len()),
                    )
                {
                    self.record_global_output_line(&String::new().into());
                }
            } else {
                output.push(line);
            }
        }
        if output.len() != initial {
            if output.len() == 1
                && output[0].fits_footer(self.message_footer_columns(), self.ambiwidth())
            {
                self.report_text_cursor_message_lines(output.clone());
            } else {
                self.show_print_output(output.clone(), print_cursor, initial != 0);
            }
        }
        self.check_pcmark();
        Ok(())
    }
}
