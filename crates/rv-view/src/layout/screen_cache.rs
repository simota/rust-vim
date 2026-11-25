use super::{measure_line, tab_end};
use crate::{Cell, Frame, Style};
use rv_core::{Buffer, LineChanges};
use rv_engine::{BufferId, Editor, TextMetrics};

struct Pending {
    body: Frame,
    before: Buffer,
    changes: LineChanges,
    scroll: usize,
    viewport: (usize, usize),
    metrics: TextMetrics,
    buffer: BufferId,
    epoch: u64,
    line_edit: bool,
}
struct CommandScreen {
    body: Frame,
    before: Buffer,
    scroll: usize,
    viewport: (usize, usize),
    metrics: TextMetrics,
    buffer: BufferId,
    epoch: u64,
}
struct Active {
    body: Frame,
    logical: Frame,
    version: u64,
    viewport: (usize, usize),
    metrics: TextMetrics,
    buffer: BufferId,
    epoch: u64,
    lines: Vec<CachedLine>,
    cursor: (usize, usize),
    geometry_generation: u64,
    full_redraw: bool,
    // 通常履歴の行対応はcmdline判定だけに使い、本文は論理描画する。
    retains_body: bool,
    bottom: usize,
}
#[derive(Clone)]
struct CachedLine {
    line: Option<usize>,
    rows: usize,
}
impl CachedLine {
    fn apply(&mut self, changes: LineChanges) {
        let old_end = changes.end.saturating_add_signed(-changes.line_delta);
        if let Some(line) = self.line {
            if line >= changes.first && line < old_end {
                self.line = None;
            } else if line >= old_end {
                self.line = Some(line.saturating_add_signed(changes.line_delta));
            }
        }
    }
}
fn cached_lines(
    buffer: &Buffer,
    view: (usize, usize),
    metrics: TextMetrics,
    height: usize,
) -> Vec<CachedLine> {
    let mut result = Vec::new();
    let mut used = 0;
    for line in view.0..buffer.line_count() {
        if used >= height {
            break;
        }
        let rows = measure_line(buffer.line_content(line).unwrap(), metrics, None, false)
            .0
            .saturating_sub(if line == view.0 { view.1 } else { 0 });
        used += rows;
        result.push(CachedLine {
            line: Some(line),
            rows,
        });
    }
    result
}
fn paint_at(editor: &Editor, body: &mut Frame, line: usize, row: usize, count: usize) {
    let height = usize::from(body.dimensions().1.saturating_sub(1));
    let count = count.min(height.saturating_sub(row));
    let mut source = Frame::new(body.dimensions().0, count as u16 + 1);
    super::render_buffer_at(editor, &mut source, None, (line, 0), None, None, None);
    for offset in 0..count {
        for col in 0..body.dimensions().0 {
            body.set_cell(
                col,
                (row + offset) as u16,
                source.cell(col, offset as u16).unwrap().clone(),
            );
        }
    }
}
impl Active {
    fn scroll(&mut self, editor: &mut Editor) -> bool {
        let height = usize::from(self.body.dimensions().1.saturating_sub(1));
        let cursor = editor.cursor().0;
        if cursor.saturating_sub(self.bottom) > height {
            return false;
        }
        for _ in 0..2 {
            let scrolled = (self.bottom..=cursor)
                .map(|line| {
                    measure_line(
                        editor.buffer().line_content(line).unwrap(),
                        self.metrics,
                        None,
                        false,
                    )
                    .0
                })
                .sum::<usize>();
            if scrolled >= height.saturating_sub(2) {
                return false;
            }
            let old_top = self.viewport.0;
            let mut top = old_top;
            let mut used = 0;
            while used < scrolled && top < editor.buffer().line_count() {
                used += measure_line(
                    editor.buffer().line_content(top).unwrap(),
                    self.metrics,
                    None,
                    false,
                )
                .0;
                top += 1;
            }
            if top == old_top {
                return false;
            }
            let approximate_bottom = self.bottom.saturating_add(top - old_top);
            self.scroll_to(editor, top, height);
            editor.set_viewport(top, 0);
            if self.bottom == approximate_bottom || cursor < self.bottom {
                return true;
            }
        }
        true
    }
    fn scroll_to(&mut self, editor: &Editor, top: usize, height: usize) {
        let mut used = 0;
        let anchor = self.lines.iter().enumerate().find_map(|(index, entry)| {
            if entry.line == Some(top) {
                Some((index, used))
            } else {
                used += entry.rows;
                None
            }
        });
        let mut row = 0;
        let mut line = top;
        if let Some((anchor, shift)) = anchor {
            let old = self.body.clone();
            for y in 0..height.saturating_sub(shift) {
                for x in 0..self.body.dimensions().0 {
                    self.body.set_cell(
                        x,
                        y as u16,
                        old.cell(x, (y + shift) as u16).unwrap().clone(),
                    );
                }
            }
            self.lines.drain(..anchor);
            let count = self
                .lines
                .iter()
                .take_while(|entry| {
                    let Some(cached_line) = entry.line else {
                        return false;
                    };
                    if row + shift + entry.rows > height {
                        false
                    } else {
                        row += entry.rows;
                        line = cached_line + 1;
                        true
                    }
                })
                .count();
            self.lines.truncate(count);
        } else {
            self.lines.clear();
        }
        while row < height && line < editor.buffer().line_count() {
            let rows = measure_line(
                editor.buffer().line_content(line).unwrap(),
                self.metrics,
                None,
                false,
            )
            .0;
            paint_at(editor, &mut self.body, line, row, rows);
            self.lines.push(CachedLine {
                line: Some(line),
                rows,
            });
            row += rows;
            line += 1;
        }
        self.viewport = (top, 0);
        self.bottom = line;
        let mut logical = Frame::new(self.body.dimensions().0, self.body.dimensions().1);
        super::render_buffer_at(editor, &mut logical, None, self.viewport, None, None, None);
        if line >= editor.buffer().line_count() {
            copy_rows(&logical, &mut self.body, row, height);
        }
        self.logical = logical;
    }
    fn update(&mut self, editor: &Editor, changes: LineChanges, height: usize) -> bool {
        let mut scrolled = false;
        for entry in &mut self.lines {
            entry.apply(changes);
        }
        let mut index = 0;
        let mut row = 0;
        let mut line = self.viewport.0;
        let mut redraw_tail = false;
        let mut bottom_start = height;
        while row < height && line < editor.buffer().line_count() {
            let dirty = line == changes.first || (line >= changes.first && line < changes.end);
            if dirty && line == changes.first {
                if let Some(anchor) =
                    (index..self.lines.len()).find(|&i| self.lines[i].line == Some(changes.end))
                {
                    let old_rows: usize = self.lines[index..anchor]
                        .iter()
                        .map(|entry| entry.rows)
                        .sum();
                    let replacement =
                        cached_lines(editor.buffer(), (line, 0), self.metrics, height + 1)
                            .into_iter()
                            .take(changes.end.saturating_sub(line))
                            .collect::<Vec<_>>();
                    let new_rows: usize = replacement.iter().map(|entry| entry.rows).sum();
                    let delta = new_rows as isize - old_rows as isize;
                    if row + delta.unsigned_abs() >= height.saturating_sub(2) {
                        redraw_tail = true;
                    } else {
                        if delta != 0 {
                            scrolled = true;
                            let previous = self.body.clone();
                            for y in row..height {
                                for x in 0..self.body.dimensions().0 {
                                    let source = (y as isize - delta) as usize;
                                    self.body.set_cell(
                                        x,
                                        y as u16,
                                        if source >= row && source < height {
                                            previous.cell(x, source as u16).unwrap().clone()
                                        } else {
                                            Cell::default()
                                        },
                                    );
                                }
                            }
                            if delta < 0 {
                                bottom_start = height.saturating_sub(delta.unsigned_abs());
                            }
                        }
                        self.lines.splice(index..anchor, replacement);
                    }
                } else {
                    redraw_tail = true;
                }
            }
            let entry = self.lines.get(index);
            let repaint = dirty
                || redraw_tail
                || row >= bottom_start
                || entry.is_none_or(|entry| entry.line.is_none());
            if repaint {
                let rows = measure_line(
                    editor.buffer().line_content(line).unwrap(),
                    self.metrics,
                    None,
                    false,
                )
                .0;
                paint_at(editor, &mut self.body, line, row, rows);
                let entry = CachedLine {
                    line: Some(line),
                    rows,
                };
                if index < self.lines.len() {
                    self.lines[index] = entry;
                } else {
                    self.lines.push(entry);
                }
                row += rows;
                line += 1;
            } else {
                let entry = &self.lines[index];
                row += entry.rows;
                line = entry.line.unwrap() + 1;
            }
            index += 1;
        }
        self.lines.truncate(index);
        if line >= editor.buffer().line_count() {
            for y in row..height {
                for x in 0..self.body.dimensions().0 {
                    let mut cell = if x == 0 {
                        Cell::new("~", 1)
                    } else {
                        Cell::default()
                    };
                    if x == 0 {
                        cell.style = Style::EndOfBuffer;
                    }
                    self.body.set_cell(x, y as u16, cell);
                }
            }
        }
        self.bottom = line;
        scrolled
    }
}
#[derive(Default)]
pub(super) struct ScreenCache {
    redraws_command_line: bool,
    changes: Option<LineChanges>,
    buffer: Option<BufferId>,
    pending: Option<Pending>,
    command: Option<CommandScreen>,
    active: Option<Active>,
}
fn buffer_id(e: &Editor) -> BufferId {
    e.window(e.active_window_id())
        .expect("active window")
        .buffer_id()
}
fn row(
    buffer: &Buffer,
    line: usize,
    view: (usize, usize),
    metrics: TextMetrics,
    limit: usize,
) -> usize {
    let mut rows = 0usize;
    for n in view.0..line.min(buffer.line_count()) {
        if let Some(text) = buffer.line_content(n) {
            rows = rows.saturating_add(measure_line(text, metrics, None, false).0);
        }
        if rows.saturating_sub(view.1) >= limit {
            return limit;
        }
    }
    rows.saturating_sub(view.1)
}

fn copy_rows(from: &Frame, to: &mut Frame, start: usize, end: usize) {
    let (cols, rows) = to.dimensions();
    for y in start..end.min(usize::from(rows.saturating_sub(1))) {
        for x in 0..cols {
            to.set_cell(
                x,
                y as u16,
                from.cell(x, y as u16).cloned().unwrap_or_default(),
            );
        }
    }
}
impl ScreenCache {
    pub(super) fn redraws_command_line(&self) -> bool {
        self.redraws_command_line
    }
    pub(super) fn prepare(&mut self, e: &mut Editor) -> bool {
        let id = buffer_id(e);
        if self.buffer != Some(id) {
            self.buffer = Some(id);
            self.changes = None;
            self.pending = None;
            self.active = None;
        }
        if let Some(changes) = e.take_line_changes() {
            if let Some(old) = self.changes.as_mut() {
                old.merge(changes)
            } else {
                self.changes = Some(changes)
            }
        }
        if let Some(active) = self.active.as_ref()
            && (active.geometry_generation != e.screen_geometry_generation()
                || active.metrics != e.presentation_text_metrics()
                || active.body.dimensions() != e.dimensions())
        {
            self.active = None;
        }
        if let Some(active) = self.active.as_mut() {
            if active.epoch != e.screen_redraw_generation() {
                active.epoch = e.screen_redraw_generation();
                active.full_redraw = true;
            }
            if !active.retains_body {
                return false;
            }
            if e.history_output().is_none() && e.presentation_viewport() == active.viewport {
                let cursor = e.cursor().0;
                if e.cursor() == active.cursor
                    || (cursor >= active.viewport.0 && cursor < active.bottom)
                {
                    active.cursor = e.cursor();
                    return true;
                }
                if cursor >= active.bottom {
                    let prepared = active.scroll(e);
                    if prepared {
                        active.cursor = e.cursor();
                    }
                    return prepared;
                }
            }
        }
        false
    }
    pub(super) fn paint(&mut self, e: &Editor, frame: &mut Frame) {
        self.redraws_command_line = false;
        let id = buffer_id(e);
        let metrics = e.presentation_text_metrics();
        let viewport = e.presentation_viewport();
        let epoch = e.screen_redraw_generation();
        let height = usize::from(frame.dimensions().1.saturating_sub(1));
        if let Some(output) = e.history_output() {
            if (output.reuses_read_screen() || output.restores_edited_body())
                && !output.more()
                && let Some(changes) = self.changes
            {
                self.pending = Some(Pending {
                    body: frame.clone(),
                    before: Buffer::from_snapshot(e.presentation_buffer().snapshot()),
                    changes,
                    scroll: output.body_restore_scroll(frame.dimensions().0),
                    viewport,
                    metrics,
                    buffer: id,
                    epoch,
                    line_edit: output.restores_edited_body(),
                });
            } else {
                self.pending = None;
            }
            return;
        }
        let changes = self.changes.take();
        if e.command_line().is_some() {
            let scroll = e.command_line_display_rows() - 1;
            if scroll == 0 {
                self.command = None;
            } else if self.command.as_ref().is_none_or(|command| {
                command.scroll != scroll
                    || command.viewport != viewport
                    || command.metrics != metrics
                    || command.buffer != id
                    || command.epoch != epoch
                    || command.body.dimensions() != frame.dimensions()
                    || command.before.version() != e.presentation_buffer().version()
            }) {
                // cmdlineのscrollはviewportを変えないが、後続readはこの行対応を使う。
                self.command = Some(CommandScreen {
                    body: frame.clone(),
                    before: Buffer::from_snapshot(e.presentation_buffer().snapshot()),
                    scroll,
                    viewport,
                    metrics,
                    buffer: id,
                    epoch,
                });
            }
        } else if e.wrapped_file_read_scroll() == 0 {
            self.command = None;
        } else if let Some(changes) = changes
            && let Some(command) = self.command.take()
            && command.scroll == e.wrapped_file_read_scroll()
        {
            self.pending = Some(Pending {
                body: command.body,
                before: command.before,
                changes,
                scroll: command.scroll,
                viewport: command.viewport,
                metrics: command.metrics,
                buffer: command.buffer,
                epoch: command.epoch,
                line_edit: false,
            });
        }
        if let Some(pending) = self.pending.take() {
            self.active = None;
            if pending.buffer == id
                && pending.epoch == epoch
                && pending.viewport == viewport
                && pending.metrics == metrics
                && pending.body.dimensions() == frame.dimensions()
                && pending.scroll <= usize::from(frame.dimensions().1.saturating_sub(5))
                && e.presentation_number_gutter_width() == 0
            {
                let before = &pending.before;
                let current = Buffer::from_snapshot(e.buffer().snapshot());
                let mut top = 0;
                let mut line = viewport.0;
                while top < pending.scroll && line < before.line_count() {
                    top = row(before, line + 1, viewport, metrics, height + 1);
                    line += 1;
                }
                let start = row(before, pending.changes.first, viewport, metrics, height + 1);
                let end =
                    row(&current, pending.changes.end, viewport, metrics, height + 1).max(top);
                let end = cached_lines(&current, viewport, metrics, end)
                    .iter()
                    .map(|entry| entry.rows)
                    .sum::<usize>();
                let old_end =
                    row(before, before.line_count(), viewport, metrics, height + 1).min(height);
                let new_end = row(
                    &current,
                    current.line_count(),
                    viewport,
                    metrics,
                    height + 1,
                )
                .min(height);
                let inserted_at_viewport_start =
                    pending.line_edit && pending.changes.line_delta > 0 && start == 0;
                if !inserted_at_viewport_start && start < top && end < old_end && end < new_end {
                    let logical = frame.clone();
                    let old_change_end = pending
                        .changes
                        .end
                        .saturating_add_signed(-pending.changes.line_delta);
                    let retained_end = if pending.line_edit
                        && pending.changes.line_delta < 0
                        && pending.changes.first == pending.changes.end
                        && row(before, old_change_end, viewport, metrics, height) >= new_end
                    {
                        new_end
                    } else {
                        height
                    };
                    copy_rows(&pending.body, frame, end, retained_end);
                    let mut lines = cached_lines(before, viewport, metrics, height);
                    if retained_end < height {
                        let mut used = 0;
                        lines.retain(|entry| {
                            used += entry.rows;
                            used <= retained_end
                        });
                    }
                    for entry in &mut lines {
                        entry.apply(pending.changes);
                    }
                    let mut used = 0;
                    for (index, entry) in cached_lines(&current, viewport, metrics, end)
                        .into_iter()
                        .enumerate()
                    {
                        used += entry.rows;
                        if index < lines.len() {
                            lines[index] = entry;
                        } else {
                            lines.push(entry);
                        }
                        if used >= end {
                            break;
                        }
                    }
                    let mut used = 0;
                    let mut bottom = viewport.0;
                    for entry in &lines {
                        if used >= height {
                            break;
                        }
                        used += entry.rows;
                        bottom = entry.line.map_or(bottom, |line| line + 1);
                    }
                    if pending.line_edit {
                        // Retained rows can be invalid while their logical lines
                        // still fit in the viewport.
                        let visible = cached_lines(&current, viewport, metrics, height);
                        if let Some(line) = visible.last().and_then(|entry| entry.line) {
                            bottom = bottom.max(line + 1);
                        }
                    }
                    self.active = Some(Active {
                        body: frame.clone(),
                        logical,
                        version: e.buffer().version(),
                        viewport,
                        metrics,
                        buffer: id,
                        epoch,
                        lines,
                        cursor: e.cursor(),
                        geometry_generation: e.screen_geometry_generation(),
                        full_redraw: false,
                        retains_body: true,
                        bottom,
                    });
                }
            }
        } else if let Some(mut active) = self.active.take()
            && active.buffer == id
            && active.epoch == epoch
            && active.metrics == metrics
            && active.viewport == viewport
            && active.body.dimensions() == frame.dimensions()
        {
            let logical = frame.clone();
            let mut retain = true;
            if active.full_redraw {
                active.body = logical.clone();
                active.lines = cached_lines(e.buffer(), viewport, metrics, height);
                active.bottom = active
                    .lines
                    .last()
                    .and_then(|entry| entry.line)
                    .map_or(viewport.0, |line| line + 1);
                active.full_redraw = false;
            } else if let Some(changes) = changes {
                self.redraws_command_line = active.update(e, changes, height);
            } else if e.buffer().version() != active.version {
                retain = false;
            }
            if retain {
                if active.retains_body {
                    for y in 0..height {
                        if (0..frame.dimensions().0)
                            .any(|x| logical.cell(x, y as u16) != active.logical.cell(x, y as u16))
                        {
                            // 変更通知のない行は、表示styleの更新だけを反映する。
                            if changes.is_none() {
                                copy_rows(&logical, &mut active.body, y, y + 1);
                            }
                        }
                    }
                    copy_rows(&active.body, frame, 0, height);
                } else {
                    active.body = logical.clone();
                    active.lines = cached_lines(e.buffer(), viewport, metrics, height);
                    active.bottom = active
                        .lines
                        .last()
                        .and_then(|entry| entry.line)
                        .map_or(viewport.0, |line| line + 1);
                }
                active.logical = logical;
                active.version = e.buffer().version();
                active.cursor = e.cursor();
                self.active = Some(active);
            }
        }
        if self.active.is_none()
            && (e.history_message_keeps_text_cursor() || e.normal_interrupt_hint_visible())
            && e.mode() == rv_engine::Mode::Normal
            && !e.readonly_messages_active()
            && !e.unreported_move_is_visible()
            && !e.filter_preparation_is_pending()
            && e.presentation_number_gutter_width() == 0
            && height > 0
            && metrics.columns > 0
        {
            let lines = cached_lines(e.buffer(), viewport, metrics, height);
            let bottom = lines
                .last()
                .and_then(|entry| entry.line)
                .map_or(viewport.0, |line| line + 1);
            self.active = Some(Active {
                body: frame.clone(),
                logical: frame.clone(),
                version: e.buffer().version(),
                viewport,
                metrics,
                buffer: id,
                epoch,
                lines,
                cursor: e.cursor(),
                geometry_generation: e.screen_geometry_generation(),
                full_redraw: false,
                retains_body: false,
                bottom,
            });
        }
        if self
            .active
            .as_ref()
            .is_some_and(|active| active.retains_body)
            && frame.cursor().is_none()
        {
            let cursor = e.cursor();
            let snapshot = e.buffer();
            if let Some(text) = snapshot.line_content(cursor.0)
                && let Some((col, offset)) =
                    measure_line(text, metrics, Some(cursor.1), tab_end(e)).1
            {
                let y = row(snapshot, cursor.0, viewport, metrics, height + 1) + offset;
                frame
                    .set_cursor((y < usize::from(frame.dimensions().1)).then_some((col, y as u16)));
            }
        }
    }
}
