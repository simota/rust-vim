use crate::{Editor, Effect, RequestId};
pub(super) struct PendingShell {
    request: RequestId,
    shell: std::path::PathBuf,
    filter: Option<PendingFilter>,
    diagnostic: Option<String>,
}
struct PendingFilter {
    buffer: crate::BufferId,
    window: crate::WindowId,
    version: u64,
    lines: std::ops::Range<usize>,
    mode: ShellIoMode,
    cursor: rv_core::Pos,
    temporary: bool,
    operation_columns: [usize; 2],
    read_edit: bool,
    binary_override: Option<bool>,
    readonly_undo_reserved: bool,
    readonly_background: Option<crate::readonly_warning::ReadonlyPreview>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellIoOptions {
    pub no_eol_at_end: bool,
    pub file_options: crate::FileIoOptions,
    pub temporary: bool,
    pub redirect: std::ffi::OsString,
}
impl Default for ShellIoOptions {
    fn default() -> Self {
        Self {
            no_eol_at_end: false,
            temporary: true,
            file_options: crate::FileIoOptions::default(),
            redirect: ">%s 2>&1".into(),
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellIoMode {
    Replace,
    Read,
    Write,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterResult {
    pub no_eol: bool,
    pub status: std::process::ExitStatus,
    pub output: Option<rv_core::ByteText>,
    pub file_options: Option<rv_core::FileOptions>,
}

/// Vim uses 122 as its reserved exec failure status on Unix.
pub fn shell_status_message(
    status: std::process::ExitStatus,
    shell: &std::path::Path,
) -> Option<String> {
    match status.code() {
        Some(0) => None,
        Some(122) => Some(format!("Cannot execute shell {}", shell.display())),
        Some(code) => Some(format!("shell returned {code}")),
        None => Some("Command terminated".into()),
    }
}

impl Editor {
    pub(super) fn configure_filter_options(&mut self, options: crate::FileIoOptions) {
        if let Some(filter) = self
            .pending_shell
            .as_mut()
            .and_then(|pending| pending.filter.as_mut())
        {
            filter.read_edit = options.read_edit;
            filter.binary_override = options.binary;
        }
    }
    pub fn execute_shell(&mut self, command: &str) -> Result<Vec<Effect>, String> {
        self.execute_shell_os(std::ffi::OsStr::new(command))
    }
    pub fn execute_shell_os(&mut self, command: &std::ffi::OsStr) -> Result<Vec<Effect>, String> {
        self.execute_shell_os_with_diagnostic(command, None)
    }
    pub fn execute_shell_os_with_diagnostic(
        &mut self,
        command: &std::ffi::OsStr,
        diagnostic: Option<String>,
    ) -> Result<Vec<Effect>, String> {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        if self.pending_shell.is_some()
            || self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
        {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        let mut expanded = Vec::new();
        let mut bytes = command.as_bytes().iter().copied().peekable();
        if command.is_empty() {
            expanded.extend_from_slice(
                self.last_shell_command
                    .as_ref()
                    .ok_or("前のシェルコマンドがありません")?
                    .as_bytes(),
            );
        }
        while let Some(byte) = bytes.next() {
            if byte == b'\\' && bytes.peek() == Some(&b'!') {
                bytes.next();
                expanded.push(b'!');
            } else if byte == b'!' {
                expanded.extend_from_slice(
                    self.last_shell_command
                        .as_ref()
                        .ok_or("前のシェルコマンドがありません")?
                        .as_bytes(),
                );
            } else {
                expanded.push(byte);
            }
        }
        let expanded = std::ffi::OsString::from_vec(expanded);
        self.last_shell_command = Some(expanded.clone());
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        if let Some(message) = &diagnostic {
            self.fail_global();
            self.flush_generated_input();
            self.message = Some(message.clone());
        }
        self.pending_shell = Some(PendingShell {
            request,
            shell: self.shell(),
            filter: None,
            diagnostic,
        });
        let shellquote = match self.option("shellquote").expect("shellquote") {
            crate::OptionValue::Str(value) => value.clone(),
            _ => unreachable!("string option"),
        };
        Ok(vec![Effect::RunShell {
            request,
            command: expanded,
            shell: self.shell(),
            command_flag: self.shell_command_flag(),
            shellquote,
            xquote: self.shell_xquote(),
            xescape: self.shell_xescape(),
        }])
    }
    pub(super) fn finish_shell(
        &mut self,
        request: RequestId,
        result: Result<std::process::ExitStatus, rv_core::IoError>,
    ) -> Vec<Effect> {
        if self
            .pending_shell
            .as_ref()
            .is_none_or(|pending| pending.request != request || pending.filter.is_some())
        {
            return Vec::new();
        }
        let pending = self.pending_shell.take().expect("matching shell request");
        self.message = match result {
            Ok(status) => pending
                .diagnostic
                .or_else(|| shell_status_message(status, &pending.shell)),
            Err(error) => Some(error.0),
        };
        let message = self.message.clone();
        let effects = self.drain_input();
        if self.message.is_none() {
            self.message = message;
        }
        effects
    }
}

impl Editor {
    pub fn execute_filter_os(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_filter_os_with_diagnostic(command, lines, None)
    }
    pub fn execute_filter_os_with_diagnostic(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        diagnostic: Option<String>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_shell_io_os(command, lines, ShellIoMode::Replace, diagnostic)
    }
    pub fn execute_shell_io_os(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
    ) -> Result<Vec<Effect>, String> {
        if (lines.is_empty() && mode != ShellIoMode::Read) || lines.end > self.buffer().line_count()
        {
            return Err("filterの行範囲が不正です".into());
        }
        if self.pending_shell.is_some()
            || self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
        {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        if command.is_empty() {
            self.last_shell_command = Some(std::ffi::OsString::new());
            return Ok(Vec::new());
        }
        let snapshot = self.buffer().snapshot();
        let options = self.file_options();
        let mut effects = self.execute_shell_os_with_diagnostic(command, diagnostic)?;
        let Some(Effect::RunShell {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
        }) = effects.pop()
        else {
            unreachable!("shell execution request")
        };
        if command.is_empty() {
            self.pending_shell = None;
            return Ok(Vec::new());
        }
        let temporary = matches!(
            self.option("shelltemp"),
            Some(crate::OptionValue::Bool(true))
        );
        let operation_columns = ['[', ']'].map(|name| {
            self.buffer()
                .mark(name)
                .and_then(|pos| self.buffer().native_byte_column(pos))
                .unwrap_or(0)
        });
        self.pending_shell.as_mut().expect("shell request").filter = Some(PendingFilter {
            buffer: self.windows[self.active_window].buffer,
            window: self.active_window,
            version: snapshot.version(),
            lines: lines.clone(),
            mode,
            cursor: self.windows[self.active_window].cursor,
            temporary,
            operation_columns,
            read_edit: false,
            binary_override: None,
            readonly_undo_reserved: false,
            readonly_background: None,
        });
        let readonly_request = (mode != ShellIoMode::Write)
            .then(|| self.readonly_warning_request())
            .flatten();
        if mode == ShellIoMode::Read {
            let cursor = rv_core::Pos {
                line: if temporary {
                    lines.start
                } else {
                    lines.end.saturating_sub(1)
                },
                byte: 0,
            };
            self.set_cursor(cursor);
            if readonly_request.is_none() {
                self.with_context_marks(|buffer| {
                    if lines.end == 0 {
                        buffer.save_undo_before_start();
                    } else {
                        buffer.save_undo_lines(lines.end, 0, cursor);
                    }
                });
            }
        }
        if mode == ShellIoMode::Write {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].set_native_operation_marks(
                rv_core::Pos {
                    line: lines.start,
                    byte: if temporary { 0 } else { operation_columns[0] },
                },
                rv_core::Pos {
                    line: lines.end - 1,
                    byte: if temporary { 0 } else { operation_columns[1] },
                },
            );
        }
        if mode == ShellIoMode::Replace {
            self.set_cursor(rv_core::Pos {
                line: lines.start,
                byte: 0,
            });
        }
        let effect = Effect::RunFilter {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
            snapshot,
            lines: lines.clone(),
            options,
            mode,
            shell_io: ShellIoOptions {
                no_eol_at_end: self
                    .no_eol_lines
                    .get(&self.windows[self.active_window].buffer)
                    == Some(&lines.end),
                file_options: crate::FileIoOptions {
                    default_binary: self.binary(),
                    ..Default::default()
                },
                temporary,
                redirect: match self.option("shellredir").expect("shellredir") {
                    crate::OptionValue::Str(value) => value.clone(),
                    _ => unreachable!("string option"),
                },
            },
        };
        if temporary && mode != ShellIoMode::Read {
            self.no_eol_lines
                .remove(&self.windows[self.active_window].buffer);
        }
        if let Some(request) = readonly_request {
            let background = self.capture_readonly_background();
            self.pending_shell
                .as_mut()
                .and_then(|pending| pending.filter.as_mut())
                .expect("prepared filter")
                .readonly_background = Some(background);
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::ShellFilter(Box::new(effect)),
                true,
            );
            Ok(vec![Effect::WarnReadonly { request }])
        } else {
            Ok(vec![effect])
        }
    }
    pub(super) fn reserve_readonly_filter_undo(&mut self) {
        let filter = self
            .pending_shell
            .as_ref()
            .and_then(|shell| shell.filter.as_ref())
            .expect("prepared readonly filter");
        let after = filter.lines.end;
        let cursor = self.windows[self.active_window].cursor;
        self.with_context_marks(|buffer| {
            if after == 0 {
                buffer.save_undo_before_start();
            } else {
                buffer.save_undo_lines(after, 0, cursor);
            }
        });
        self.pending_shell
            .as_mut()
            .and_then(|shell| shell.filter.as_mut())
            .expect("prepared readonly filter")
            .readonly_undo_reserved = true;
    }
    pub(super) fn finish_filter(
        &mut self,
        request: RequestId,
        result: Result<FilterResult, rv_core::IoError>,
    ) -> Vec<Effect> {
        use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
        if self
            .pending_shell
            .as_ref()
            .is_none_or(|pending| pending.request != request || pending.filter.is_none())
        {
            return Vec::new();
        }
        let pending = self.pending_shell.take().expect("matching filter");
        let mut filter = pending.filter.expect("filter request");
        let result = result.and_then(|result| {
            if self.active_window != filter.window
                || self.windows[self.active_window].buffer != filter.buffer
                || self.buffer().version() != filter.version
            {
                return Err(rv_core::IoError(
                    "filterの実行中にバッファが変更されました".into(),
                ));
            }
            Ok(result)
        });
        match result {
            Err(error) => {
                if filter.mode != ShellIoMode::Replace {
                    self.set_cursor(filter.cursor);
                }
                self.fail_global();
                self.flush_generated_input();
                self.message = Some(error.0);
            }
            Ok(result) => {
                if filter.mode != ShellIoMode::Write {
                    let count = result.output.as_ref().map_or(0, |t| t.split('\n').count());
                    let end = if filter.mode == ShellIoMode::Read {
                        filter.lines.end + count
                    } else {
                        filter.lines.start + count
                    };
                    self.record_read_eol(
                        filter.buffer,
                        (result.no_eol && count > 0).then_some(end),
                    );
                }
                if filter.temporary
                    && filter.mode == ShellIoMode::Read
                    && let Some(binary) = filter.binary_override
                {
                    self.set_buffer_binary(filter.buffer, binary);
                }
                if filter.read_edit
                    && filter.temporary
                    && filter.mode == ShellIoMode::Read
                    && let Some(options) = result.file_options
                {
                    self.set_file_options_for(filter.buffer, options);
                }
                if filter.mode != ShellIoMode::Replace {
                    self.finish_shell_io(&filter, result.output);
                    self.message = pending
                        .diagnostic
                        .or_else(|| shell_status_message(result.status, &pending.shell));
                    let message = self.message.clone();
                    let effects = self.drain_input();
                    if self.message.is_none() {
                        self.message = message;
                    }
                    return effects;
                }
                let at = filter.lines.start;
                let deleted = filter.lines.len();
                let inserted = result
                    .output
                    .as_ref()
                    .map_or(0, |text| text.split('\n').count());
                let mut text = result.output.unwrap_or_else(|| ByteText::from(""));
                let mut start = self
                    .buffer()
                    .pos_to_byte(Pos { line: at, byte: 0 })
                    .expect("filter start");
                let end = if filter.lines.end == self.buffer().line_count() {
                    if inserted == 0 && at > 0 {
                        start -= 1;
                    }
                    self.buffer().len_bytes()
                } else {
                    if inserted > 0 {
                        text.push('\n');
                    }
                    self.buffer()
                        .pos_to_byte(Pos {
                            line: filter.lines.end,
                            byte: 0,
                        })
                        .expect("filter end")
                };
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        edits: vec![Edit {
                            range: start..end,
                            text,
                        }],
                        mark_policy: MarkPolicy::Filter {
                            at,
                            deleted,
                            inserted,
                        },
                        undo_save: if filter.readonly_undo_reserved {
                            UndoSave::Continue
                        } else {
                            UndoSave::Save
                        },
                        cursor_before: Pos {
                            line: if filter.temporary {
                                at
                            } else {
                                filter.lines.end - 1
                            },
                            byte: 0,
                        },
                        cursor_after: Pos { line: at, byte: 0 },
                    })
                });
                let id = filter.buffer;
                self.buffers[id].set_operation_marks(
                    Pos { line: at, byte: 0 },
                    (at + inserted)
                        .checked_sub(1)
                        .map(|line| Pos { line, byte: 0 }),
                );
                if !filter.temporary {
                    self.buffers[id].set_native_operation_marks(
                        Pos {
                            line: at,
                            byte: filter.operation_columns[0],
                        },
                        (at + inserted)
                            .checked_sub(1)
                            .map_or(Pos::default(), |line| Pos {
                                line,
                                byte: filter.operation_columns[1],
                            }),
                    );
                    if at + inserted == 0 {
                        self.buffers[id].set_operation_marks(Pos { line: at, byte: 0 }, None);
                    }
                }
                self.buffers[id].set_change_mark(Pos { line: at, byte: 0 });
                self.set_cursor(Pos { line: at, byte: 0 });
                self.execute_motion(crate::Motion::FirstNonBlank, None);
                self.message = pending
                    .diagnostic
                    .or_else(|| shell_status_message(result.status, &pending.shell));
                if self.message.is_none()
                    && let Some(background) = filter.readonly_background.take()
                {
                    if filter.lines.len() > 2 {
                        self.show_readonly_history_messages(
                            background,
                            vec![format!("{} lines filtered", filter.lines.len())],
                        );
                    } else {
                        self.message = Some(crate::READONLY_WARNING.into());
                    }
                }
            }
        }
        let message = self.message.clone();
        let effects = self.drain_input();
        if self.message.is_none() {
            self.message = message;
        }
        effects
    }
}

impl Editor {
    fn finish_shell_io(&mut self, pending: &PendingFilter, output: Option<rv_core::ByteText>) {
        use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
        let id = pending.buffer;
        let after = if pending.mode == ShellIoMode::Read {
            pending.lines.end
        } else {
            pending.lines.start
        };
        if pending.mode == ShellIoMode::Write {
            self.buffers[id].set_native_operation_marks(
                Pos {
                    line: after,
                    byte: if pending.temporary {
                        0
                    } else {
                        pending.operation_columns[0]
                    },
                },
                Pos {
                    line: pending.lines.end - 1,
                    byte: if pending.temporary {
                        0
                    } else {
                        pending.operation_columns[1]
                    },
                },
            );
            self.set_cursor(pending.cursor);
            return;
        }
        let count = output.as_ref().map_or(0, |text| text.split('\n').count());
        if let Some(mut text) = output {
            let buffer = self.buffer();
            let (at, text) = if after == buffer.line_count() {
                let mut joined = ByteText::from("\n");
                joined.push_text(&text);
                (buffer.len_bytes(), joined)
            } else {
                text.push('\n');
                (
                    buffer
                        .pos_to_byte(Pos {
                            line: after,
                            byte: 0,
                        })
                        .expect("read insertion"),
                    text,
                )
            };
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: at..at,
                        text,
                    }],
                    mark_policy: MarkPolicy::Linewise {
                        at: after,
                        deleted: 0,
                        inserted: count,
                    },
                    undo_save: UndoSave::Continue,
                    cursor_before: pending.cursor,
                    cursor_after: Pos {
                        line: (after + count).saturating_sub(1),
                        byte: 0,
                    },
                })
            });
            self.buffers[id].set_change_mark(Pos {
                line: after,
                byte: 0,
            });
        }
        if !pending.temporary && count == 0 {
            self.buffers[id].set_change_mark(Pos {
                line: after,
                byte: 0,
            });
        }
        self.buffers[id].clear_operation_marks();
        self.buffers[id].set_operation_marks(
            Pos {
                line: after,
                byte: 0,
            },
            Pos {
                line: (after + count).saturating_sub(1),
                byte: 0,
            },
        );
        if !pending.temporary {
            self.buffers[id].set_native_operation_marks(
                Pos {
                    line: after,
                    byte: pending.operation_columns[0],
                },
                Pos {
                    line: (after + count).saturating_sub(1),
                    byte: pending.operation_columns[1],
                },
            );
        }
        if after + count == 0 {
            self.buffers[id].clear_operation_marks();
            self.buffers[id].set_mark('[', Pos::default());
        }
        self.set_cursor(Pos {
            line: (after + count)
                .saturating_sub(1)
                .min(self.buffer().line_count() - 1),
            byte: 0,
        });
        if after + count > 0 {
            self.execute_motion(crate::Motion::FirstNonBlank, None);
        }
    }
}
