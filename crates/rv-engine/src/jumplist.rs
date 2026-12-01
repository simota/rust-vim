use crate::{BufferId, Editor, Effect, ExSilence, MessageLine, WindowId};
use rv_core::{NativePos, Pos};

const MAX_JUMPS: usize = 100;

#[derive(Clone, Copy)]
struct Jump {
    buffer: BufferId,
    position: NativePos,
}

#[derive(Clone, Copy)]
pub(super) struct JumpDestination {
    pub(super) position: NativePos,
    pub(super) linewise: bool,
    /// `position.column` counts UTF-16 code units of the line (an LSP
    /// location in a file that was not loaded when the jump started).
    pub(super) utf16: bool,
}

impl JumpDestination {
    pub(super) fn resolve(self, buffer: &rv_core::Buffer) -> Pos {
        let position = if self.utf16 {
            let line = self
                .position
                .line
                .min(buffer.line_count().saturating_sub(1));
            let text = buffer.line(line).unwrap_or_default();
            let text = text.strip_suffix('\n').unwrap_or(&text);
            let column = u32::try_from(self.position.column).unwrap_or(u32::MAX);
            Pos {
                line,
                byte: rv_core::decode_lsp_column(text, column, true),
            }
        } else {
            buffer.native_mark_position(self.position)
        };
        crate::motion::mark_destination_at(buffer, position, self.linewise)
            .unwrap_or_else(|| buffer.editing_floor_pos(position))
    }
}

#[derive(Clone, Default)]
pub(super) struct JumpList {
    entries: Vec<Jump>,
    index: usize,
}

impl JumpList {
    pub(super) fn positions_in(
        &mut self,
        buffer: BufferId,
    ) -> impl Iterator<Item = &mut NativePos> {
        self.entries
            .iter_mut()
            .filter(move |entry| entry.buffer == buffer)
            .map(|entry| &mut entry.position)
    }

    fn push(&mut self, jump: Jump) {
        if self.entries.len() == MAX_JUMPS {
            self.entries.remove(0);
        }
        self.entries.push(jump);
        self.index = self.entries.len();
    }

    fn deduplicate(&mut self) {
        let mut seen = std::collections::BTreeSet::new();
        let mut at = self.entries.len();
        let mut index = self.index;
        self.entries.reverse();
        self.entries.retain(|jump| {
            at -= 1;
            if seen.insert((jump.buffer, jump.position.line)) {
                true
            } else {
                if at < self.index {
                    index -= 1;
                }
                false
            }
        });
        self.entries.reverse();
        self.index = index;
    }

    fn move_by(&mut self, origin: Jump, by: isize) -> Option<(Jump, bool)> {
        self.deduplicate();
        let destination = self.index.checked_add_signed(by)?;
        if destination >= self.entries.len() {
            return None;
        }
        let at_end = self.index == self.entries.len();
        if at_end {
            self.push(origin);
            self.index -= 1;
        }
        self.index = self.index.checked_add_signed(by)?;
        Some((self.entries[self.index], at_end))
    }
}

impl Editor {
    pub fn clear_jumps(&mut self) {
        self.windows[self.active_window].jumps = JumpList::default();
    }

    pub fn show_jumps(&mut self, output: &mut Vec<MessageLine>, silent: bool) {
        let pane = &mut self.windows[self.active_window];
        pane.jumps.deduplicate();
        if silent {
            return;
        }
        let initial = output.len();
        self.push_listing_echo(output);
        let pane = &self.windows[self.active_window];
        let list = &pane.jumps;
        output.push(" jump line  col file/text".to_owned().into());
        for (index, jump) in list.entries.iter().enumerate() {
            let marker = if index == list.index { '>' } else { ' ' };
            let mut text = format!(
                "{marker} {:2} {:5} {:4} ",
                index.abs_diff(list.index),
                jump.position.line + 1,
                jump.position.column,
            )
            .into_bytes();
            if jump.buffer == pane.buffer {
                text.extend(self.jump_line_label(jump.position.line));
            } else {
                let path = self
                    .buffer_number(jump.buffer)
                    .and_then(|number| self.buffer_name_by_number(number));
                text.extend(self.format_status_file_name(path).as_encoded_bytes());
            }
            output.push(crate::format_native_message(&text, false));
        }
        if list.index == list.entries.len() {
            output.push(">".to_owned().into());
        }
        self.show_print_output(output.clone(), self.cursor(), initial != 0);
    }

    fn jump_line_label(&self, row: usize) -> Vec<u8> {
        let buffer = self.buffer();
        let Some(line) = buffer.line_content(row) else {
            return b"-invalid-".to_vec();
        };
        let start = buffer
            .pos_to_byte(Pos { line: row, byte: 0 })
            .expect("line start");
        let bytes = buffer.byte_text(start..start + line.len_bytes()).to_bytes();
        let start = bytes
            .iter()
            .position(|byte| !matches!(byte, b' ' | b'\t'))
            .unwrap_or(bytes.len());
        let bytes = &bytes[start..];
        let room = usize::from(self.cols.saturating_sub(16));
        let mut end = 0;
        let mut width = 0;
        while end < bytes.len() {
            let (_, length) = crate::native_message::decode_native_character(&bytes[end..]);
            let next = end + length;
            width += self
                .ambiwidth()
                .width(crate::format_native_message(&bytes[end..next], false).display());
            if width >= room {
                break;
            }
            end = next;
        }
        bytes[..end].to_vec()
    }

    pub(super) fn record_window_jump(&mut self, window: WindowId) {
        self.record_window_jump_from(window, window);
    }

    /// Vim's main() calls setpcmark() once the startup files are loaded and
    /// before the `-c` commands run, so the jump list starts with that
    /// position and `Ctrl-O` can return to it. The context marks already
    /// hold the startup position.
    pub fn record_startup_jump(&mut self) {
        self.record_window_jump(self.active_window);
    }

    pub(super) fn record_window_jump_from(&mut self, dest: WindowId, source: WindowId) {
        let source = &self.windows[source];
        let position = self.buffers[source.buffer]
            .native_position(source.cursor)
            .expect("window cursor");
        let jump = Jump {
            buffer: source.buffer,
            position,
        };
        self.windows[dest].jumps.push(jump);
    }

    pub(super) fn navigate_jumps(&mut self, forward: bool, count: u32) -> Vec<Effect> {
        let window = self.active_window;
        let pane = &mut self.windows[window];
        let origin = Jump {
            buffer: pane.buffer,
            position: self.buffers[pane.buffer]
                .native_position(pane.cursor)
                .expect("window cursor"),
        };
        let distance = count as isize * if forward { 1 } else { -1 };
        let Some((jump, recorded_origin)) = pane.jumps.move_by(origin, distance) else {
            self.flush_generated_input();
            return Vec::new();
        };
        if recorded_origin {
            pane.context_marks = [Some(pane.cursor), pane.context_marks[0]];
        }
        if jump.buffer == origin.buffer {
            let position = self.buffer().native_mark_position(jump.position);
            self.clear_ex_line_context();
            self.set_cursor(position);
            return Vec::new();
        }
        self.jump_to_file_position(
            jump.buffer,
            JumpDestination {
                position: jump.position,
                linewise: false,
                utf16: false,
            },
        )
    }

    pub(super) fn jump_to_file_position(
        &mut self,
        target: BufferId,
        destination: JumpDestination,
    ) -> Vec<Effect> {
        if self.is_modified() && !self.current_buffer_is_shared() && !self.keep_hidden_buffers() {
            self.unsaved_file_change_error();
            self.flush_generated_input();
            return Vec::new();
        }
        if matches!(self.mode, crate::Mode::Visual { .. }) {
            self.leave_visual();
        }
        match self.enter_buffer_at(target, ExSilence::Inherit, Some(destination), None) {
            Ok(effects) => self.configure_file_effects(effects, crate::FileIoOptions::default()),
            Err(message) => {
                self.report_text_cursor_message(message);
                self.flush_generated_input();
                Vec::new()
            }
        }
    }
}
