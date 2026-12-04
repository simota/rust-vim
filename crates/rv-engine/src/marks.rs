use crate::{BufferId, Editor};
use rv_core::{NativePos, Pos};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FileMark {
    InBuffer(BufferId),
    RemovedBuffer { number: u32, position: NativePos },
}

pub(super) fn relative_mark(
    buffer: &rv_core::Buffer,
    pos: Pos,
    forward: bool,
    linewise: bool,
    count: u32,
) -> Option<Pos> {
    let key = |pos: Pos| (pos.line, if linewise { 0 } else { pos.byte });
    let origin = key(pos);
    let mut targets: Vec<_> = ('a'..='z')
        .filter_map(|name| buffer.mark(name))
        .map(key)
        .filter(|&target| {
            if forward {
                target > origin
            } else {
                target < origin
            }
        })
        .collect();
    targets.sort_unstable();
    targets.dedup();
    if !forward {
        targets.reverse();
    }
    let (line, byte) = targets
        .get(count.saturating_sub(1) as usize)
        .or_else(|| targets.last())
        .copied()
        .unwrap_or(origin);
    crate::motion::mark_destination_at(buffer, Pos { line, byte }, linewise)
}

impl Editor {
    /// Exアドレスの現在行（1始まり）。Exのsemicolonは0/負の現在行を残せるが、
    /// CoreのPosは常にbuffer内に保つ。
    pub fn ex_current_line(&self) -> i64 {
        self.windows[self.active_window]
            .ex_line_context
            .unwrap_or(self.cursor().0 as i64 + 1)
    }
    /// 1始まりのEx行`line`へcursorを移し、列は可能な範囲で保つ。0以下は
    /// cursorを1行目に置き、Exの現在行として値を保持する。
    pub fn set_ex_current_line(&mut self, line: i64) {
        let row = (line.max(1) as usize - 1).min(self.buffer().line_count() - 1);
        let byte = if line > 0 {
            let content = self
                .buffer()
                .line_content(row)
                .expect("resolved current line");
            self.cursor()
                .1
                .min(content.previous_boundary(content.len_bytes()).unwrap_or(0))
        } else {
            self.cursor().1
        };
        self.set_cursor(Pos { line: row, byte });
        self.windows[self.active_window].ex_line_context = (line <= 0).then_some(line);
    }
    pub(super) fn clear_ex_line_context(&mut self) {
        self.windows[self.active_window].ex_line_context = None;
    }
    /// `:{line}`: 1始まりの`line`（bufferへ切り詰め）の最初の非空白へ移る。
    pub fn execute_address_jump(&mut self, line: usize) {
        self.clear_ex_line_context();
        self.set_cursor(Pos {
            line: line.saturating_sub(1).min(self.buffer().line_count() - 1),
            byte: 0,
        });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
    }
    pub fn mark(&self, name: char) -> Option<Pos> {
        if matches!(name, '\'' | '`') {
            return self.windows[self.active_window].context_marks[0];
        }
        match self.file_marks.get(&name) {
            Some(FileMark::RemovedBuffer { position, .. }) => {
                Some(self.buffer().native_mark_position(*position))
            }
            Some(FileMark::InBuffer(id)) => self.buffers.get(*id)?.mark(name),
            None => self.buffer().mark(name),
        }
    }

    pub fn ex_mark_line(&self, name: char) -> Result<usize, &'static str> {
        if matches!(
            self.file_marks.get(&name),
            Some(FileMark::RemovedBuffer { .. })
        ) {
            return Err("E20: Mark not set");
        }
        self.mark(name)
            .map(|position| position.line + 1)
            .ok_or("マークがありません")
    }

    pub(super) fn with_context_marks<T>(
        &mut self,
        edit: impl FnOnce(&mut rv_core::Buffer) -> T,
    ) -> T {
        self.with_buffer_context_marks(
            self.active_window,
            self.windows[self.active_window].buffer,
            edit,
        )
    }

    pub(super) fn with_buffer_context_marks<T>(
        &mut self,
        window: crate::WindowId,
        id: crate::BufferId,
        edit: impl FnOnce(&mut rv_core::Buffer) -> T,
    ) -> T {
        let context_window = (self.windows[window].buffer == id).then_some(window);
        let mut context =
            context_window.map_or([None; 2], |window| self.windows[window].context_marks);
        let buffer = &mut self.buffers[id];
        let (other_windows, mut views): (Vec<_>, Vec<_>) = self
            .windows
            .iter()
            .filter(|(window, pane)| Some(*window) != context_window && pane.buffer == id)
            .map(|(window, pane)| {
                let cursor = NativePos {
                    line: pane.cursor.line,
                    column: buffer.native_byte_column(pane.cursor),
                };
                (
                    window,
                    rv_core::ViewPosition {
                        cursor,
                        topline: pane.topline,
                        topline_removed: false,
                    },
                )
            })
            .unzip();
        let affected: Vec<_> = self
            .windows
            .values_mut()
            .flat_map(|window| window.jumps.positions_in(id))
            .collect();
        let mut positions = affected.iter().map(|position| **position).collect();
        let edit = |buffer: &mut rv_core::Buffer| {
            buffer.with_tracked_positions(&mut positions, &mut views, |buffer| {
                buffer.with_context_marks(&mut context, edit)
            })
        };
        // A first :read can adopt the file name of a quickfix entry.
        // Those locations already refer to the text being loaded.
        let track_lines = self.quickfix.has_lists()
            && (self.files.contains_key(&id) || !buffer.is_empty_buffer());
        let (result, changes) = if track_lines {
            buffer.with_structural_changes(edit)
        } else {
            (edit(buffer), Vec::new())
        };
        for (destination, position) in affected.into_iter().zip(positions) {
            *destination = position;
        }
        for (window, view) in other_windows.into_iter().zip(views) {
            let pane = &mut self.windows[window];
            pane.cursor = buffer.native_mark_position(view.cursor);
            pane.topline = view.topline.min(buffer.line_count() - 1);
            if view.topline_removed {
                pane.top_screen_row = 0;
            }
        }
        if let Some(window) = context_window {
            self.windows[window].context_marks = context;
        }
        self.adjust_quickfix_lines(id, &changes);
        result
    }
    pub(super) fn set_pcmark(&mut self) {
        if self.global.is_some() {
            return;
        }
        self.record_window_jump(self.active_window);
        let window = &mut self.windows[self.active_window];
        window.context_marks = [Some(window.cursor), window.context_marks[0]];
    }
    pub(super) fn check_pcmark(&mut self) {
        // normal_cmd() calls checkpcmark() after the command, and a command
        // that starts Insert mode only ends when edit() returns: the check
        // runs when Insert mode is left.
        if self.global.is_some()
            || self.pending_substitute_operator.is_some()
            || self.mode == crate::Mode::Insert
        {
            return;
        }
        let window = &mut self.windows[self.active_window];
        if let Some(previous) = window.context_marks[1].take()
            && (window.context_marks[0].is_none() || window.context_marks[0] == Some(window.cursor))
        {
            window.context_marks[0] = Some(previous);
        }
    }

    pub(super) fn jump_to_mark(&mut self, name: char, linewise: bool) -> Vec<crate::Effect> {
        self.windows[self.active_window].desired_column = None;
        let current = self.windows[self.active_window].buffer;
        let target = match self.file_marks.get(&name).copied() {
            Some(FileMark::RemovedBuffer { number, .. }) => {
                self.report_text_cursor_message(format!("E92: Buffer {number} not found"));
                self.flush_generated_input();
                return Vec::new();
            }
            Some(FileMark::InBuffer(id)) => id,
            None => current,
        };
        let Some(pos) = self.mark(name) else {
            self.message = Some("マークが設定されていません".into());
            self.flush_generated_input();
            return Vec::new();
        };
        self.set_pcmark();
        if target != current {
            let buffer = &self.buffers[target];
            let position = NativePos {
                line: pos.line,
                column: buffer.native_byte_column(pos),
            };
            return self.jump_to_file_position(
                target,
                crate::jumplist::JumpDestination {
                    position,
                    linewise,
                    utf16: false,
                },
            );
        }
        let unaligned = !linewise
            && self
                .buffer()
                .line_content(pos.line)
                .is_some_and(|line| pos.byte < line.len_bytes())
            && self.buffer().pos_to_byte(pos).is_none();
        if let Some(pos) = crate::motion::mark_destination_at(self.buffer(), pos, linewise) {
            self.clear_ex_line_context();
            self.set_cursor(pos);
            self.windows[self.active_window].desired_column = None;
            if unaligned {
                self.windows[self.active_window].context_marks[1] = None;
            }
        }
        Vec::new()
    }
}
