use crate::{BufferId, Command, Editor, Effect, QueuedKey, RequestId};

pub(super) const MESSAGE: &str = "W10: Warning: Changing a readonly file";

pub(super) struct PendingReadonly {
    request: RequestId,
    buffer: BufferId,
    command: Command,
    input: Option<QueuedKey>,
    silent: bool,
}

impl Editor {
    pub fn message_keeps_text_cursor(&self) -> bool {
        self.pending_readonly.is_none() && self.message.as_deref() == Some(MESSAGE)
    }

    pub(super) fn defer_normal_readonly(&mut self, command: Command) -> Option<Vec<Effect>> {
        let saves_undo = match command {
            Command::EnterInsert { .. }
            | Command::Undo { .. }
            | Command::Redo { .. }
            | Command::EarlierChange { .. } => true,
            Command::DeleteChar { register, .. } => {
                !self.buffer().is_empty_buffer()
                    && register.is_none_or(|name| !".:/%".contains(name.as_char()))
            }
            _ => false,
        };
        let buffer = self.windows[self.active_window].buffer;
        if !saves_undo
            || !self.readonly()
            || self.is_modified()
            || !self.readonly_warned.insert(buffer)
        {
            return None;
        }
        if self.input_silent {
            return None;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.message = Some(MESSAGE.into());
        self.pending_readonly = Some(PendingReadonly {
            request,
            buffer,
            command,
            input: self.current_input,
            silent: self.input_silent,
        });
        Some(vec![Effect::WarnReadonly { request }])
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
            let effects = self.interrupt_input();
            self.message = Some(MESSAGE.into());
            return effects;
        }
        self.current_input = task.input;
        self.input_silent = task.silent;
        let mut effects = self.execute_normal_command(task.command);
        effects.extend(self.drain_input());
        effects
    }
}
