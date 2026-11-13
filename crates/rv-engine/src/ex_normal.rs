use crate::{BufferId, Editor, Effect, Key, KeySource, Mode, QueuedKey, input_queue::InputAction};
use rv_core::Pos;
use std::ops::Range;

pub(super) struct NormalFrame {
    body: Vec<QueuedKey>,
    lines: Option<Range<usize>>,
    buffer: BufferId,
    parent: Option<QueuedKey>,
    after: rv_core::ByteText,
}
impl Editor {
    pub fn execute_normal(
        &mut self,
        command: &str,
        lines: Option<Range<usize>>,
        remap: bool,
        after: &str,
    ) -> Result<Vec<Effect>, String> {
        self.execute_normal_text(command, lines, remap, &after.into())
    }
    pub fn execute_normal_text(
        &mut self,
        command: &str,
        lines: Option<Range<usize>>,
        remap: bool,
        after: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        if command.is_empty() {
            return Err("normalにはキー列が必要です".into());
        }
        if lines
            .as_ref()
            .is_some_and(|lines| lines.is_empty() || lines.end > self.buffer().line_count())
        {
            return Err("normalの行範囲が不正です".into());
        }
        if self.normal_frames.len() >= 1000 {
            return Err("normalの再帰が深すぎます".into());
        }
        let buffer = self.windows[self.active_window].buffer;
        let body = command
            .chars()
            .map(|c| QueuedKey {
                key: match c {
                    '\x1b' => Key::Escape,
                    '\r' | '\n' => Key::Enter,
                    _ => Key::Char(c),
                },
                source: KeySource::Script,
                remap,
            })
            .collect();
        self.normal_frames.push(NormalFrame {
            body,
            lines,
            buffer,
            parent: self.current_input,
            after: after.into(),
        });
        self.queue_normal_body();
        self.input_scheduled = true;
        Ok(vec![Effect::ContinueInput])
    }
    fn queue_normal_body(&mut self) {
        let frame = self.normal_frames.last_mut().unwrap();
        let position = frame.lines.as_mut().map(|lines| {
            let row = lines.start;
            lines.start += 1;
            row
        });
        let body = frame.body.clone();
        if let Some(line) = position {
            self.set_cursor(Pos { line, byte: 0 });
        }
        self.input.prepend_action(InputAction::NormalEnd);
        self.input.prepend(body, 1);
    }
    pub(super) fn finish_normal(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.mode == Mode::Insert {
            self.input.prepend_action(InputAction::NormalEnd);
            self.insert_key(Key::Escape);
            return effects;
        }
        if self.command_line.is_some() {
            self.restore_search_origin();
            self.command_line = None;
            self.command_line_echo = None;
            self.command_line_register = false;
            self.command_line_literal = false;
            self.command_line_literal_number = Default::default();
            if self.search_input.take().is_some() {
                self.pending_change = None;
            }
        }
        self.parser.reset();
        self.record_register_pending = false;
        if self
            .normal_frames
            .last()
            .unwrap()
            .lines
            .as_ref()
            .is_some_and(|lines| !lines.is_empty())
        {
            self.queue_normal_body();
            return effects;
        }
        let frame = self.normal_frames.pop().unwrap();
        self.current_input = frame.parent;
        if self.normal_frames.is_empty() && self.global.is_none() {
            self.buffers[frame.buffer].close_undo_group();
            let current = self.windows[self.active_window].buffer;
            self.buffers[current].close_undo_group();
        }
        if !frame.after.is_empty() {
            effects.extend(self.execute_ex_text(&frame.after));
        }
        effects
    }
    pub(super) fn cancel_normal(&mut self) {
        for frame in self.normal_frames.drain(..) {
            if let Some(buffer) = self.buffers.get_mut(frame.buffer) {
                buffer.close_undo_group();
            }
        }
    }
}
