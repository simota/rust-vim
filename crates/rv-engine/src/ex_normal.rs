use crate::{BufferId, Editor, Effect, Key, KeySource, Mode, QueuedKey, input_queue::InputAction};
use rv_core::Pos;
use std::ops::Range;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ExSilence {
    #[default]
    Inherit,
    Messages,
    MessagesAndErrors,
}
impl ExSilence {
    pub fn with_parent(self, parent: Self) -> Self {
        match (self, parent) {
            (Self::MessagesAndErrors, _) | (_, Self::MessagesAndErrors) => Self::MessagesAndErrors,
            (Self::Messages, _) | (_, Self::Messages) => Self::Messages,
            _ => Self::Inherit,
        }
    }
}

pub(super) struct NormalFrame {
    body: Vec<QueuedKey>,
    lines: Option<Range<usize>>,
    buffer: BufferId,
    parent: Option<QueuedKey>,
    after: rv_core::ByteText,
    silence: ExSilence,
    global_echo: Option<crate::CommandLineEcho>,
    pub(super) wrapped_echo: Option<(crate::CommandLineEcho, usize)>,
}
pub(super) fn native_characters(
    text: &rv_core::ByteText,
) -> impl Iterator<Item = rv_core::NativeCodepoint> + '_ {
    let mut chars = text.as_str().char_indices().peekable();
    std::iter::from_fn(move || {
        let (at, c) = chars.next()?;
        let value = if let Some((value, length)) = text.raw_utf8_at(at) {
            while chars.peek().is_some_and(|(next, _)| *next < at + length) {
                chars.next();
            }
            value
        } else {
            c as u32
        };
        Some(rv_core::NativeCodepoint::new(value).expect("Native UTF8"))
    })
}

fn normal_keys(command: &rv_core::ByteText) -> impl Iterator<Item = Key> {
    let bytes = command.to_bytes();
    let mut offset = 0;
    let mut modifiers = 0;
    std::iter::from_fn(move || {
        let (value, modifiers) = loop {
            match &bytes[offset..] {
                [] => return None,
                [0x80, 0xfc, mask, ..] => {
                    modifiers = *mask;
                    offset += 3;
                }
                // The escaped K_SPECIAL encodes a literal byte, not a terminal key.
                [0x80, 0xfe, _, ..] => {
                    offset += 3;
                    break (0x80, std::mem::take(&mut modifiers));
                }
                [0x80, first, second, ..] => {
                    offset += 3;
                    let name = [*first, *second];
                    let modifiers = std::mem::take(&mut modifiers);
                    // Keep a modifier prefix distinct from an already encoded modified key
                    // while the mapping table matches the original key sequence.
                    return Some(if modifiers == 0 {
                        Key::from_terminal_code(name, 0)
                    } else {
                        Key::Special { name, modifiers }
                    });
                }
                input => {
                    let (value, length) = crate::native_message::decode_native_character(input);
                    offset += length;
                    break (value, std::mem::take(&mut modifiers));
                }
            }
        };
        Some(match (value, modifiers) {
            (10 | 13, 0) => Key::Enter,
            (27, 0) => Key::Escape,
            (value, modifiers) => char::from_u32(value)
                .map(|character| Key::received_character(character, modifiers))
                .unwrap_or_else(|| {
                    Key::Native(rv_core::NativeCodepoint::new(value).expect("Native UTF8"))
                }),
        })
    })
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
        self.execute_normal_bytes(&command.into(), lines, remap, after)
    }
    pub fn execute_normal_bytes(
        &mut self,
        command: &rv_core::ByteText,
        lines: Option<Range<usize>>,
        remap: bool,
        after: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        self.execute_normal_with_silence(command, lines, remap, after, ExSilence::Inherit)
    }
    pub fn execute_normal_with_silence(
        &mut self,
        command: &rv_core::ByteText,
        lines: Option<Range<usize>>,
        remap: bool,
        after: &rv_core::ByteText,
        silence: ExSilence,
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
        let body = normal_keys(command)
            .map(|key| QueuedKey {
                key,
                source: KeySource::Script,
                remap,
            })
            .collect();
        let silence = silence.with_parent(self.ex_silence());
        let global_echo = (self.global.is_some() && silence != ExSilence::Inherit)
            .then(|| self.completed_command_line_echo().cloned())
            .flatten();
        self.normal_frames.push(NormalFrame {
            body,
            lines,
            buffer,
            parent: self.current_input,
            after: after.into(),
            silence,
            global_echo,
            wrapped_echo: None,
        });
        self.queue_normal_body();
        self.input_scheduled = true;
        Ok(vec![Effect::ContinueInput])
    }
    pub fn normal_ex_silence(&self) -> ExSilence {
        self.normal_frames
            .last()
            .map_or(ExSilence::Inherit, |frame| frame.silence)
    }

    pub(super) fn keep_wrapped_normal_echo(
        &mut self,
        depth: usize,
        echo: crate::CommandLineEcho,
        scroll: usize,
    ) {
        if self.normal_frames.len() > depth && self.normal_ex_silence() == ExSilence::Messages {
            self.normal_frames.last_mut().unwrap().wrapped_echo = Some((echo, scroll));
        }
    }
    fn queue_normal_body(&mut self) {
        let frame = self.normal_frames.last_mut().unwrap();
        let position = frame.lines.as_mut().map(|lines| {
            let row = lines.start;
            lines.start += 1;
            row
        });
        let body = frame.body.clone();
        let silent = frame.silence != ExSilence::Inherit;
        if let Some(line) = position {
            self.set_cursor(Pos { line, byte: 0 });
        }
        self.input.prepend_action(InputAction::NormalEnd);
        self.input.prepend_with_silence(body, 1, silent);
    }
    pub(super) fn finish_normal(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        if self.mode == Mode::Insert {
            self.input.prepend_action(InputAction::NormalEnd);
            self.insert_literal = None;
            self.insert_key(Key::Escape);
            return effects;
        }
        if self.command_line.is_some() {
            self.restore_search_origin();
            self.command_line = None;
            self.command_line_echo = None;
            self.command_line_register = None;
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
        if self.command_line_echo.is_none()
            && self.message.is_none()
            && self.history_output.is_none()
        {
            self.command_line_echo = frame.global_echo;
        }
        self.script_normal_finished |= self.script_ex_active;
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
    pub fn take_script_normal_finished(&mut self) -> bool {
        std::mem::take(&mut self.script_normal_finished)
    }
    pub(super) fn cancel_normal(&mut self) {
        for frame in self.normal_frames.drain(..) {
            if let Some(buffer) = self.buffers.get_mut(frame.buffer) {
                buffer.close_undo_group();
            }
        }
    }
}
