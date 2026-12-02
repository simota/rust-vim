use crate::{Editor, Effect, Register, RegisterName, RequestId};
use rv_core::IoError;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Clipboard {
    Clipboard,
    Primary,
}
impl Clipboard {
    pub(super) fn from_register(name: RegisterName) -> Option<Self> {
        match name.as_char() {
            '+' => Some(Self::Clipboard),
            '*' => Some(Self::Primary),
            _ => None,
        }
    }
    pub fn register(self) -> RegisterName {
        RegisterName::new(match self {
            Self::Clipboard => '+',
            Self::Primary => '*',
        })
        .unwrap()
    }
}
pub(super) struct PendingClipboard {
    request: RequestId,
    clipboard: Clipboard,
    action: ClipboardAction,
}
pub(super) enum ClipboardAction {
    Put {
        before: bool,
        count: u32,
        advance: bool,
    },
    Execute {
        count: u32,
    },
}
impl Editor {
    fn clipboard_request_id(&mut self) -> RequestId {
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        RequestId(self.next_request)
    }
    pub(super) fn read_clipboard(
        &mut self,
        clipboard: Clipboard,
        before: bool,
        count: u32,
        advance: bool,
    ) -> Vec<Effect> {
        self.request_clipboard(
            clipboard,
            ClipboardAction::Put {
                before,
                count,
                advance,
            },
        )
    }
    pub(super) fn read_macro_clipboard(&mut self, clipboard: Clipboard, count: u32) -> Vec<Effect> {
        self.request_clipboard(clipboard, ClipboardAction::Execute { count })
    }
    fn request_clipboard(&mut self, clipboard: Clipboard, action: ClipboardAction) -> Vec<Effect> {
        let request = self.clipboard_request_id();
        self.pending_clipboard = Some(PendingClipboard {
            request,
            clipboard,
            action,
        });
        vec![Effect::ReadClipboard { request, clipboard }]
    }
    pub(super) fn clipboard_write_effects(&mut self) -> Vec<Effect> {
        let writes = std::mem::take(&mut self.registers.clipboard_writes);
        writes
            .into_iter()
            .map(|(clipboard, value)| {
                let request = self.clipboard_request_id();
                self.clipboard_writes.insert(request.0);
                self.clipboard_owners.insert(clipboard, request);
                Effect::SetClipboard {
                    request,
                    clipboard,
                    value,
                }
            })
            .collect()
    }
    pub(super) fn finish_clipboard_read(
        &mut self,
        request: RequestId,
        result: Result<Register, IoError>,
    ) -> Vec<Effect> {
        if self
            .pending_clipboard
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self
            .pending_clipboard
            .take()
            .expect("matching clipboard request");
        match result {
            Ok(value) => {
                self.set_register(pending.clipboard.register(), value);
                match pending.action {
                    ClipboardAction::Put {
                        before,
                        count,
                        advance,
                    } => self.put(before, count, Some(pending.clipboard.register()), advance),
                    ClipboardAction::Execute { count } => {
                        self.queue_register_macro(pending.clipboard.register().as_char(), count)
                    }
                }
            }
            Err(error) => {
                if matches!(pending.action, ClipboardAction::Execute { .. }) {
                    self.flush_generated_input();
                }
                self.registers.lose_clipboard(pending.clipboard);
                self.clipboard_owners.remove(&pending.clipboard);
                self.message = Some(error.0);
            }
        }
        self.drain_input()
    }
    pub(super) fn lose_clipboard(
        &mut self,
        request: RequestId,
        clipboard: Clipboard,
    ) -> Vec<Effect> {
        if self.clipboard_owners.get(&clipboard) == Some(&request) {
            self.clipboard_owners.remove(&clipboard);
            self.registers.lose_clipboard(clipboard);
        }
        Vec::new()
    }
    pub(super) fn finish_clipboard_write(
        &mut self,
        request: RequestId,
        result: Result<(), IoError>,
    ) -> Vec<Effect> {
        if self.clipboard_writes.remove(&request.0)
            && let Err(error) = result
        {
            self.clipboard_owners.retain(|_, owner| *owner != request);
            self.message = Some(error.0);
        }
        Vec::new()
    }
}
