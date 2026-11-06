use std::rc::Rc;

use crate::{Editor, Effect, QueuedKey, RequestId};

pub(super) struct PendingEx {
    pub request: RequestId,
    pub command: String,
    input: Option<QueuedKey>,
}

/// 実装の所有者は実行ファイル。engineからrv-exへは依存しない。
pub trait ExHandler {
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String>;
}

impl Editor {
    pub fn with_ex_handler(mut self, handler: Rc<dyn ExHandler>) -> Self {
        self.ex_handler = Some(handler);
        self
    }

    pub fn execute_ex(&mut self, command: &str) -> Vec<Effect> {
        if self.pending_ex.is_some() {
            self.message = Some("前のExコマンドのI/O完了をお待ちください".into());
            return Vec::new();
        }
        self.message = None;
        if let Some(handler) = self.ex_handler.clone() {
            // take()では、再入したExから同じハンドラーを呼べなくなる。
            match handler.execute(self, command) {
                Ok(effects) => effects,
                Err(message) => {
                    self.message = Some(message);
                    self.flush_generated_input();
                    Vec::new()
                }
            }
        } else {
            let effects = self.file_command(command);
            if effects.is_empty() && self.message.is_some() {
                self.flush_generated_input();
            }
            effects
        }
    }

    pub fn defer_ex_after_save(
        &mut self,
        request: RequestId,
        command: String,
    ) -> Result<(), String> {
        if self.pending_ex.is_some() || !self.is_pending_save(request) {
            return Err("Exの継続を保存要求へ結び付けられません".into());
        }
        self.pending_ex = Some(PendingEx {
            request,
            command,
            input: self.current_input,
        });
        Ok(())
    }

    pub fn defer_ex_after_load(
        &mut self,
        request: RequestId,
        command: String,
    ) -> Result<(), String> {
        if self.pending_ex.is_some() || !self.is_pending_load(request) {
            return Err("Exの継続を読込要求へ結び付けられません".into());
        }
        self.pending_ex = Some(PendingEx {
            request,
            command,
            input: self.current_input,
        });
        Ok(())
    }

    pub(super) fn finish_ex_io(
        &mut self,
        request: RequestId,
        succeeded: bool,
        mut effects: Vec<Effect>,
    ) -> Vec<Effect> {
        if self
            .pending_ex
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return effects;
        }
        let pending = self.pending_ex.take().expect("matching Ex I/O");
        if !succeeded {
            self.flush_generated_input();
        } else if !effects.contains(&Effect::Quit) && !pending.command.is_empty() {
            self.current_input = pending.input;
            effects.extend(self.execute_ex(&pending.command));
        }
        if effects.contains(&Effect::Quit) {
            self.input.clear();
        } else {
            effects.extend(self.drain_input());
        }
        effects
    }
}
