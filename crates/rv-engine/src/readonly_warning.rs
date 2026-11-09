use crate::{BufferId, Command, Editor, Effect, QueuedKey, RequestId};
use std::ops::Range;

pub const READONLY_WARNING: &str = "W10: Warning: Changing a readonly file";

pub(super) struct ReadonlyPreview {
    pub(super) buffer: rv_core::Buffer,
    pub(super) cursor: (usize, usize),
    pub(super) viewport: (usize, usize),
    pub(super) highlight: Option<crate::SearchPreviewMatch>,
    pub(super) command: Option<String>,
}

pub(super) struct PendingReadonly {
    pub(super) request: RequestId,
    buffer: BufferId,
    intent: ReadonlyIntent,
    after: String,
    previous_command: Option<String>,
    announced: bool,
    input: Option<QueuedKey>,
    silent: bool,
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
    Put {
        before: bool,
        count: u32,
        register: Option<crate::RegisterName>,
    },
    Join {
        lines: Range<usize>,
        flags: String,
    },
    Confirmation(Box<crate::substitute::confirm::PendingSubstitute>),
}

impl Editor {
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
        if confirm || changes > 2 {
            self.readonly_message_preview = Some(background);
            self.message = Some(if changes > 2 {
                format!(
                    "{changes} substitutions on {lines} {}",
                    if lines == 1 { "line" } else { "lines" }
                )
            } else {
                String::new()
            });
            self.message_acknowledgement = Some(crate::MessageAcknowledgement::ReadonlySubstitute);
        } else {
            self.message = Some(READONLY_WARNING.into());
        }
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
    pub fn message_keeps_text_cursor(&self) -> bool {
        self.pending_readonly.is_none()
            && (self.history_message_keeps_text_cursor()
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
        let buffer = self.windows[self.active_window].buffer;
        if !self.readonly() || self.is_modified() || !self.readonly_warned.insert(buffer) {
            return None;
        }
        if self.input_silent {
            return None;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        self.readonly_insert_warning = false;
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
            after: String::new(),
            previous_command: self.last_command.clone(),
            announced,
            input: self.current_input,
            silent: self.input_silent,
        });
    }

    /// 同期編集APIが保留した警告を取り出し、未実行のEx末尾を結び付ける。
    pub fn take_readonly_warning_effect(&mut self, after: &str) -> Option<Effect> {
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

    pub(super) fn defer_readonly_join(&mut self, lines: Range<usize>, flags: &str) -> bool {
        let Some(request) = self.readonly_warning_request() else {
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
            return self.interrupt_input();
        }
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
                | ReadonlyIntent::History { normal: true, .. }
        );
        let in_global = self.global.is_some();
        let mut report_background =
            (report_command && ex_command).then(|| self.capture_readonly_background());
        if interrupted {
            let history = matches!(
                task.intent,
                ReadonlyIntent::ExUndo | ReadonlyIntent::History { normal: false, .. }
            );
            let ex = !matches!(
                task.intent,
                ReadonlyIntent::Normal(_)
                    | ReadonlyIntent::Delete { .. }
                    | ReadonlyIntent::CaseRange { .. }
                    | ReadonlyIntent::OperateRange { .. }
                    | ReadonlyIntent::OperateLines { .. }
                    | ReadonlyIntent::Put { .. }
                    | ReadonlyIntent::History { normal: true, .. }
            );
            let mut preview = report_background.take();
            let insert_entry = matches!(
                task.intent,
                ReadonlyIntent::Normal(Command::EnterInsert { .. })
            );
            let put = matches!(task.intent, ReadonlyIntent::Put { .. });
            let old_line_count = self.buffer().line_count();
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
                } => {
                    self.interrupt_readonly_put(before, count, register);
                    self.check_pcmark();
                    self.finish_change();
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
                    preview = Some(self.interrupt_readonly_substitute_confirmation(*task));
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
            if history && !task.after.is_empty() {
                self.last_command = task.previous_command;
            }
            self.buffers[task.buffer].close_undo_group();
            if ex && report_command && self.history_report.is_some() && !in_global {
                self.attach_readonly_history_report(preview.expect("history background"), true);
                self.message = Some(READONLY_WARNING.into());
                self.restore_history_report_message();
                self.activate_history_report();
            } else if ex {
                self.readonly_message_preview = preview;
                self.message = Some("Interrupted".into());
                if !global_messages.is_empty() {
                    let mut messages = global_messages;
                    messages.push("Interrupted".into());
                    self.readonly_history_lines = Some(messages);
                }
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlyInterrupt);
            } else {
                self.message = line_message.unwrap_or_else(|| Some(READONLY_WARNING.into()));
                if report_command {
                    self.restore_history_report_message();
                }
            }
            if let Some(effect) = self.take_history_report_effect("") {
                effects.push(effect);
            }
            return effects;
        }
        self.current_input = task.input;
        self.input_silent = task.silent;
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
            } => {
                self.put(before, count, register);
                self.check_pcmark();
                self.finish_change();
                Ok(Vec::new())
            }
            ReadonlyIntent::Join { lines, flags } => self
                .run_prepared_substitute_join(lines, &flags)
                .map(|()| Vec::new()),
            ReadonlyIntent::Confirmation(task) => {
                Ok(self.resume_readonly_substitute_confirmation(*task))
            }
        };
        let mut effects = match result {
            Ok(effects) => effects,
            Err(error) => {
                self.fail_global();
                self.flush_generated_input();
                self.message = Some(error);
                return self.drain_input();
            }
        };
        if let Some(background) = report_background {
            if in_global {
                self.record_global_history_warning(background);
            } else {
                self.attach_readonly_history_report(background, false);
            }
        }
        if let Some(effect) = self.take_readonly_warning_effect(&task.after) {
            effects.push(effect);
        } else if let Some(effect) = self.take_history_report_effect(&task.after) {
            effects.push(effect);
        } else if self.pending_readonly.is_none() && !task.after.is_empty() {
            effects.extend(self.execute_ex(&task.after));
        }
        effects.extend(self.drain_input());
        effects
    }
}
