//! Window scrolling (`Ctrl-E` `Ctrl-Y` `Ctrl-F` `Ctrl-B`, `z` commands) and
//! the screen-relative motions `H` `M` `L`, following Vim 8.2's move.c
//! (`scrollup`, `scrolldown`, `onepage`, `get_scroll_overlap`,
//! `scroll_cursor_top/bot/halfway`) and normal.c `nv_scroll` with
//! 'scrolloff' 0.
use crate::Editor;
use rv_core::Pos;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZScroll {
    /// `zt`, or `z<CR>` with `first_nonblank`.
    Top { first_nonblank: bool },
    /// `zz`, or `z.`.
    Middle { first_nonblank: bool },
    /// `zb`, or `z-`.
    Bottom { first_nonblank: bool },
}

impl ZScroll {
    pub(crate) fn from_key(c: char) -> Option<Self> {
        Some(match c {
            't' => Self::Top {
                first_nonblank: false,
            },
            '\r' | '\n' => Self::Top {
                first_nonblank: true,
            },
            'z' => Self::Middle {
                first_nonblank: false,
            },
            '.' => Self::Middle {
                first_nonblank: true,
            },
            'b' => Self::Bottom {
                first_nonblank: false,
            },
            '-' => Self::Bottom {
                first_nonblank: true,
            },
            _ => return None,
        })
    }
}

/// Visible extent of the active window: the first line below the window
/// (`botline`) and the number of `~` rows after the last line.
struct Extent {
    botline: usize,
    empty_rows: usize,
}

impl Editor {
    fn scroll_geometry(&mut self) -> (usize, crate::TextMetrics) {
        self.sync_viewport();
        let area = self
            .window_areas()
            .into_iter()
            .find(|area| area.window == self.active_window)
            .expect("active window area");
        let (metrics, _) = self
            .window_text_metrics(area.window, area.cols)
            .expect("active window metrics");
        (usize::from(area.rows.max(1)), metrics)
    }

    fn plines(&self, line: usize, height: usize, metrics: crate::TextMetrics) -> usize {
        crate::half_page::line_height(
            self.buffer().line_content(line).expect("scrolled line"),
            metrics,
            usize::MAX / 2,
        )
        .min(height.max(1) * 2)
    }

    fn extent(&self, top: usize, height: usize, metrics: crate::TextMetrics) -> Extent {
        let count = self.buffer().line_count();
        let mut used = 0;
        let mut line = top;
        while line < count {
            let size = self.plines(line, height, metrics);
            if used + size > height {
                return Extent {
                    botline: line,
                    empty_rows: 0,
                };
            }
            used += size;
            line += 1;
        }
        Extent {
            botline: count,
            empty_rows: height - used,
        }
    }

    /// Keeps the cursor inside the window after the top line changed, like
    /// Vim's `cursor_correct()` with 'scrolloff' 0, keeping the wanted column.
    fn correct_cursor_into_view(&mut self, height: usize, metrics: crate::TextMetrics) -> bool {
        let top = self.windows[self.active_window].topline;
        let extent = self.extent(top, height, metrics);
        let last = extent.botline.saturating_sub(1).max(top);
        let cursor = self.cursor().0;
        let target = if cursor < top {
            top
        } else if cursor > last {
            last
        } else {
            return false;
        };
        self.move_cursor_keeping_column(target);
        true
    }

    fn move_cursor_keeping_column(&mut self, line: usize) {
        let window = &self.windows[self.active_window];
        let pos = window.cursor;
        let desired = window.desired_column;
        let (key, count) = if line >= pos.line {
            ('j', line - pos.line)
        } else {
            ('k', pos.line - line)
        };
        if count == 0 {
            return;
        }
        let resolved = crate::motion::destination_with_columns(
            self.buffer(),
            pos,
            key,
            desired,
            count as u32,
            self.text_metrics(),
        );
        if let Some((next, column)) = resolved {
            self.set_cursor(next);
            self.windows[self.active_window].desired_column = column;
        }
    }

    fn cursor_to_first_nonblank(&mut self, line: usize) {
        let pos = Pos { line, byte: 0 };
        let pos = crate::motion::destination(self.buffer(), pos, '^', None, 1)
            .map_or(pos, |(pos, _)| pos);
        self.set_cursor(pos);
    }

    /// `Ctrl-E` (`up`, text moves up) and `Ctrl-Y`.
    pub(super) fn scroll_lines(&mut self, up: bool, count: Option<u32>) {
        let (height, metrics) = self.scroll_geometry();
        let count = count.unwrap_or(1) as usize;
        let last = self.buffer().line_count() - 1;
        let top = self.windows[self.active_window].topline;
        let top = if up {
            top.saturating_add(count).min(last)
        } else {
            top.saturating_sub(count)
        };
        let row = self.windows[self.active_window].top_screen_row;
        self.set_viewport(
            top,
            if top == self.windows[self.active_window].topline {
                row
            } else {
                0
            },
        );
        self.correct_cursor_into_view(height, metrics);
    }

    /// `Ctrl-F` and `Ctrl-B`; returns false when Vim beeps.
    pub(super) fn scroll_page(&mut self, forward: bool, count: Option<u32>) -> bool {
        let (height, metrics) = self.scroll_geometry();
        let line_count = self.buffer().line_count();
        if line_count == 1 {
            return false;
        }
        let mut ok = true;
        for _ in 0..count.unwrap_or(1) {
            let top = self.windows[self.active_window].topline;
            let extent = self.extent(top, height, metrics);
            if forward {
                if top + 1 >= line_count && extent.botline >= line_count {
                    ok = false;
                    break;
                }
                if extent.botline >= line_count {
                    self.set_viewport(line_count - 1, 0);
                } else {
                    let new_top = self.scroll_overlap(extent.botline, false, height, metrics);
                    self.set_viewport(new_top, 0);
                    let pos = Pos {
                        line: new_top,
                        byte: 0,
                    };
                    self.set_cursor(pos);
                }
            } else {
                if top == 0 {
                    ok = false;
                    break;
                }
                // The line above the window becomes (about) the bottom line.
                let mut bottom = self.scroll_overlap(top - 1, true, height, metrics);
                if bottom >= line_count {
                    bottom = line_count - 1;
                }
                self.move_cursor_keeping_column(bottom);
                let mut line = bottom as isize;
                let mut used = 0usize;
                while used <= height && line >= 0 {
                    line -= 1;
                    if line < 0 {
                        break;
                    }
                    used += self.plines(line as usize, height, metrics);
                }
                let new_top = if line < 0 {
                    0
                } else {
                    let candidate = line as usize + 2;
                    if candidate >= top { top - 1 } else { candidate }
                };
                self.set_viewport(new_top, 0);
            }
        }
        self.correct_cursor_into_view(height, metrics);
        if ok {
            self.cursor_to_first_nonblank(self.cursor().0);
        }
        ok
    }

    /// Vim's `get_scroll_overlap`: starting at `line` (just outside the
    /// window), the line that keeps one or two lines of context.
    fn scroll_overlap(
        &self,
        line: usize,
        downward: bool,
        height: usize,
        metrics: crate::TextMetrics,
    ) -> usize {
        let count = self.buffer().line_count();
        let min_height = height.saturating_sub(2);
        let size = |line: Option<usize>| -> Option<usize> {
            line.filter(|&line| line < count)
                .map(|line| self.plines(line, height, metrics))
        };
        let step = |line: usize| -> Option<usize> {
            if downward {
                Some(line + 1)
            } else {
                line.checked_sub(1)
            }
        };
        let Some(h1) = size(Some(line)) else {
            return line;
        };
        if h1 > min_height {
            return line;
        }
        let l1 = step(line);
        let Some(h2) = size(l1) else { return line };
        if h2 + h1 > min_height {
            return line;
        }
        let l1 = l1.expect("overlap line");
        let l2 = step(l1);
        let Some(h3) = size(l2) else { return line };
        if h3 + h2 > min_height {
            return line;
        }
        let l2 = l2.expect("overlap line");
        let l3 = step(l2);
        match size(l3) {
            Some(h4) if h4 + h3 + h2 <= min_height && h3 + h2 + h1 <= min_height => l2,
            _ => l1,
        }
    }

    /// `zt` `zz` `zb` and their first-non-blank forms.
    pub(super) fn scroll_cursor(&mut self, scroll: ZScroll, count: Option<u32>) {
        let (height, metrics) = self.scroll_geometry();
        // nv_zet(): a count other than the cursor line is a jump to that
        // line (setpcmark()) that keeps the byte column as far as the line
        // allows (check_cursor_col()) and leaves curswant alone.
        if let Some(count) = count.filter(|&count| count as usize != self.cursor().0 + 1) {
            let line = (count as usize)
                .saturating_sub(1)
                .min(self.buffer().line_count() - 1);
            self.set_pcmark();
            let window = &self.windows[self.active_window];
            let (byte, desired) = (window.cursor.byte, window.desired_column);
            let text = self.buffer().line_content(line).expect("count line");
            let byte = if byte >= text.len_bytes() {
                text.editing_previous_boundary(text.len_bytes())
                    .unwrap_or(0)
            } else {
                text.editing_floor_boundary(byte)
            };
            self.set_cursor(Pos { line, byte });
            self.windows[self.active_window].desired_column = desired;
        }
        let cursor = self.cursor().0;
        let first_nonblank = match scroll {
            ZScroll::Top { first_nonblank }
            | ZScroll::Middle { first_nonblank }
            | ZScroll::Bottom { first_nonblank } => first_nonblank,
        };
        let top = match scroll {
            ZScroll::Top { .. } => cursor,
            ZScroll::Bottom { .. } => {
                let mut used = self.plines(cursor, height, metrics);
                let mut top = cursor;
                while top > 0 {
                    let size = self.plines(top - 1, height, metrics);
                    if used + size > height {
                        break;
                    }
                    used += size;
                    top -= 1;
                }
                top
            }
            ZScroll::Middle { .. } => {
                let count = self.buffer().line_count();
                let mut used = self.plines(cursor, height, metrics);
                let (mut above, mut below) = (0usize, 0usize);
                let (mut top, mut bottom) = (cursor, cursor);
                while top > 0 {
                    if below <= above {
                        if bottom + 1 < count {
                            bottom += 1;
                            let size = self.plines(bottom, height, metrics);
                            used += size;
                            if used > height {
                                break;
                            }
                            below += size;
                        } else {
                            below += 1;
                        }
                    }
                    if below > above {
                        let size = self.plines(top - 1, height, metrics);
                        used += size;
                        if used > height {
                            break;
                        }
                        above += size;
                        top -= 1;
                    }
                }
                top
            }
        };
        self.set_viewport(top, 0);
        if first_nonblank {
            self.cursor_to_first_nonblank(cursor);
        }
    }

    /// Target line of `H`, `M` or `L`.
    pub(super) fn screen_line(&mut self, motion: crate::Motion, count: Option<u32>) -> usize {
        let (height, metrics) = self.scroll_geometry();
        let top = self.windows[self.active_window].topline;
        let extent = self.extent(top, height, metrics);
        let count1 = count.unwrap_or(1).max(1) as usize;
        let line_count = self.buffer().line_count();
        match motion {
            crate::Motion::ScreenBottom => {
                // Vim line numbers: botline - 1 is the last line in the window.
                let bottom = extent.botline; // 1-based number of the last line
                if count1 > bottom {
                    0
                } else {
                    bottom - (count1 - 1) - 1
                }
            }
            crate::Motion::ScreenMiddle => {
                let half = (height - extent.empty_rows).div_ceil(2);
                let mut used = 0;
                let mut n = 0;
                while top + n + 1 < line_count {
                    used += self.plines(top + n, height, metrics);
                    if used >= half {
                        break;
                    }
                    n += 1;
                }
                if n > 0 && used > height {
                    n -= 1;
                }
                (top + n).min(line_count - 1)
            }
            _ => {
                // Pinned 8.2.3995 counts from the top line without stopping at
                // the window (9.1 stops there); outside an operator
                // cursor_correct() then brings the line into the window.
                (top + (count1 - 1)).min(line_count - 1)
            }
        }
    }

    /// Vim's `cursor_correct()` with 'scrolloff' 0 for a cursor line chosen
    /// by `H` or `L` outside an operator: a line above the window moves to
    /// the top line unless the window starts at line 1, a line below it moves
    /// to the last line shown unless the window shows the end of the buffer.
    pub(super) fn correct_screen_line(&mut self, line: usize) -> usize {
        let (height, metrics) = self.scroll_geometry();
        let top = self.windows[self.active_window].topline;
        let extent = self.extent(top, height, metrics);
        // Vim's w_botline is the first line below the window.
        let below = extent.botline;
        if line >= top && line < below {
            return line;
        }
        let last = below.saturating_sub(1);
        if top >= last {
            return if top == last { top } else { last };
        }
        if line < top && top > 0 {
            top
        } else if line > last && below < self.buffer().line_count() {
            last
        } else {
            line
        }
    }
}
