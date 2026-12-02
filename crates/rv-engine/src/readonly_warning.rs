use crate::{BufferId, Command, Editor, Effect, QueuedKey, RequestId};
use std::ops::Range;

pub const READONLY_WARNING: &str = "W10: Warning: Changing a readonly file";

pub(super) struct ReadonlyPreview {
    pub(super) tabstop: std::num::NonZeroUsize,
    pub(super) buffer: rv_core::Buffer,
    pub(super) cursor: (usize, usize),
    pub(super) viewport: (usize, usize),
    pub(super) highlight: Option<crate::SearchPreviewMatch>,
    pub(super) command: Option<String>,
}

pub(super) struct ReadonlyReadReport {
    pub(super) diagnostic: String,
    pub(super) complete: bool,
}

pub(super) struct UnreportedMove {
    pub(super) owner: BufferId,
    pub(super) version: u64,
    pub(super) background: ReadonlyPreview,
}

pub(super) struct PendingReadonly {
    pub(super) request: RequestId,
    buffer: BufferId,
    intent: ReadonlyIntent,
    after: rv_core::ByteText,
    line_messages: Vec<crate::MessageLine>,
    file_diagnostic: Option<crate::FilenameDiagnostic>,
    pub(super) previous_command: Option<rv_core::ByteText>,
    announced: bool,
    input: Option<QueuedKey>,
    silent: bool,
    read_current_file: bool,
}

pub(super) enum ReadonlyIntent {
    Normal(Command),
    ExUndo,
    History {
        target: rv_core::HistoryTarget,
        normal: bool,
        absolute: bool,
    },
    Delete {
        count: u32,
        register: Option<crate::RegisterName>,
    },
    CaseRange {
        op: crate::Operator,
        result: crate::MotionResult,
    },
    OperateRange {
        op: crate::Operator,
        result: crate::MotionResult,
        register: Option<crate::RegisterName>,
        numbered: bool,
    },
    OperateLines {
        op: crate::Operator,
        first: usize,
        end: usize,
        register: Option<crate::RegisterName>,
        undo_start: rv_core::Pos,
    },
    ExDelete {
        first: usize,
        end: usize,
        register: Option<crate::RegisterName>,
        undo_start: rv_core::Pos,
    },
    Transfer {
        operation: crate::LineTransfer,
        source: Range<usize>,
        destination: usize,
        print: Option<(bool, bool)>,
    },
    ReadFile {
        path: Option<std::path::PathBuf>,
        after: usize,
        options: crate::FileIoOptions,
    },
    ShellFilter(Box<Effect>),
    Put {
        before: bool,
        count: u32,
        register: Option<crate::RegisterName>,
        advance: bool,
    },
    ExPut {
        before: bool,
        register: Option<crate::RegisterName>,
        adjust_indent: bool,
    },
    Join {
        lines: Range<usize>,
        flags: String,
    },
    Confirmation(Box<crate::substitute::confirm::PendingSubstitute>),
    StartupSubstitute,
}

impl Editor {
    pub(crate) fn cooked_startup_confirmation(&self) -> bool {
        self.startup_source.is_some() && self.startup_prints.is_some()
    }

    pub(super) fn unreported_move_background(&self) -> Option<&ReadonlyPreview> {
        let view = self.unreported_move.as_ref()?;
        (view.owner == self.windows[self.active_window].buffer
            && view.version == self.buffer().version()
            && view.background.viewport == self.presentation_viewport())
        .then_some(&view.background)
    }
    pub fn unreported_move_is_visible(&self) -> bool {
        self.unreported_move_background().is_some()
    }

    pub(crate) fn readonly_confirmation(
        &self,
    ) -> Option<&crate::substitute::confirm::PendingSubstitute> {
        match &self.pending_readonly.as_ref()?.intent {
            ReadonlyIntent::Confirmation(task) => Some(task),
            _ => None,
        }
    }

    pub fn readonly_warning_command(&self) -> Option<&str> {
        self.readonly_message_preview
            .as_ref()
            .and_then(|preview| preview.command.as_deref())
            .or_else(|| {
                self.global
                    .as_ref()
                    .and_then(|frame| frame.warning_command.as_deref())
            })
    }

    pub(super) fn show_readonly_substitute_report(
        &mut self,
        background: ReadonlyPreview,
        changes: usize,
        lines: usize,
        confirm: bool,
    ) {
        let typed = self
            .current_input
            .is_some_and(|input| input.source == crate::KeySource::Typed);
        let report = self.substitute_report_message(changes, lines, typed, false);
        if confirm || report.is_some() {
            self.readonly_message_preview = Some(background);
            self.message = Some(report.unwrap_or_default());
            self.message_acknowledgement = Some(crate::MessageAcknowledgement::ReadonlySubstitute);
        } else {
            self.message = Some(READONLY_WARNING.into());
        }
    }

    pub(super) fn substitute_report_message(
        &self,
        changes: usize,
        lines: usize,
        typed: bool,
        interrupted: bool,
    ) -> Option<String> {
        let threshold = self.report_threshold();
        (changes > threshold && (typed || lines > 1 || threshold == 0)).then(|| {
            format!(
                "{}{changes} {} on {lines} {}",
                if interrupted { "(Interrupted) " } else { "" },
                if changes == 1 {
                    "substitution"
                } else {
                    "substitutions"
                },
                if lines == 1 { "line" } else { "lines" }
            )
        })
    }

    pub(super) fn clear_readonly_after_line_change(&mut self, before: usize) {
        if before != self.buffer().line_count() && self.message.as_deref() == Some(READONLY_WARNING)
        {
            self.message = self
                .buffer()
                .is_empty_buffer()
                .then(|| "--No lines in buffer--".into());
            self.command_line_echo = None;
        }
    }
    pub fn readonly_insert_warning_visible(&self) -> bool {
        self.readonly_insert_warning && self.message.as_deref() == Some(READONLY_WARNING)
    }
    pub fn filter_message_is_ephemeral(&self) -> bool {
        self.message_acknowledgement.is_none()
            && self.command_line().is_none()
            && self
                .filter_text_cursor_message
                .as_ref()
                .is_some_and(|message| self.message.as_ref() == Some(message))
    }
    pub fn filter_message_clears_on_line_change(&self) -> bool {
        self.filter_message_is_ephemeral() && self.filter_has_following_lines
    }
    pub fn message_keeps_text_cursor(&self) -> bool {
        self.pending_readonly.is_none()
            && (self
                .filter_text_cursor_message
                .as_ref()
                .is_some_and(|message| self.message.as_ref() == Some(message))
                || self.text_cursor_message_visible()
                    && self
                        .text_cursor_message
                        .as_ref()
                        .is_some_and(|message| message.keep_cursor)
                || self.history_message_keeps_text_cursor()
                || self.normal_interrupt_hint_visible()
                || self.message.as_deref() == Some(READONLY_WARNING)
                || self.message.as_deref() == Some("--No lines in buffer--"))
    }

    pub(super) fn defer_normal_readonly(&mut self, command: Command) -> Option<Vec<Effect>> {
        if let Command::EarlierChange { count } | Command::LaterChange { count } = command {
            if !self.readonly_warning_expected() {
                return None;
            }
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].close_undo_group();
            let later = matches!(command, Command::LaterChange { .. });
            let target =
                self.buffers[id].undo_sequence_destination(later, count.unwrap_or(1) as usize)?;
            let request = self.readonly_warning_request()?;
            self.suspend_readonly(
                request,
                ReadonlyIntent::History {
                    target,
                    normal: true,
                    absolute: false,
                },
                true,
            );
            return Some(vec![Effect::WarnReadonly { request }]);
        }
        let saves_undo = matches!(
            command,
            Command::EnterInsert { .. } | Command::Undo { .. } | Command::Redo { .. }
        );
        if !saves_undo {
            return None;
        }
        let request = self.readonly_warning_request()?;
        self.readonly_insert_warning = matches!(
            command,
            Command::EnterInsert {
                entry: crate::InsertEntry::Insert
                    | crate::InsertEntry::Append
                    | crate::InsertEntry::FirstNonBlank
                    | crate::InsertEntry::End,
                ..
            }
        ) && self.global.is_none()
            && self.normal_frames.is_empty()
            && (self
                .current_input
                .is_none_or(|input| input.source == crate::KeySource::Typed)
                || self.input.iter().next().is_none());
        self.suspend_readonly(request, ReadonlyIntent::Normal(command), true);
        Some(vec![Effect::WarnReadonly { request }])
    }

    pub(super) fn readonly_warning_expected(&self) -> bool {
        self.readonly()
            && !self.is_modified()
            && !self
                .readonly_warned
                .contains(&self.windows[self.active_window].buffer)
    }

    pub(super) fn readonly_warning_request(&mut self) -> Option<RequestId> {
        self.readonly_warning_with_silence(crate::ExSilence::Inherit)
    }

    pub(super) fn readonly_warning_with_silence(
        &mut self,
        silence: crate::ExSilence,
    ) -> Option<RequestId> {
        let buffer = self.windows[self.active_window].buffer;
        if !self.readonly() || self.is_modified() || !self.readonly_warned.insert(buffer) {
            return None;
        }
        self.readonly_insert_warning = false;
        if silence.with_parent(self.ex_silence()) != crate::ExSilence::Inherit {
            return None;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        self.message = Some(READONLY_WARNING.into());
        Some(RequestId(self.next_request))
    }

    pub(super) fn suspend_readonly(
        &mut self,
        request: RequestId,
        intent: ReadonlyIntent,
        announced: bool,
    ) {
        self.pending_readonly = Some(PendingReadonly {
            request,
            buffer: self.windows[self.active_window].buffer,
            intent,
            after: "".into(),
            line_messages: Vec::new(),
            file_diagnostic: None,
            previous_command: self.last_command.clone(),
            announced,
            input: self.current_input,
            silent: self.input_silent,
            read_current_file: false,
        });
    }

    /// 同期編集APIが保留した警告を取り出し、未実行のEx末尾を結び付ける。
    pub fn take_readonly_warning_effect(&mut self, after: &str) -> Option<Effect> {
        self.take_readonly_warning_effect_text(&after.into())
    }
    pub fn take_readonly_warning_effect_text(
        &mut self,
        after: &rv_core::ByteText,
    ) -> Option<Effect> {
        let task = self.pending_readonly.as_mut()?;
        if task.announced {
            return None;
        }
        task.announced = true;
        task.after = after.to_owned();
        Some(Effect::WarnReadonly {
            request: task.request,
        })
    }

    pub fn defer_readonly_line_print(&mut self, numbered: bool, list: bool) -> bool {
        if let Some(PendingReadonly {
            intent: ReadonlyIntent::Transfer { print, .. },
            ..
        }) = self.pending_readonly.as_mut()
        {
            *print = Some((numbered, list));
            true
        } else {
            false
        }
    }

    pub fn take_readonly_line_warning_effect(
        &mut self,
        after: &rv_core::ByteText,
        messages: &[crate::MessageLine],
    ) -> Option<Effect> {
        let effect = self.take_readonly_warning_effect_text(after)?;
        self.pending_readonly
            .as_mut()
            .expect("announced line warning")
            .line_messages = messages.to_vec();
        Some(effect)
    }

    pub fn readonly_line_messages(&self) -> &[crate::MessageLine] {
        self.pending_readonly
            .as_ref()
            .map_or(&[], |task| task.line_messages.as_slice())
    }

    pub fn defer_ex_after_readonly(
        &mut self,
        request: RequestId,
        after: rv_core::ByteText,
        diagnostic: Option<crate::FilenameDiagnostic>,
    ) -> Result<(), String> {
        let task = self
            .pending_readonly
            .as_mut()
            .filter(|task| task.request == request)
            .ok_or("警告の継続要求が一致しません")?;
        task.after = after;
        task.file_diagnostic = diagnostic.clone();
        if let Some(diagnostic) = diagnostic {
            self.readonly_message_preview = Some(self.capture_readonly_background());
            self.readonly_read_report = Some(ReadonlyReadReport {
                diagnostic: diagnostic.display.unwrap_or(diagnostic.message),
                complete: false,
            });
        }
        Ok(())
    }
    pub fn readonly_read_diagnostic(&self) -> Option<&str> {
        self.readonly_read_report
            .as_ref()
            .map(|report| report.diagnostic.as_str())
    }
    pub(super) fn readonly_file_read_pending(&self) -> bool {
        self.pending_readonly
            .as_ref()
            .is_some_and(|task| matches!(task.intent, ReadonlyIntent::ReadFile { .. }))
    }
    pub(super) fn mark_current_file_read_after_warning(&mut self, request: RequestId) {
        if let Some(task) = self.pending_readonly.as_mut().filter(|task| {
            task.request == request && matches!(task.intent, ReadonlyIntent::ReadFile { .. })
        }) {
            task.read_current_file = true;
        }
    }
    pub fn readonly_read_report_complete(&self) -> bool {
        self.readonly_read_report
            .as_ref()
            .is_some_and(|report| report.complete)
    }
    pub fn readonly_read_report_delay(&self, request: RequestId) -> bool {
        self.pending_readonly.as_ref().is_some_and(|task| {
            task.request == request
                && task.file_diagnostic.is_some()
                && matches!(task.intent, ReadonlyIntent::ReadFile { .. })
        })
    }
    pub(super) fn configure_readonly_io(&mut self, options: crate::FileIoOptions) {
        if let Some(task) = self.pending_readonly.as_mut() {
            match &mut task.intent {
                ReadonlyIntent::ReadFile { options: saved, .. } => *saved = options,
                ReadonlyIntent::ShellFilter(effect) => {
                    if let Effect::RunFilter { shell_io, .. } = effect.as_mut() {
                        shell_io.file_options = options;
                    }
                }
                _ => {}
            }
        }
    }
    pub(super) fn defer_readonly_ex_undo(&mut self) -> bool {
        let Some(request) = self.readonly_warning_request() else {
            return false;
        };
        self.suspend_readonly(request, ReadonlyIntent::ExUndo, false);
        true
    }

    pub(super) fn defer_readonly_history(&mut self, target: rv_core::HistoryTarget) -> bool {
        self.defer_readonly_history_kind(target, false)
    }
    pub(super) fn defer_readonly_absolute_history(
        &mut self,
        target: rv_core::HistoryTarget,
    ) -> bool {
        self.defer_readonly_history_kind(target, true)
    }
    fn defer_readonly_history_kind(
        &mut self,
        target: rv_core::HistoryTarget,
        absolute: bool,
    ) -> bool {
        let Some(request) = self.readonly_warning_request() else {
            return false;
        };
        self.suspend_readonly(
            request,
            ReadonlyIntent::History {
                target,
                normal: false,
                absolute,
            },
            false,
        );
        true
    }

    pub(super) fn defer_readonly_join(
        &mut self,
        lines: Range<usize>,
        flags: &str,
        silence: crate::ExSilence,
    ) -> bool {
        let Some(request) = self.readonly_warning_with_silence(silence) else {
            return false;
        };
        self.suspend_readonly(
            request,
            ReadonlyIntent::Join {
                lines,
                flags: flags.to_owned(),
            },
            false,
        );
        true
    }

    pub(super) fn finish_readonly_warning(
        &mut self,
        request: RequestId,
        interrupted: bool,
    ) -> Vec<Effect> {
        if !self
            .pending_readonly
            .as_ref()
            .is_some_and(|task| task.request == request)
        {
            return Vec::new();
        }
        let task = self
            .pending_readonly
            .take()
            .expect("matching readonly warning");
        if self.windows[self.active_window].buffer != task.buffer {
            if matches!(&task.intent, ReadonlyIntent::ShellFilter(_)) {
                self.pending_shell = None;
            }
            self.readonly_read_report = None;
            self.readonly_message_preview = None;
            return self.interrupt_input();
        }
        if let ReadonlyIntent::StartupSubstitute = task.intent {
            return self.finish_ex_io(request, !interrupted, Vec::new());
        }
        if self.cooked_startup_confirmation()
            && let ReadonlyIntent::Confirmation(confirmation) = task.intent
        {
            if interrupted {
                self.interrupt_readonly_substitute_confirmation(*confirmation);
                return Vec::new();
            }
            return self.resume_readonly_substitute_confirmation(*confirmation, true);
        }
        if let ReadonlyIntent::ShellFilter(effect) = task.intent {
            let Effect::RunFilter { request, .. } = effect.as_ref() else {
                unreachable!("prepared readonly filter")
            };
            if !self.filter_request_is_pending(*request) {
                self.pending_shell = None;
                return self.interrupt_input();
            }
            self.current_input = task.input;
            self.input_silent = task.silent;
            let mut effects = if interrupted {
                let shell = self.pending_shell.take();
                let effects = self.interrupt_input();
                self.pending_shell = shell;
                self.message = Some(READONLY_WARNING.into());
                effects
            } else {
                Vec::new()
            };
            self.reserve_readonly_filter_undo();
            effects.push(*effect);
            return effects;
        }
        let file_read = matches!(task.intent, ReadonlyIntent::ReadFile { .. });
        let report_command = matches!(
            task.intent,
            ReadonlyIntent::ExUndo
                | ReadonlyIntent::History { .. }
                | ReadonlyIntent::Normal(Command::Undo { .. } | Command::Redo { .. })
        );
        let ex_command = !matches!(
            task.intent,
            ReadonlyIntent::Normal(_)
                | ReadonlyIntent::Delete { .. }
                | ReadonlyIntent::CaseRange { .. }
                | ReadonlyIntent::OperateRange { .. }
                | ReadonlyIntent::OperateLines { .. }
                | ReadonlyIntent::Put { .. }
                | ReadonlyIntent::ExPut { .. }
                | ReadonlyIntent::ExDelete { .. }
                | ReadonlyIntent::Transfer { .. }
                | ReadonlyIntent::History { normal: true, .. }
        );
        let printed_transfer =
            matches!(task.intent, ReadonlyIntent::Transfer { print: Some(_), .. });
        let print_background = printed_transfer.then(|| self.capture_readonly_background());
        let in_global = self.global.is_some();
        let put_background = (matches!(task.intent, ReadonlyIntent::ExPut { .. })
            && !in_global
            && !task.silent
            && !self.script_ex_active
            && (interrupted || task.after.is_empty()))
        .then(|| self.capture_readonly_background());
        let mut read_background = (file_read && (in_global || self.readonly_read_report.is_some()))
            .then(|| self.capture_readonly_background());
        let mut report_background =
            (report_command && ex_command).then(|| self.capture_readonly_background());
        if interrupted {
            let history = matches!(
                task.intent,
                ReadonlyIntent::ExUndo | ReadonlyIntent::History { normal: false, .. }
            );
            let needs_ack = (file_read && (in_global || self.readonly_read_report.is_some()))
                || (!file_read
                    && !matches!(
                        task.intent,
                        ReadonlyIntent::Normal(_)
                            | ReadonlyIntent::Delete { .. }
                            | ReadonlyIntent::CaseRange { .. }
                            | ReadonlyIntent::OperateRange { .. }
                            | ReadonlyIntent::OperateLines { .. }
                            | ReadonlyIntent::Put { .. }
                            | ReadonlyIntent::ExPut { .. }
                            | ReadonlyIntent::ExDelete { .. }
                            | ReadonlyIntent::Transfer { .. }
                            | ReadonlyIntent::History { normal: true, .. }
                    ));
            let interrupted_print = match task.intent {
                ReadonlyIntent::Transfer {
                    operation: crate::LineTransfer::Copy,
                    print: Some((numbered, _)),
                    ..
                } => Some(numbered),
                _ => None,
            };
            let mut preview = report_background.take().or_else(|| read_background.take());
            let insert_entry = matches!(
                task.intent,
                ReadonlyIntent::Normal(Command::EnterInsert { .. })
            );
            let put = matches!(
                task.intent,
                ReadonlyIntent::Put { .. } | ReadonlyIntent::ExPut { .. }
            );
            let old_line_count = self.buffer().line_count();
            let line_command = matches!(
                task.intent,
                ReadonlyIntent::ExDelete { .. }
                    | ReadonlyIntent::Transfer { .. }
                    | ReadonlyIntent::ExPut { .. }
            );
            let keep_redo = matches!(
                task.intent,
                ReadonlyIntent::Normal(Command::Join { .. } | Command::SwapCase { .. })
                    | ReadonlyIntent::Delete { .. }
                    | ReadonlyIntent::Put { .. }
                    | ReadonlyIntent::CaseRange { .. }
                    | ReadonlyIntent::OperateRange { .. }
                    | ReadonlyIntent::OperateLines { .. }
            );
            let mut action_effects = Vec::new();
            let mut interrupted_substitute_report = None;
            let mut interrupted_put_report = None;
            match task.intent {
                ReadonlyIntent::Normal(command) => {
                    if matches!(
                        command,
                        Command::EnterInsert { .. } | Command::Undo { .. } | Command::Redo { .. }
                    ) {
                        action_effects.extend(self.execute_normal_command(command));
                    } else if matches!(
                        command,
                        Command::Replace { .. } | Command::Join { .. } | Command::SwapCase { .. }
                    ) {
                        let cursor = self.windows[self.active_window].cursor;
                        self.with_context_marks(|buffer| buffer.save_undo_header(cursor));
                    }
                }
                ReadonlyIntent::Put {
                    before,
                    count,
                    register,
                    advance,
                } => {
                    self.interrupt_readonly_put(before, count, register, advance);
                    self.check_pcmark();
                    self.finish_change();
                }
                ReadonlyIntent::ExPut {
                    before,
                    register,
                    adjust_indent,
                } => {
                    if self
                        .put_ex_register(before, register, crate::ExSilence::Inherit, adjust_indent)
                        .is_ok()
                    {
                        let inserted = self.buffer().line_count().saturating_sub(old_line_count);
                        interrupted_put_report =
                            self.ex_put_report(inserted, crate::ExSilence::Inherit);
                    }
                }
                ReadonlyIntent::CaseRange { .. } => {
                    let cursor = self.windows[self.active_window].cursor;
                    self.with_context_marks(|buffer| buffer.save_undo_header(cursor));
                }
                ReadonlyIntent::OperateRange { .. } => {
                    let cursor = self.windows[self.active_window].cursor;
                    self.with_context_marks(|buffer| buffer.save_undo_header(cursor));
                }
                ReadonlyIntent::OperateLines {
                    op,
                    first,
                    undo_start,
                    ..
                } => {
                    self.with_context_marks(|buffer| buffer.save_undo_header(undo_start));
                    if op == crate::Operator::Delete {
                        let id = self.windows[self.active_window].buffer;
                        let start = rv_core::Pos {
                            line: first,
                            byte: undo_start.byte,
                        };
                        self.buffers[id].set_operation_marks(start, start);
                    }
                }
                ReadonlyIntent::ExDelete {
                    first, undo_start, ..
                } => {
                    self.with_context_marks(|buffer| buffer.save_undo_header(undo_start));
                    let id = self.windows[self.active_window].buffer;
                    let start = rv_core::Pos {
                        line: first,
                        byte: 0,
                    };
                    self.buffers[id].set_operation_marks(start, start);
                    self.check_pcmark();
                }
                ReadonlyIntent::Transfer {
                    operation,
                    source,
                    destination,
                    ..
                } => {
                    self.interrupt_readonly_transfer(operation, source, destination);
                }
                ReadonlyIntent::ReadFile { path, after, .. } => {
                    let cursor = self.windows[self.active_window].cursor;
                    self.with_context_marks(|buffer| buffer.save_undo_lines(after, 0, cursor));
                    if self.cpoptions_contains(b'a')
                        && let Some(id) = path
                            .as_deref()
                            .and_then(|path| self.find_named_buffer(path))
                    {
                        self.windows[self.active_window].alternate = Some(id);
                    }
                }
                ReadonlyIntent::ShellFilter(_) | ReadonlyIntent::StartupSubstitute => {
                    unreachable!("handled before dispatch")
                }
                ReadonlyIntent::ExUndo => self.undo_changes(false, 1, true),
                ReadonlyIntent::History {
                    target,
                    normal,
                    absolute,
                } => {
                    self.interrupt_history_target(target, !normal, absolute);
                    if normal {
                        self.finish_change();
                    }
                }
                ReadonlyIntent::Delete { .. } | ReadonlyIntent::Join { .. } => {
                    let cursor = self.windows[self.active_window].cursor;
                    self.with_context_marks(|buffer| buffer.save_undo_header(cursor));
                }
                ReadonlyIntent::Confirmation(task) => {
                    let (background, message) =
                        self.interrupt_readonly_substitute_confirmation(*task);
                    preview = Some(background);
                    interrupted_substitute_report = message;
                }
            }
            if keep_redo {
                self.finish_change();
            }
            let line_message = if insert_entry {
                Some(None)
            } else {
                (put && old_line_count != self.buffer().line_count()).then(|| self.message.clone())
            };
            let report = if report_command {
                self.history_report.take()
            } else {
                None
            };
            let global_messages = if report_command {
                self.take_global_history_messages()
            } else {
                Vec::new()
            };
            let mut effects = action_effects;
            effects.extend(self.interrupt_input());
            self.history_report = report;
            if (history || line_command || file_read) && !task.after.is_empty() {
                self.last_command = task.previous_command;
            }
            self.buffers[task.buffer].close_undo_group();
            if needs_ack && report_command && self.history_report.is_some() && !in_global {
                self.attach_readonly_history_report(preview.expect("history background"), true);
                self.message = Some(READONLY_WARNING.into());
                self.restore_history_report_message();
                self.activate_history_report();
            } else if needs_ack {
                self.readonly_message_preview = preview;
                self.message = interrupted_substitute_report.or_else(|| Some("Interrupted".into()));
                if file_read && self.readonly_read_report.is_some() {
                    self.readonly_history_lines = Some(
                        (if in_global {
                            vec!["Interrupted".to_owned().into()]
                        } else {
                            Vec::new()
                        })
                        .into(),
                    );
                }
                if !global_messages.is_empty() {
                    let mut messages = global_messages;
                    messages.push("Interrupted".to_owned().into());
                    self.readonly_history_lines = Some(messages.into());
                }
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlyInterrupt);
            } else {
                self.message = line_message.unwrap_or_else(|| Some(READONLY_WARNING.into()));
                if report_command {
                    self.restore_history_report_message();
                }
            }
            if let Some(numbered) = interrupted_print {
                let text = if numbered {
                    format!("{:>3}", self.cursor().0 + 1)
                } else {
                    String::new()
                };
                self.show_readonly_history_messages(
                    print_background.expect("printed copy background"),
                    vec![text],
                );
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlyInterrupt);
            }
            if let (Some(background), Some(report)) = (put_background, interrupted_put_report) {
                let mut messages = task.line_messages;
                messages.push(format!("{} (Interrupted)", report.text()).into());
                self.show_readonly_history_message_lines(background, messages);
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlyInterrupt);
            }
            if let Some(effect) = self.take_history_report_effect("") {
                effects.push(effect);
            }
            return effects;
        }
        self.current_input = task.input;
        self.input_silent = task.silent;
        let line_after = !task.after.is_empty()
            && !task.silent
            && matches!(
                task.intent,
                ReadonlyIntent::ExDelete { .. }
                    | ReadonlyIntent::Transfer { .. }
                    | ReadonlyIntent::ExPut { .. }
            );
        let line_background = if line_after {
            self.capture_ex_line_edit_background()
        } else {
            None
        };
        let keeps_warning = matches!(
            task.intent,
            ReadonlyIntent::Transfer {
                operation: crate::LineTransfer::Move,
                ..
            }
        );
        let mut line_messages = task.line_messages;
        if line_background.is_some() {
            line_messages.push(READONLY_WARNING.to_owned().into());
        }
        let warning_end = line_messages.len();
        if let Some(background) = read_background {
            self.record_global_read_background(background);
        }
        let result = match task.intent {
            ReadonlyIntent::Normal(command) => Ok(self.execute_normal_command(command)),
            ReadonlyIntent::ExUndo => {
                self.undo_changes(false, 1, true);
                Ok(Vec::new())
            }
            ReadonlyIntent::History {
                target,
                normal,
                absolute,
            } => {
                if absolute {
                    self.apply_absolute_history_target(target);
                } else {
                    self.apply_history_target(target, !normal);
                }
                if normal {
                    self.check_pcmark();
                    self.finish_change();
                }
                Ok(Vec::new())
            }
            ReadonlyIntent::Delete { count, register } => {
                self.resume_delete_char(count, register);
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::CaseRange { op, result } => {
                self.case_range(op, result);
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::OperateRange {
                op,
                result,
                register,
                numbered,
            } => {
                self.operate_range_record(
                    op,
                    result,
                    register,
                    numbered,
                    crate::operator::OperatorContext::Resume,
                );
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::OperateLines {
                op,
                first,
                end,
                register,
                undo_start,
            } => {
                self.operate_line_range_record(
                    op,
                    first,
                    end,
                    register,
                    undo_start,
                    crate::operator::OperatorContext::Resume,
                );
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::Put {
                before,
                count,
                register,
                advance,
            } => {
                self.put(before, count, register, advance);
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::ExPut {
                before,
                register,
                adjust_indent,
            } => {
                let old_count = self.buffer().line_count();
                self.put_ex_register(before, register, crate::ExSilence::Inherit, adjust_indent)
                    .map(|()| {
                        let inserted = self.buffer().line_count().saturating_sub(old_count);
                        if let Some(report) = self.ex_put_report(inserted, self.ex_silence()) {
                            if line_background.is_some() {
                                line_messages.push(report);
                            } else if let Some(background) = put_background {
                                line_messages.push(report);
                                self.show_readonly_history_message_lines(
                                    background,
                                    line_messages.clone(),
                                );
                            } else {
                                self.report_text_cursor_message_lines(vec![report]);
                            }
                        }
                        Vec::new()
                    })
            }
            ReadonlyIntent::ExDelete {
                first,
                end,
                register,
                undo_start,
            } => {
                let old_count = self.buffer().line_count();
                self.resume_ex_delete(first, end, register, undo_start);
                if line_background.is_some()
                    && let Some(report) = self.ex_delete_line_report(
                        old_count.saturating_sub(self.buffer().line_count()),
                        self.ex_silence(),
                    )
                {
                    line_messages.push(report);
                }
                Ok(Vec::new())
            }
            ReadonlyIntent::Transfer {
                operation,
                source,
                destination,
                print,
            } => {
                let count = source.len();
                self.transfer_lines(operation, source, destination)
                    .map(|()| {
                        if line_background.is_some() {
                            if let Some(report) =
                                self.ex_transfer_line_report(operation, count, self.ex_silence())
                            {
                                line_messages.push(report);
                            }
                            if let Some((numbered, list)) = print {
                                line_messages.push(self.formatted_report_line(
                                    self.cursor().0,
                                    numbered,
                                    list,
                                ));
                            }
                        } else if let Some((numbered, list)) = print {
                            self.report_current_line(numbered, list);
                        }
                        Vec::new()
                    })
            }
            ReadonlyIntent::ReadFile {
                path,
                after,
                options,
            } => self
                .execute_file_command_configured(crate::FileCommand::Read { path, after }, options),
            ReadonlyIntent::ShellFilter(_) | ReadonlyIntent::StartupSubstitute => {
                unreachable!("handled before dispatch")
            }
            ReadonlyIntent::Join { lines, flags } => self
                .run_prepared_substitute_join(lines, &flags, crate::ExSilence::Inherit)
                .map(|()| Vec::new()),
            ReadonlyIntent::Confirmation(task) => {
                Ok(self.resume_readonly_substitute_confirmation(*task, false))
            }
        };
        let mut effects = match result {
            Ok(effects) => effects,
            Err(error) => {
                self.fail_global();
                self.flush_generated_input();
                if file_read
                    && error == crate::loading::READ_WITHOUT_FILENAME
                    && !task.silent
                    && !self.script_ex_active
                {
                    self.show_message_output(vec![READONLY_WARNING.into(), error.clone()]);
                }
                self.message = Some(error);
                return self.drain_input();
            }
        };
        if file_read
            && let Some(request) = effects.iter().find_map(|effect| match effect {
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    Some(*request)
                }
                _ => None,
            })
        {
            if task.read_current_file {
                self.mark_current_file_read(request);
            }
            self.mark_read_warning(request);
            self.defer_ex_after_load(request, task.after.clone())
                .expect("prepared readonly read");
            self.pending_ex
                .as_mut()
                .expect("readonly read continuation")
                .previous_command = task.previous_command;
            if let Some(message) = task.file_diagnostic {
                self.report_ex_diagnostic(message.message, crate::ExWarningPolicy::Stop);
            }
        }
        if line_background.is_none()
            && let Some(background) = print_background
        {
            let text = self.message.clone().unwrap_or_default();
            self.show_readonly_history_messages(background, vec![text]);
        }
        if let Some(background) = report_background {
            if in_global {
                self.record_global_history_warning(background);
            } else {
                self.attach_readonly_history_report(background, false);
            }
        }
        if let Some(effect) = self.take_readonly_warning_effect_text(&task.after) {
            effects.push(effect);
        } else if let Some(effect) = self.take_history_report_effect_text(&task.after) {
            effects.push(effect);
        } else if !file_read && self.pending_readonly.is_none() && !task.after.is_empty() {
            if let Some(background) = line_background {
                if line_messages.len() > warning_end {
                    self.report_text_cursor_message_lines(line_messages.clone());
                } else if !keeps_warning {
                    self.clear_message();
                }
                effects.extend(self.execute_ex_text_retaining_messages(&task.after, line_messages));
                self.use_ex_line_edit_background(background);
            } else {
                effects.extend(self.execute_ex_text(&task.after));
            }
        }
        effects.extend(self.drain_input());
        effects
    }
}
