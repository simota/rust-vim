use crate::{Editor, Effect, RequestId};
pub(super) struct PendingShell {
    request: RequestId,
    shell: std::path::PathBuf,
    filter: Option<PendingFilter>,
    diagnostic: Option<String>,
    silence: crate::ExSilence,
    command_line_scroll: usize,
    continuation: Option<crate::input_queue::InputAction>,
}
struct PendingFilter {
    buffer: crate::BufferId,
    window: crate::WindowId,
    version: u64,
    lines: std::ops::Range<usize>,
    mode: ShellIoMode,
    keep_marks: bool,
    cursor: rv_core::Pos,
    temporary: bool,
    silence: crate::ExSilence,
    redraw_after_shell: bool,
    interactive: bool,
    previous_output: Vec<crate::MessageLine>,
    command_line_scroll: usize,
    operation_columns: [usize; 2],
    read_edit: bool,
    binary_override: Option<bool>,
    readonly_undo_reserved: bool,
    waiting_readonly: bool,
    readonly_background: Option<crate::readonly_warning::ReadonlyPreview>,
    preparation: Option<PendingFilterPreparation>,
}
struct PendingFilterPreparation {
    effect: Box<Effect>,
    input: Option<crate::QueuedKey>,
    silent: bool,
    previous_command: Option<rv_core::ByteText>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterPreparationError {
    pub error: rv_core::IoError,
    pub input_attempted: bool,
}
impl From<rv_core::IoError> for FilterPreparationError {
    fn from(error: rv_core::IoError) -> Self {
        Self {
            error,
            input_attempted: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellIoOptions {
    pub no_eol_at_end: bool,
    pub file_options: crate::FileIoOptions,
    pub temporary: bool,
    pub redirect: std::ffi::OsString,
    pub silence: crate::ExSilence,
}
impl Default for ShellIoOptions {
    fn default() -> Self {
        Self {
            no_eol_at_end: false,
            temporary: true,
            file_options: crate::FileIoOptions::default(),
            redirect: ">%s 2>&1".into(),
            silence: crate::ExSilence::Inherit,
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

pub const EMPTY_SHELL_DIAGNOSTIC: &str = "E91: 'shell' option is empty";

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
            if let Some(preparation) = filter.preparation.as_mut()
                && let Effect::RunFilter { shell_io, .. } = preparation.effect.as_mut()
            {
                shell_io.file_options = crate::FileIoOptions {
                    default_binary: shell_io.file_options.default_binary,
                    ..options
                };
            }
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
        self.execute_shell_os_with_silence(command, diagnostic, crate::ExSilence::Inherit)
    }

    pub fn execute_shell_os_with_silence(
        &mut self,
        command: &std::ffi::OsStr,
        diagnostic: Option<String>,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_ex.is_none()
            && self.pending_clipboard.is_none()
            && let Some(effects) = self.maybe_autowrite_for_shell(command, &diagnostic, silence)
        {
            return Ok(effects);
        }
        self.start_shell(command, diagnostic, None, silence)
    }

    pub(super) fn start_shell(
        &mut self,
        command: &std::ffi::OsStr,
        diagnostic: Option<String>,
        save_error: Option<String>,
        silence: crate::ExSilence,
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
        let mut bytes = command.as_bytes().iter().copied();
        while let Some(byte) = bytes.next() {
            if byte == b'!' && expanded.last() == Some(&b'\\') {
                // The quoting backslash may come from an inserted history command.
                expanded.pop();
                expanded.push(b'!');
                // Vim advances past the byte shifted into the old bang position.
                expanded.extend(bytes.next());
            } else if byte == b'!' {
                expanded.extend_from_slice(
                    self.last_shell_command
                        .as_ref()
                        .ok_or("E34: No previous command")?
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
            silence,
            command_line_scroll: 0,
            continuation: None,
        });
        let shellquote = match self.option("shellquote").expect("shellquote") {
            crate::OptionValue::Str(value) => value.clone(),
            _ => unreachable!("string option"),
        };
        let warn_modified = (silence == crate::ExSilence::Inherit
            || (silence == crate::ExSilence::Messages && save_error.is_some()))
            && !self.input_silent
            && matches!(self.option("warn"), Some(crate::OptionValue::Bool(true)))
            && self.any_buffer_is_modified();
        Ok(vec![Effect::RunShell {
            request,
            silence,
            warn_modified,
            save_error,
            command: expanded,
            shell: self.shell(),
            command_flag: self.shell_command_flag(),
            shellquote,
            xquote: self.shell_xquote(),
            xescape: self.shell_xescape(),
        }])
    }
    pub(super) fn is_plain_shell_pending(&self, request: RequestId) -> bool {
        self.pending_shell
            .as_ref()
            .is_some_and(|pending| pending.request == request && pending.filter.is_none())
    }
    pub fn defer_shell_ex_text(&mut self, command: rv_core::ByteText) -> bool {
        let Some(pending) = self.pending_shell.as_mut() else {
            return false;
        };
        pending.continuation = Some(crate::input_queue::InputAction::ExContinuation {
            command,
            input: self.current_input,
            output: None,
        });
        true
    }
    pub(super) fn finish_shell(
        &mut self,
        request: RequestId,
        result: Result<std::process::ExitStatus, rv_core::IoError>,
        acknowledged: bool,
    ) -> Vec<Effect> {
        if self
            .pending_shell
            .as_ref()
            .is_none_or(|pending| pending.request != request || pending.filter.is_some())
        {
            return Vec::new();
        }
        let pending = self.pending_shell.take().expect("matching shell request");
        let ignored_empty_shell = pending.silence == crate::ExSilence::MessagesAndErrors
            && result
                .as_ref()
                .is_err_and(|error| error.0 == EMPTY_SHELL_DIAGNOSTIC);
        if (result.is_ok() || ignored_empty_shell)
            && pending.diagnostic.is_none()
            && let Some(continuation) = pending.continuation
        {
            self.input.prepend_action(continuation);
        }
        let (report, diagnostic) = match result {
            Ok(_) if pending.silence != crate::ExSilence::Inherit => (None, None),
            Ok(status) => (
                pending
                    .diagnostic
                    .clone()
                    .or_else(|| shell_status_message(status, &pending.shell)),
                pending.diagnostic,
            ),
            Err(_) if pending.silence == crate::ExSilence::MessagesAndErrors => (None, None),
            Err(error) => (Some(error.0), None),
        };
        self.message = if acknowledged {
            diagnostic
        } else {
            report.clone()
        };
        if self.range_confirmation_io == Some(request) {
            if let Some(message) = report.as_ref() {
                self.append_range_completion(format!("\n{message}").as_bytes());
            }
            self.range_confirmation_io = None;
            self.range_confirmation_deferred = None;
        }
        let message = self.message.clone();
        let mut effects = self.finish_quickfix_program();
        effects.extend(self.drain_input());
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
        self.execute_filter_os_with_silence(command, lines, diagnostic, crate::ExSilence::Inherit)
    }

    pub fn execute_filter_os_with_silence(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        diagnostic: Option<String>,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.execute_filter_os_with_mark_policy(command, lines, diagnostic, silence, false)
    }

    pub fn execute_filter_os_with_mark_policy(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        diagnostic: Option<String>,
        silence: crate::ExSilence,
        keep_marks: bool,
    ) -> Result<Vec<Effect>, String> {
        self.execute_shell_io_with_silence(
            command,
            lines,
            ShellIoMode::Replace,
            diagnostic,
            silence,
            keep_marks,
        )
    }
    pub fn execute_shell_io_os(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_shell_io_with_silence(
            command,
            lines,
            mode,
            diagnostic,
            crate::ExSilence::Inherit,
            false,
        )
    }

    pub(super) fn execute_shell_io_with_silence(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
        silence: crate::ExSilence,
        keep_marks: bool,
    ) -> Result<Vec<Effect>, String> {
        let silence = silence.with_parent(self.ex_silence());
        if mode != ShellIoMode::Write
            && let Err(error) = self.ensure_modifiable()
        {
            if mode == ShellIoMode::Replace
                && self.ex_range_confirmation_is_interactive()
                && !self.input_silent
                && silence != crate::ExSilence::MessagesAndErrors
            {
                self.show_message_output(vec![error.clone()]);
                self.message = Some(error.clone());
            }
            return Err(error);
        }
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
        if command.is_empty()
            && matches!(self.option("shellquote"), Some(crate::OptionValue::Str(quote)) if quote.is_empty())
        {
            self.last_shell_command = Some(std::ffi::OsString::new());
            return Ok(Vec::new());
        }
        let snapshot = self.buffer().snapshot();
        let options = self.file_options();
        let mut effects = self.start_shell(command, diagnostic, None, silence)?;
        let Some(Effect::RunShell {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
            ..
        }) = effects.pop()
        else {
            unreachable!("shell execution request")
        };
        if command.is_empty() && shellquote.is_empty() {
            self.pending_shell = None;
            return Ok(Vec::new());
        }
        let temporary = matches!(
            self.option("shelltemp"),
            Some(crate::OptionValue::Bool(true))
        );
        let crate::OptionValue::Str(redirect) = self.option("shellredir").expect("shellredir")
        else {
            unreachable!("string option");
        };
        let redirect = redirect.clone();
        let operation_columns = ['[', ']'].map(|name| {
            self.buffer()
                .mark(name)
                .and_then(|pos| self.buffer().native_byte_column(pos))
                .unwrap_or(0)
        });
        self.filter_has_following_lines = lines.end < self.buffer().line_count()
            && (mode != ShellIoMode::Replace || silence == crate::ExSilence::Inherit);
        self.retain_silent_filter_echo = false;
        self.pending_shell.as_mut().expect("shell request").filter = Some(PendingFilter {
            buffer: self.windows[self.active_window].buffer,
            window: self.active_window,
            version: snapshot.version(),
            lines: lines.clone(),
            mode,
            keep_marks: keep_marks || !self.cpoptions_contains(b'R'),
            cursor: self.windows[self.active_window].cursor,
            temporary,
            silence,
            redraw_after_shell: redirect == ">",
            interactive: self.current_input.is_some() && !self.script_ex_active,
            previous_output: Vec::new(),
            command_line_scroll: 0,
            operation_columns,
            read_edit: false,
            binary_override: None,
            readonly_undo_reserved: false,
            waiting_readonly: false,
            readonly_background: None,
            preparation: None,
        });
        let prepare_temporary = temporary;
        let readonly_request = (mode != ShellIoMode::Write && !prepare_temporary)
            .then(|| self.readonly_warning_with_silence(silence))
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
            if readonly_request.is_none() && !prepare_temporary {
                self.with_context_marks(|buffer| {
                    if lines.end == 0 {
                        buffer.save_undo_before_start();
                    } else {
                        buffer.save_undo_lines(lines.end, 0, cursor);
                    }
                });
            }
        }
        if mode == ShellIoMode::Write && !temporary {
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
        let mut file_options = crate::FileIoOptions {
            default_binary: self.binary(),
            ..Default::default()
        };
        self.configure_file_encodings(
            &mut file_options,
            Some(self.windows[self.active_window].buffer),
        );
        self.configure_file_formats(
            &mut file_options,
            Some(self.windows[self.active_window].buffer),
        );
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
                file_options,
                temporary,
                silence,
                redirect,
            },
        };
        if prepare_temporary {
            let task = PendingFilterPreparation {
                effect: Box::new(effect.clone()),
                input: self.current_input,
                silent: self.input_silent,
                previous_command: self.last_command.clone(),
            };
            self.pending_shell
                .as_mut()
                .and_then(|shell| shell.filter.as_mut())
                .expect("filter preparation")
                .preparation = Some(task);
            return Ok(vec![Effect::PrepareFilter {
                request,
                filter: Box::new(effect),
            }]);
        }
        if temporary && mode != ShellIoMode::Read {
            self.no_eol_lines
                .remove(&self.windows[self.active_window].buffer);
        }
        if let Some(request) = readonly_request {
            Ok(self.warn_before_filter(request, effect))
        } else {
            Ok(vec![effect])
        }
    }
    fn warn_before_filter(&mut self, request: RequestId, effect: Effect) -> Vec<Effect> {
        let background = self.capture_readonly_background();
        self.pending_shell
            .as_mut()
            .and_then(|pending| pending.filter.as_mut())
            .expect("prepared filter")
            .readonly_background = Some(background);
        self.pending_shell
            .as_mut()
            .and_then(|shell| shell.filter.as_mut())
            .expect("prepared filter")
            .waiting_readonly = true;
        self.suspend_readonly(
            request,
            crate::readonly_warning::ReadonlyIntent::ShellFilter(Box::new(effect)),
            true,
        );
        vec![Effect::WarnReadonly { request }]
    }

    pub fn retain_silent_shell_io_messages(&mut self, messages: Vec<crate::MessageLine>) {
        if let Some(filter) = self
            .pending_shell
            .as_mut()
            .and_then(|shell| shell.filter.as_mut())
            && filter.silence != crate::ExSilence::Inherit
        {
            filter.previous_output = messages;
        }
    }

    pub(super) fn mark_wrapped_silent_shell_io(&mut self, scroll: usize) {
        if let Some(shell) = self
            .pending_shell
            .as_mut()
            .filter(|shell| shell.silence != crate::ExSilence::Inherit)
        {
            if let Some(filter) = &mut shell.filter {
                filter.command_line_scroll = scroll;
            } else {
                shell.command_line_scroll = scroll;
            }
        }
    }

    pub fn plain_shell_command_line_scroll(&self, request: RequestId) -> usize {
        self.pending_shell
            .as_ref()
            .filter(|shell| shell.request == request && shell.filter.is_none())
            .map_or(0, |shell| shell.command_line_scroll)
    }
    pub(super) fn cancel_filter_preparation(&mut self) {
        if self
            .pending_shell
            .as_ref()
            .and_then(|shell| shell.filter.as_ref())
            .is_some_and(|filter| filter.preparation.is_some())
        {
            self.pending_shell = None;
        }
    }
    pub fn filter_preparation_is_pending(&self) -> bool {
        self.pending_shell
            .as_ref()
            .and_then(|shell| shell.filter.as_ref())
            .is_some_and(|filter| filter.preparation.is_some())
    }
    pub fn filter_request_is_pending(&self, request: RequestId) -> bool {
        self.pending_shell
            .as_ref()
            .filter(|shell| shell.request == request)
            .and_then(|shell| shell.filter.as_ref())
            .is_some_and(|filter| {
                self.active_window == filter.window
                    && self.windows[self.active_window].buffer == filter.buffer
                    && self.buffer().version() == filter.version
            })
    }
    pub(super) fn finish_filter_preparation(
        &mut self,
        request: RequestId,
        result: Result<(), FilterPreparationError>,
    ) -> Vec<Effect> {
        self.finish_filter_preparation_result(request, result, false)
    }
    pub(super) fn finish_interrupted_filter_preparation(
        &mut self,
        request: RequestId,
        error: FilterPreparationError,
    ) -> Vec<Effect> {
        self.finish_filter_preparation_result(request, Err(error), true)
    }
    fn finish_filter_preparation_result(
        &mut self,
        request: RequestId,
        result: Result<(), FilterPreparationError>,
        interrupted: bool,
    ) -> Vec<Effect> {
        let Some(preparation) = self
            .pending_shell
            .as_mut()
            .filter(|shell| shell.request == request)
            .and_then(|shell| shell.filter.as_mut())
            .and_then(|filter| filter.preparation.take())
        else {
            return Vec::new();
        };
        self.current_input = preparation.input;
        self.input_silent = preparation.silent;
        if !self.filter_request_is_pending(request) {
            return self.finish_filter(
                request,
                Err(rv_core::IoError(
                    "filterの準備中にバッファが変更されました".into(),
                )),
            );
        }
        let input_attempted = result
            .as_ref()
            .map_or_else(|error| error.input_attempted, |()| true);
        if input_attempted {
            let filter = self
                .pending_shell
                .as_ref()
                .and_then(|shell| shell.filter.as_ref())
                .expect("prepared filter");
            if filter.mode != ShellIoMode::Read {
                let lines = filter.lines.clone();
                self.buffers[filter.buffer].set_native_operation_marks(
                    rv_core::Pos {
                        line: lines.start,
                        byte: 0,
                    },
                    rv_core::Pos {
                        line: lines.end - 1,
                        byte: 0,
                    },
                );
            }
        }
        if let Err(mut error) = result {
            let quiet_errors = matches!(
                preparation.effect.as_ref(),
                Effect::RunFilter { shell_io, .. }
                    if shell_io.silence == crate::ExSilence::MessagesAndErrors
            );
            if interrupted && quiet_errors {
                self.fail_global();
                self.flush_generated_input();
            }
            if interrupted && self.global.is_some() {
                error.error.0 = format!("{}\nInterrupted", error.error.0.trim_end_matches('\n'));
            }
            if error.input_attempted {
                if !interrupted {
                    self.no_eol_lines
                        .remove(&self.windows[self.active_window].buffer);
                }
            } else if !matches!(
                preparation.effect.as_ref(),
                Effect::RunFilter { shell_io, .. }
                    if shell_io.silence != crate::ExSilence::Inherit
            ) {
                self.filter_text_cursor_message = Some(error.error.0.clone());
                self.record_global_history_message(error.error.0.clone());
            }
            let effects = self.finish_filter(request, Err(error.error));
            if interrupted {
                self.mark_history_interrupted();
            }
            return effects;
        }
        if !matches!(
            preparation.effect.as_ref(),
            Effect::RunFilter {
                mode: ShellIoMode::Read,
                ..
            }
        ) {
            self.no_eol_lines
                .remove(&self.windows[self.active_window].buffer);
        }
        let writable = self
            .pending_shell
            .as_ref()
            .and_then(|shell| shell.filter.as_ref())
            .filter(|filter| filter.mode != ShellIoMode::Write)
            .map(|filter| filter.silence);
        if let Some(warning) =
            writable.and_then(|silence| self.readonly_warning_with_silence(silence))
        {
            let effects = self.warn_before_filter(warning, *preparation.effect);
            self.pending_readonly
                .as_mut()
                .expect("prepared filter warning")
                .previous_command = preparation.previous_command;
            effects
        } else {
            if writable.is_some() {
                self.reserve_readonly_filter_undo();
            }
            vec![*preparation.effect]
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
        let filter = self
            .pending_shell
            .as_mut()
            .and_then(|shell| shell.filter.as_mut())
            .expect("prepared readonly filter");
        filter.readonly_undo_reserved = true;
        filter.waiting_readonly = false;
    }
    pub(super) fn finish_filter(
        &mut self,
        request: RequestId,
        result: Result<FilterResult, rv_core::IoError>,
    ) -> Vec<Effect> {
        use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
        if self.pending_shell.as_ref().is_none_or(|pending| {
            pending.request != request
                || pending
                    .filter
                    .as_ref()
                    .is_none_or(|filter| filter.preparation.is_some() || filter.waiting_readonly)
        }) {
            return Vec::new();
        }
        let mut pending = self.pending_shell.take().expect("matching filter");
        let mut filter = pending.filter.expect("filter request");
        let stale = self.active_window != filter.window
            || self.windows[self.active_window].buffer != filter.buffer
            || self.buffer().version() != filter.version;
        let result = result.and_then(|result| {
            if stale {
                return Err(rv_core::IoError(
                    "filterの実行中にバッファが変更されました".into(),
                ));
            }
            Ok(result)
        });
        let empty_shell_error = if pending.shell.as_os_str().is_empty() {
            match &result {
                Ok(_) => Some(EMPTY_SHELL_DIAGNOSTIC.to_owned()),
                Err(error) if error.0.lines().next() == Some(EMPTY_SHELL_DIAGNOSTIC) => {
                    Some(error.0.clone())
                }
                Err(_) => None,
            }
        } else {
            None
        };
        if empty_shell_error.is_some()
            && filter.silence == crate::ExSilence::MessagesAndErrors
            && pending.diagnostic.is_none()
            && let Some(continuation) = pending.continuation.take()
        {
            self.input.prepend_action(continuation);
        }
        let background = (empty_shell_error.is_some()
            && filter.interactive
            && filter.silence != crate::ExSilence::MessagesAndErrors)
            .then(|| self.capture_readonly_background());
        match result {
            Err(error) => {
                if let Some(error) = empty_shell_error {
                    self.set_cursor(filter.cursor);
                    return self.finish_empty_shell_filter(&filter, error, background);
                }
                if filter.mode != ShellIoMode::Replace {
                    self.set_cursor(filter.cursor);
                }
                if filter.silence == crate::ExSilence::MessagesAndErrors {
                    if stale {
                        self.fail_global();
                        self.flush_generated_input();
                    }
                    self.clear_message();
                    self.clear_completed_command_line_echo();
                    return self.drain_input();
                }
                if filter.silence == crate::ExSilence::Messages {
                    self.report_text_cursor_message(error.0.clone());
                    if filter.interactive && !self.show_silent_global_error(&error.0) {
                        if filter.previous_output.is_empty() {
                            self.show_silent_normal_error();
                        }
                        if self.history_output.is_none() || !filter.previous_output.is_empty() {
                            let display =
                                self.presentation_message().unwrap_or(&error.0).to_owned();
                            filter
                                .previous_output
                                .push(crate::MessageLine::new(error.0.into_bytes(), display));
                            self.show_message_output_lines(filter.previous_output);
                            if let Some(output) = self.history_output.as_mut() {
                                output.command_line_scroll = filter.command_line_scroll;
                            }
                        }
                    }
                    self.fail_global();
                    self.flush_generated_input();
                    return self.drain_input();
                }
                let messages: Vec<String> = error.0.lines().map(str::to_owned).collect();
                let background = self.capture_readonly_background();
                self.fail_global();
                self.flush_generated_input();
                self.message = Some(error.0);
                if messages.len() > 1 {
                    if self.global.is_some() {
                        for message in messages {
                            self.record_global_history_message(message);
                        }
                    } else {
                        self.show_history_messages(background, messages);
                    }
                }
            }
            Ok(result) => {
                if empty_shell_error.is_none()
                    && pending.diagnostic.is_none()
                    && let Some(continuation) = pending.continuation
                {
                    self.input.prepend_action(continuation);
                }
                if filter.mode != ShellIoMode::Write {
                    let count = result.output.as_ref().map_or(0, |t| t.split_count('\n'));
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
                    self.set_buffer_binary(filter.buffer, binary, true);
                }
                if filter.read_edit
                    && filter.temporary
                    && filter.mode == ShellIoMode::Read
                    && let Some(options) = result.file_options
                {
                    self.set_file_options_for(filter.buffer, options);
                    self.sync_file_option_values(filter.buffer);
                    self.record_saved_file_options(filter.buffer);
                }
                if filter.mode != ShellIoMode::Replace {
                    self.finish_shell_io(&filter, result.output);
                    if let Some(error) = empty_shell_error {
                        if filter.mode == ShellIoMode::Read {
                            self.set_buffer_modified(filter.buffer, true);
                        }
                        return self.finish_empty_shell_filter(&filter, error, background);
                    }
                    if filter.silence != crate::ExSilence::Inherit {
                        self.clear_message();
                        self.clear_completed_command_line_echo();
                        return self.drain_input();
                    }
                    self.message = pending
                        .diagnostic
                        .or_else(|| shell_status_message(result.status, &pending.shell));
                    let message = self.message.clone();
                    let effects = self.drain_input();
                    if self.message.is_none() && self.history_output.is_none() {
                        self.message = message;
                    }
                    return effects;
                }
                let at = filter.lines.start;
                let deleted = filter.lines.len();
                let inserted = result
                    .output
                    .as_ref()
                    .map_or(0, |text| text.split_count('\n'));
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
                            keep_marks: filter.keep_marks,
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
                if let Some(error) = empty_shell_error {
                    return self.finish_empty_shell_filter(&filter, error, background);
                }
                let quiet = filter.silence != crate::ExSilence::Inherit;
                if quiet {
                    self.clear_message();
                    if !result.status.success() || filter.redraw_after_shell {
                        self.clear_completed_command_line_echo();
                        self.screen_redraw_generation =
                            self.screen_redraw_generation.wrapping_add(1);
                    }
                } else {
                    self.message = pending
                        .diagnostic
                        .or_else(|| shell_status_message(result.status, &pending.shell));
                }
                let report = self.report_threshold();
                if !quiet
                    && self.message.is_none()
                    && let Some(background) = filter.readonly_background.take()
                {
                    if filter.lines.len() > report {
                        self.show_readonly_history_messages(
                            background,
                            vec![format!("{} lines filtered", filter.lines.len())],
                        );
                    } else {
                        self.message = Some(crate::READONLY_WARNING.into());
                        self.filter_text_cursor_message = self.message.clone();
                    }
                } else if !quiet && self.message.is_none() && filter.lines.len() > report {
                    self.filter_text_cursor_message =
                        Some(format!("{} lines filtered", filter.lines.len()));
                    self.message = self.filter_text_cursor_message.clone();
                } else if self.message.is_none()
                    && let Some(echo) = self.completed_command_line_echo()
                {
                    let mut text = String::new();
                    let mut column = 0;
                    for cell in &echo.cells {
                        text.push_str(&" ".repeat(cell.column - column));
                        text.push_str(&cell.text);
                        column = cell.column + cell.width;
                    }
                    self.filter_text_cursor_message = Some(text);
                    self.message = self.filter_text_cursor_message.clone();
                    self.retain_silent_filter_echo = quiet;
                }
            }
        }
        let message = self.message.clone();
        let effects = self.drain_input();
        if self.message.is_none() && self.history_output.is_none() {
            self.message = message;
        }
        effects
    }
}

impl Editor {
    fn finish_empty_shell_filter(
        &mut self,
        filter: &PendingFilter,
        error: String,
        mut background: Option<crate::readonly_warning::ReadonlyPreview>,
    ) -> Vec<Effect> {
        if let Some(background) = background.as_mut() {
            background.command = if filter.mode == ShellIoMode::Write
                && filter.silence == crate::ExSilence::Inherit
            {
                self.completed_command_line_echo()
                    .map(crate::CommandLineEcho::physical_text)
            } else {
                None
            };
        }
        self.clear_completed_command_line_echo();
        if filter.silence == crate::ExSilence::MessagesAndErrors {
            self.clear_message();
        } else {
            self.fail_global();
            self.flush_generated_input();
            if let Some(background) = background {
                let mut messages: Vec<_> = error.lines().map(str::to_owned).collect();
                if !filter.temporary
                    && filter.mode == ShellIoMode::Replace
                    && filter.lines.len() > self.report_threshold()
                {
                    messages.push(format!("{} lines filtered", filter.lines.len()));
                }
                self.show_history_messages(background, messages);
            } else {
                self.report_message(error);
            }
        }
        self.drain_input()
    }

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
        let count = output.as_ref().map_or(0, |text| text.split_count('\n'));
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
