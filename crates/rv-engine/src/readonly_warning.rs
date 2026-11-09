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
    },
    Delete {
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

    pub fn message_keeps_text_cursor(&self) -> bool {
        self.pending_readonly.is_none() && self.message.as_deref() == Some(READONLY_WARNING)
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
        let Some(request) = self.readonly_warning_request() else {
            return false;
        };
        self.suspend_readonly(
            request,
            ReadonlyIntent::History {
                target,
                normal: false,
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
        if interrupted {
            let history = matches!(
                task.intent,
                ReadonlyIntent::ExUndo | ReadonlyIntent::History { normal: false, .. }
            );
            let ex = !matches!(
                task.intent,
                ReadonlyIntent::Normal(_)
                    | ReadonlyIntent::Delete { .. }
                    | ReadonlyIntent::History { normal: true, .. }
            );
            let mut preview = None;
            match task.intent {
                ReadonlyIntent::Normal(command) => {
                    if matches!(
                        command,
                        Command::EnterInsert { .. } | Command::Undo { .. } | Command::Redo { .. }
                    ) {
                        self.execute_normal_command(command);
                    }
                }
                ReadonlyIntent::ExUndo => self.undo_changes(false, 1),
                ReadonlyIntent::History { target, normal } => {
                    self.interrupt_history_target(target);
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
            let effects = self.interrupt_input();
            if history && !task.after.is_empty() {
                self.last_command = task.previous_command;
            }
            self.buffers[task.buffer].close_undo_group();
            if ex {
                self.readonly_message_preview = preview;
                self.message = Some("Interrupted".into());
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlyInterrupt);
            } else {
                self.message = Some(READONLY_WARNING.into());
            }
            return effects;
        }
        self.current_input = task.input;
        self.input_silent = task.silent;
        let result = match task.intent {
            ReadonlyIntent::Normal(command) => Ok(self.execute_normal_command(command)),
            ReadonlyIntent::ExUndo => {
                self.undo_changes(false, 1);
                Ok(Vec::new())
            }
            ReadonlyIntent::History { target, normal } => {
                self.apply_history_target(target);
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
        if let Some(effect) = self.take_readonly_warning_effect(&task.after) {
            effects.push(effect);
        } else if self.pending_readonly.is_none() && !task.after.is_empty() {
            effects.extend(self.execute_ex(&task.after));
        }
        effects.extend(self.drain_input());
        effects
    }
}
