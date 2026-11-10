use super::{measure_line, tab_end};
use crate::{Cell, Frame};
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
}
struct Active {
    body: Frame,
    logical: Frame,
    snapshot: Buffer,
    version: u64,
    viewport: (usize, usize),
    metrics: TextMetrics,
    buffer: BufferId,
    epoch: u64,
    valid_end: usize,
    bottom: usize,
}
#[derive(Default)]
pub(super) struct ScreenCache {
    changes: Option<LineChanges>,
    buffer: Option<BufferId>,
    pending: Option<Pending>,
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
            && (active.epoch != e.screen_redraw_generation()
                || active.metrics != e.presentation_text_metrics()
                || active.body.dimensions() != e.dimensions())
        {
            self.active = None;
        }
        self.active.as_ref().is_some_and(|active| {
            let cursor = e.cursor().0;
            e.history_output().is_none()
                && cursor >= active.viewport.0
                && cursor < active.bottom
                && e.presentation_viewport() == active.viewport
        })
    }
    pub(super) fn paint(&mut self, e: &Editor, frame: &mut Frame) {
        let id = buffer_id(e);
        let metrics = e.presentation_text_metrics();
        let viewport = e.presentation_viewport();
        let epoch = e.screen_redraw_generation();
        let height = usize::from(frame.dimensions().1.saturating_sub(1));
        if let Some(output) = e.history_output() {
            if output.reuses_read_screen()
                && !output.more()
                && let Some(changes) = self.changes
            {
                self.pending = Some(Pending {
                    body: frame.clone(),
                    before: Buffer::from_snapshot(e.presentation_buffer().snapshot()),
                    changes,
                    scroll: output.shown(),
                    viewport,
                    metrics,
                    buffer: id,
                    epoch,
                });
            } else {
                self.pending = None;
            }
            return;
        }
        let changes = self.changes.take();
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
                if start < top && end < old_end && end < new_end {
                    let logical = frame.clone();
                    copy_rows(&pending.body, frame, end, height);
                    let visible_end = (viewport.0..before.line_count())
                        .find(|&n| row(before, n, viewport, metrics, height + 1) >= height)
                        .unwrap_or(before.line_count());
                    self.active = Some(Active {
                        body: frame.clone(),
                        logical,
                        snapshot: current,
                        version: e.buffer().version(),
                        viewport,
                        metrics,
                        buffer: id,
                        epoch,
                        valid_end: visible_end,
                        bottom: visible_end.saturating_add_signed(pending.changes.line_delta),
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
            if let Some(changes) = changes {
                if changes.end >= active.valid_end {
                    retain = false;
                } else {
                    let old_end = changes.end.saturating_add_signed(-changes.line_delta);
                    let first = row(
                        &active.snapshot,
                        changes.first,
                        viewport,
                        metrics,
                        height + 1,
                    )
                    .min(height);
                    let before =
                        row(&active.snapshot, old_end, viewport, metrics, height + 1).min(height);
                    let after =
                        row(e.buffer(), changes.end, viewport, metrics, height + 1).min(height);
                    let difference = after as isize - before as isize;
                    if difference != 0 {
                        let previous = active.body.clone();
                        for y in first..height {
                            for x in 0..frame.dimensions().0 {
                                let source = (y as isize - difference) as usize;
                                let cell = if source >= first && source < height {
                                    previous.cell(x, source as u16).cloned().unwrap_or_default()
                                } else {
                                    Cell::default()
                                };
                                active.body.set_cell(x, y as u16, cell);
                            }
                        }
                        let bottom_start = height.saturating_sub(difference.unsigned_abs());
                        copy_rows(&logical, &mut active.body, bottom_start, height);
                    }
                    copy_rows(&logical, &mut active.body, first, after.max(first + 1));
                    active.valid_end = active.valid_end.saturating_add_signed(changes.line_delta);
                    active.bottom = active.bottom.saturating_add_signed(changes.line_delta);
                }
            } else if e.buffer().version() != active.version {
                retain = false;
            }
            if retain {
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
                active.logical = logical;
                active.snapshot = Buffer::from_snapshot(e.buffer().snapshot());
                active.version = e.buffer().version();
                self.active = Some(active);
            }
        }
        if self.active.is_some() && frame.cursor().is_none() {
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
