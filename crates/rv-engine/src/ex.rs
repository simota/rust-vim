use std::rc::Rc;

use crate::{Editor, Effect};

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
}
