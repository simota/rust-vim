use crate::{Editor, OptionValue};
use rv_core::Pos;

pub(super) fn default_scroll(height: u16) -> OptionValue {
    OptionValue::Int(i64::from((height / 2).max(1)))
}

impl Editor {
    pub(super) fn half_page_down(&mut self, count: Option<u32>) {
        let last = self.buffer().line_count().saturating_sub(1);
        let mut cursor = self.cursor().0;
        if cursor == last {
            self.flush_generated_input();
            return;
        }
        let (height, mut remaining) = self.half_page_amount(count);
        let mut top = self.windows[self.active_window].topline;
        let (mut bottom, mut room) = self.half_page_bottom(top, height);
        let mut scrolled = false;
        while remaining > 0 && bottom <= last {
            let size = self.half_page_line_height(top, height);
            if size > remaining && scrolled {
                remaining = 0;
                break;
            }
            remaining = remaining.saturating_sub(size);
            top += 1;
            cursor = (cursor + 1).min(last);
            scrolled = true;
            room += size;
            while bottom <= last {
                let size = self.half_page_line_height(bottom, height);
                if size > room {
                    break;
                }
                room -= size;
                bottom += 1;
            }
        }
        cursor = cursor.saturating_add(remaining).min(last);
        self.finish_half_page(cursor, top, bottom);
    }

    pub(super) fn half_page_up(&mut self, count: Option<u32>) {
        let mut cursor = self.cursor().0;
        if cursor == 0 {
            self.flush_generated_input();
            return;
        }
        let (height, mut remaining) = self.half_page_amount(count);
        let mut top = self.windows[self.active_window].topline;
        let original_top = top;
        while remaining > 0 && top > 0 {
            let size = self.half_page_line_height(top - 1, height);
            if size > remaining && top != original_top {
                remaining = 0;
                break;
            }
            remaining = remaining.saturating_sub(size);
            top -= 1;
            cursor = cursor.saturating_sub(1);
        }
        cursor = cursor.saturating_sub(remaining);
        let (bottom, _) = self.half_page_bottom(top, height);
        self.finish_half_page(cursor, top, bottom);
    }

    fn half_page_amount(&mut self, count: Option<u32>) -> (usize, usize) {
        let height = self.scroll_height();
        let window = &mut self.windows[self.active_window];
        if let Some(count) = count {
            window.scroll = OptionValue::Int(i64::from(count.min(u32::from(height))));
        }
        let OptionValue::Int(lines) = window.scroll else {
            unreachable!("scroll type");
        };
        (usize::from(height), lines as usize)
    }

    pub(super) fn scroll_height(&self) -> u16 {
        self.window_areas()
            .into_iter()
            .find(|area| area.window == self.active_window)
            .map_or(1, |area| area.rows.max(1))
    }

    pub(super) fn reset_active_tab_scroll(&mut self) {
        self.reset_tab_scroll(self.active_tab);
    }

    fn reset_tab_scroll(&mut self, tab: usize) {
        for area in self.tab_window_areas(tab) {
            self.windows[area.window].scroll = default_scroll(area.rows);
        }
    }

    pub(super) fn reset_scroll_for_height(&mut self) {
        for tab in 0..self.tabs.len() {
            self.reset_tab_scroll(tab);
        }
    }

    fn half_page_bottom(&self, mut bottom: usize, height: usize) -> (usize, usize) {
        let mut room = height;
        while bottom < self.buffer().line_count() && room > 0 {
            let size = self.half_page_line_height(bottom, height);
            if size > room {
                break;
            }
            room -= size;
            bottom += 1;
        }
        (bottom, room)
    }

    fn finish_half_page(&mut self, cursor: usize, top: usize, bottom: usize) {
        let pos = Pos {
            line: cursor.clamp(top, bottom.saturating_sub(1).max(top)),
            byte: 0,
        };
        let pos = crate::motion::destination(self.buffer(), pos, '^', None, 1)
            .map_or(pos, |(pos, _)| pos);
        self.set_cursor(pos);
        self.set_viewport(top, 0);
    }

    fn half_page_line_height(&self, line: usize, limit: usize) -> usize {
        let metrics = self.text_metrics();
        let text = self.buffer().line_content(line).expect("visible line");
        let mut cells = 0usize;
        for (byte, grapheme) in text.graphemes() {
            cells = cells.saturating_add(metrics.cells(text, byte, &grapheme, cells).total());
            if metrics.screen_position(cells).0 >= limit {
                return limit;
            }
        }
        metrics.screen_position(cells.saturating_sub(1)).0 + 1
    }
}
