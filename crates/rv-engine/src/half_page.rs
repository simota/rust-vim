use crate::Editor;
use rv_core::Pos;

impl Editor {
    pub(super) fn half_page_down(&mut self, count: Option<u32>) {
        let last = self.buffer().line_count().saturating_sub(1);
        let mut cursor = self.cursor().0;
        if cursor == last {
            self.flush_generated_input();
            return;
        }
        let height = usize::from(self.rows.saturating_sub(1 + self.status_line_rows())).max(1);
        let window = &mut self.windows[self.active_window];
        if let Some(count) = count {
            window.half_page_lines = Some((count as usize).min(height));
        }
        let mut remaining = window.half_page_lines.unwrap_or((height / 2).max(1));
        let mut top = window.topline;
        let mut bottom = top;
        let mut room = height;
        while bottom <= last {
            let size = self.half_page_line_height(bottom, height);
            if size > room {
                break;
            }
            room -= size;
            bottom += 1;
        }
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
        cursor = cursor.clamp(top, bottom.saturating_sub(1).max(top));
        let pos = Pos {
            line: cursor,
            byte: 0,
        };
        let pos = crate::motion::destination(self.buffer(), pos, '^', None, 1)
            .map_or(pos, |(pos, _)| pos);
        self.set_cursor(pos);
        self.set_viewport(top, 0);
    }

    fn half_page_line_height(&self, line: usize, limit: usize) -> usize {
        let metrics = self.text_metrics();
        let columns = usize::from(metrics.columns).max(1);
        let text = self.buffer().line_content(line).expect("visible line");
        let mut cells = 0usize;
        for (byte, grapheme) in text.graphemes() {
            cells = cells.saturating_add(metrics.cells(text, byte, &grapheme, cells).total());
            if cells >= columns * limit {
                return limit;
            }
        }
        cells.max(1).div_ceil(columns)
    }
}
