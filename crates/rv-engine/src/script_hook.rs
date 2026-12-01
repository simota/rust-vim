use crate::{Editor, Effect, Mode};
use rv_core::{Edit, MarkPolicy, Pos, Snapshot, Transaction, UndoSave};
use std::{ops::Range, path::Path, rc::Rc};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ScriptEvent {
    BufRead,
    BufWrite,
    ModeChanged,
    TextChanged,
}

impl ScriptEvent {
    pub fn name(self) -> &'static str {
        match self {
            Self::BufRead => "BufRead",
            Self::BufWrite => "BufWrite",
            Self::ModeChanged => "ModeChanged",
            Self::TextChanged => "TextChanged",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ScriptEdit {
    pub range: Range<usize>,
    pub text: String,
}

pub struct ScriptContext<'a> {
    pub event: ScriptEvent,
    pub snapshot: &'a Snapshot,
    pub mode: &'static str,
    pub path: Option<&'a Path>,
    pub cursor: Pos,
}

pub trait ScriptHook {
    fn run(&self, context: ScriptContext<'_>) -> Result<Vec<ScriptEdit>, String>;
}

impl Editor {
    pub fn with_script_hook(mut self, hook: Rc<dyn ScriptHook>) -> Self {
        self.script_hook = Some(hook);
        self
    }

    pub(super) fn with_script_events(
        &mut self,
        run: impl FnOnce(&mut Self) -> Vec<Effect>,
    ) -> Vec<Effect> {
        if self.script_hook.is_none() || self.script_event_active {
            return run(self);
        }
        self.script_event_active = true;
        self.script_file_event = false;
        let mode = mode_name(self.mode());
        let buffer = self.windows[self.active_window].buffer;
        let version = self.buffers[buffer].version();
        let mut effects = run(self);
        let after_mode = self.windows[self.active_window].buffer;
        let after_version = self.buffers[after_mode].version();
        if mode != mode_name(self.mode()) {
            self.report_script_hook(ScriptEvent::ModeChanged);
        }
        if !self.script_file_event
            && buffer == self.windows[self.active_window].buffer
            && version != self.buffers[buffer].version()
        {
            self.report_script_hook(ScriptEvent::TextChanged);
        }
        if after_mode == self.windows[self.active_window].buffer
            && self.buffers[after_mode].version() != after_version
        {
            effects.extend(self.refresh_search_highlights());
        }
        self.script_event_active = false;
        effects
    }

    pub(super) fn report_script_hook(&mut self, event: ScriptEvent) {
        if let Err(error) = self.run_script_hook(event) {
            self.report_text_cursor_message(error);
        }
    }

    pub(super) fn run_script_hook(&mut self, event: ScriptEvent) -> Result<(), String> {
        self.run_buffer_script_hook(
            event,
            self.active_window,
            self.windows[self.active_window].buffer,
        )
    }

    pub(super) fn run_buffer_script_hook(
        &mut self,
        event: ScriptEvent,
        window: crate::WindowId,
        buffer: crate::BufferId,
    ) -> Result<(), String> {
        let Some(hook) = self.script_hook.as_ref().cloned() else {
            return Ok(());
        };
        self.script_file_event |= matches!(event, ScriptEvent::BufRead | ScriptEvent::BufWrite);
        let snapshot = self.buffers[buffer].snapshot();
        let in_window = self.windows[window].buffer == buffer;
        let cursor = if in_window {
            self.windows[window].cursor
        } else {
            self.windows
                .values()
                .find(|pane| pane.buffer == buffer)
                .map(|pane| pane.cursor)
                .or_else(|| self.buffers[buffer].mark('"'))
                .unwrap_or_default()
        };
        let edits = hook
            .run(ScriptContext {
                event,
                snapshot: &snapshot,
                mode: mode_name(self.mode()),
                path: self.syntax_path(buffer),
                cursor,
            })
            .map_err(|error| format!("Lua {}: {error}", event.name()))?;
        if edits.is_empty() {
            return Ok(());
        }
        if self.buffer_options[&buffer]["modifiable"] != crate::OptionValue::Bool(true) {
            return Err("E21: Cannot make changes, 'modifiable' is off".into());
        }
        let edits: Vec<_> = edits
            .into_iter()
            .map(|edit| Edit {
                range: edit.range,
                text: edit.text.into(),
            })
            .collect();
        if snapshot.edit_coordinates(&edits).is_none() {
            return Err(format!("Lua {}: 無効な編集範囲です", event.name()));
        }
        self.with_buffer_context_marks(window, buffer, |text| {
            let joined = text.undo_group_is_open();
            text.apply(Transaction {
                edits,
                mark_policy: MarkPolicy::Text,
                undo_save: if joined {
                    UndoSave::Continue
                } else {
                    UndoSave::Save
                },
                cursor_before: cursor,
                cursor_after: cursor,
            });
            if !joined {
                text.close_undo_group();
            }
        });
        if in_window {
            self.set_window_cursor(window, cursor);
        }
        Ok(())
    }
}

fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Normal => "normal",
        Mode::Insert => "insert",
        Mode::Visual { .. } => "visual",
    }
}
