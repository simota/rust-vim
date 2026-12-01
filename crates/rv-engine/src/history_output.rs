use crate::{
    CommandLineEcho, Editor, Effect, Key, KeySource, MessageHighlight, QueuedKey, RequestId,
};
use rv_core::{Buffer, IoError, UndoBranch};
use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::{Rc, Weak};
use unicode_segmentation::UnicodeSegmentation;

/// The text shown while waiting for a message-page response.
pub fn more_prompt(help: bool) -> &'static str {
    if help {
        "-- More -- SPACE/d/j: screen/page/line down, b/u/k: up, q: quit "
    } else {
        "-- More --"
    }
}

/// The number of additional message lines permitted by a forward response.
pub fn more_advance(key: Key, rows: u16) -> Option<usize> {
    match key {
        Key::Char(' ' | 'f')
        | Key::Special {
            name: [b'k', b'N'],
            modifiers: 0,
        } => Some(usize::from(rows.saturating_sub(1)).max(1)),
        Key::Enter | Key::Char('\r' | '\n' | 'j') | Key::Down => Some(1),
        Key::Char('d') => Some(usize::from(rows / 2).max(1)),
        Key::Char('G') => Some(usize::MAX),
        _ => None,
    }
}

pub fn more_back(key: Key, rows: u16, waiting: bool) -> Option<usize> {
    match key {
        Key::Char('b')
        | Key::Special {
            name: [b'k', b'P'],
            modifiers: 0,
        } => Some(usize::from(rows.saturating_sub(1)).max(1)),
        Key::Char('u') => Some(usize::from(rows / 2).max(1)),
        Key::Char('k') | Key::Up => Some(1),
        Key::Backspace | Key::Char('\x08') if waiting => Some(1),
        Key::Char('g') => Some(usize::MAX),
        _ => None,
    }
}

pub struct HistoryBackground {
    pub(super) buffer: Buffer,
    pub(super) number_width: Option<u16>,
    pub(super) tabstop: std::num::NonZeroUsize,
    cursor: (usize, usize),
    viewport: (usize, usize),
}
impl HistoryBackground {
    pub(super) fn copy_snapshot(&self) -> Self {
        Self {
            buffer: Buffer::from_snapshot(self.buffer.snapshot()),
            number_width: self.number_width,
            tabstop: self.tabstop,
            cursor: self.cursor,
            viewport: self.viewport,
        }
    }

    pub(super) fn text_metrics(&self, editor: &Editor) -> crate::TextMetrics {
        editor.text_metrics_with_gutter(
            Editor::gutter_for_lines(self.buffer.line_count(), self.number_width),
            self.tabstop,
        )
    }
    pub(super) fn apply_to_global_preview(
        self,
        preview: &mut crate::readonly_warning::ReadonlyPreview,
    ) {
        preview.tabstop = self.tabstop;
        preview.buffer = self.buffer;
        preview.cursor = self.cursor;
        preview.viewport = self.viewport;
    }
    pub(super) fn capture(editor: &Editor) -> Self {
        let window = editor
            .window(editor.active_window_id())
            .expect("active window");
        Self {
            buffer: Buffer::from_snapshot(editor.presentation_buffer().snapshot()),
            number_width: editor.minimum_number_width(),
            tabstop: editor.tabstop(),
            cursor: editor.cursor(),
            viewport: (window.topline(), window.top_screen_row()),
        }
    }
}
#[derive(Clone, Debug)]
pub enum HistoryScreenChange {
    Resize {
        cols: u16,
        rows: u16,
        more: bool,
    },
    Forward {
        lines: Vec<String>,
        highlights: HistoryHighlights,
        replayed: usize,
        positioned: Vec<Vec<HistoryReplayChunk>>,
        prompt: &'static str,
    },
    Replace {
        rows_back: usize,
        lines: Vec<String>,
        highlights: HistoryHighlights,
    },
    Backward {
        lines: Vec<String>,
        highlights: HistoryHighlights,
        chunks: BTreeMap<usize, Vec<(usize, String)>>,
        positioned: Vec<Vec<HistoryReplayChunk>>,
        insert: bool,
        moved: bool,
    },
    Prompt {
        text: &'static str,
        clear: bool,
    },
}

#[derive(Clone, Debug)]
pub struct HistoryReplayChunk {
    pub column: u16,
    pub text: String,
    pub highlights: Vec<MessageHighlight>,
}

struct PositionedReplay {
    command: Option<HistoryReplayChunk>,
    ends: Vec<usize>,
    initial: usize,
}

impl PositionedReplay {
    fn row_count(&self, logical: usize) -> usize {
        self.ends.partition_point(|&end| end <= logical) + logical.saturating_sub(self.initial)
    }

    fn after_rows(&self, rows: usize) -> usize {
        if rows <= self.ends.len() {
            rows.checked_sub(1).map_or(0, |index| self.ends[index])
        } else {
            self.initial + rows - self.ends.len()
        }
    }
}

type PrintControls = BTreeMap<usize, Vec<crate::print_screen::PrintControl>>;
type HistoryHighlights = BTreeMap<usize, Vec<MessageHighlight>>;

pub struct HistoryRestore {
    pub viewport: (usize, usize),
    /// Buffer and drawing metrics from before a read command inserted text.
    pub pre_read_screen: Option<(rv_core::Snapshot, crate::TextMetrics)>,
    before_input: bool,
}

enum EditedBodyRestore {
    Ex,
    WrappedSearch,
}

pub struct HistoryOutput {
    display_identity: Rc<()>,
    starts_on_blank_screen: bool,
    /// The screen behind the output was cleared and not redrawn (the
    /// output of a shell command was acknowledged): the lines stay at the
    /// bottom of an empty screen.
    pub(crate) ends_on_blank_screen: bool,
    pub(super) opening_file_report: bool,
    kept_message: Option<String>,
    kept_text_message: Option<rv_core::ByteText>,
    pub(super) retain_file_report_on_ack: bool,
    file_report_search: Option<FileReportSearch>,
    pub(super) reuse_read_screen: bool,
    restore_edited_body: Option<EditedBodyRestore>,
    pub(super) command_line_scroll: usize,
    pub(super) background: HistoryBackground,
    pre_read_metrics: Option<crate::TextMetrics>,
    raw_lines: Vec<String>,
    print_controls: PrintControls,
    raw_highlights: HistoryHighlights,
    logical_lines: Option<Vec<String>>,
    message_lines: Option<Vec<crate::MessageLine>>,
    listing_rows_before_overlay: BTreeMap<(usize, usize), String>,
    message_echo: Option<Vec<crate::CommandLineEchoCell>>,
    retains_visible_body: bool,
    positions: Vec<(usize, usize)>,
    printed: usize,
    print_newlines: bool,
    print_cursor: Option<(usize, usize)>,
    undolist: bool,
    pub(crate) continuing_ex_output: bool,
    screen_changes: Vec<HistoryScreenChange>,
    track_screen_changes: bool,
    positioned_replay: Option<PositionedReplay>,
    lines: Vec<String>,
    shown: usize,
    page_end: usize,
    paging: bool,
    help: bool,
    interrupted: bool,
    streaming: bool,
    completion_candidates: Option<BTreeMap<usize, Vec<Range<usize>>>>,
    pub(super) completion_preview: Option<String>,
    pub(super) completion_list_continuation: CompletionListContinuation,
    completion_preceding_output: Option<Rc<ExScrollback>>,
    completion_read_report: Option<FileReadScrollback>,
    completion_input: Option<CompletionInputOutput>,
    ambiwidth: crate::Ambiwidth,
}

#[derive(Clone, Default)]
pub(super) struct ExScrollback {
    pub(super) lines: Vec<String>,
    pub(super) file_read_report: Option<FileReadScrollback>,
}

/// Writes overwritten by the final file report on the same row.
#[derive(Clone)]
pub(super) struct FileReadScrollback {
    pub(super) request: crate::RequestId,
    pub(super) command_end: Option<(usize, String)>,
    pub(super) name: String,
    pub(super) startup: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CompletionListContinuation {
    #[default]
    None,
    Match,
    Longest {
        before_listing: bool,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CompletionInputOutput {
    Overlay,
    History,
    Cancelled,
    ListingDismissed,
    Acknowledgement,
    Continuation,
}

#[derive(Clone, Copy)]
struct FileReportSearch {
    input_reached_bottom: bool,
    overwrote_report: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FileReportDisplay {
    Confirmed,
    ConfirmedSearch,
    DirectInput,
    AfterDirectInput { rows: usize, column: u16 },
    AfterDirectOutput,
}

impl HistoryOutput {
    pub fn has_completion_input(&self) -> bool {
        self.completion_input.is_some()
    }
    fn continues_completion_acknowledgement(&self) -> bool {
        self.completion_input == Some(CompletionInputOutput::Continuation)
    }

    fn prepare_lines(lines: &[String], preserve_c1: bool) -> Vec<String> {
        lines
            .iter()
            .flat_map(|line| line.split('\n'))
            .map(|line| Self::prepare_line(line, preserve_c1))
            .collect()
    }
    fn prepare_line(line: &str, preserve_c1: bool) -> String {
        let mut output = String::new();
        for ch in line.chars() {
            if ch.is_control() && !(preserve_c1 && matches!(ch, '\u{80}'..='\u{9f}')) {
                output.extend(ch.escape_default());
            } else {
                output.push(ch);
            }
        }
        output
    }
    pub fn starts_on_blank_screen(&self) -> bool {
        self.starts_on_blank_screen
    }
    pub fn ends_on_blank_screen(&self) -> bool {
        self.ends_on_blank_screen
    }
    pub fn opening_file_report(&self) -> bool {
        self.opening_file_report
    }
    pub fn display_identity(&self) -> Weak<()> {
        Rc::downgrade(&self.display_identity)
    }
    pub fn cursor_before_print(&self) -> Option<(usize, usize)> {
        self.print_cursor.filter(|_| self.more())
    }
    pub fn minimum_scroll(&self) -> usize {
        self.command_line_scroll
    }
    pub fn reuses_read_screen(&self) -> bool {
        self.reuse_read_screen
    }
    pub fn raw_lines(&self) -> &[String] {
        self.logical_lines.as_deref().unwrap_or(&self.raw_lines)
    }
    pub fn message_lines(&self) -> Option<&[crate::MessageLine]> {
        self.message_lines.as_deref()
    }
    fn raw_highlights(lines: &[crate::MessageLine], split: bool) -> HistoryHighlights {
        let mut output = HistoryHighlights::new();
        let mut index = 0;
        for line in lines {
            let mut offset = 0;
            for part in line
                .display()
                .splitn(if split { usize::MAX } else { 1 }, '\n')
            {
                let end = offset + part.len();
                for highlight in line.highlights() {
                    let start = highlight.display.start.max(offset);
                    let stop = highlight.display.end.min(end);
                    if start < stop {
                        let raw_offset = |at| {
                            let prefix = &part[..at - offset];
                            if split {
                                Self::prepare_line(prefix, true).len()
                            } else {
                                prefix.len()
                            }
                        };
                        output.entry(index).or_default().push(MessageHighlight {
                            display: raw_offset(start)..raw_offset(stop),
                            style: highlight.style,
                        });
                    }
                }
                index += 1;
                offset = end + 1;
            }
        }
        output
    }
    pub fn highlights_on_line(&self, row: usize) -> Vec<MessageHighlight> {
        let Some(&(next, end)) = self.positions.get(row) else {
            return Vec::new();
        };
        let (index, start) = row
            .checked_sub(1)
            .map_or((0, 0), |previous| self.positions[previous]);
        let Some(highlights) = self.raw_highlights.get(&index) else {
            return Vec::new();
        };
        let end = if next == index {
            end
        } else {
            self.raw_lines[index].len()
        };
        highlights
            .iter()
            .filter_map(|highlight| {
                let first = highlight.display.start.max(start);
                let last = highlight.display.end.min(end);
                (first < last).then(|| MessageHighlight {
                    display: first - start..last - start,
                    style: highlight.style,
                })
            })
            .collect()
    }
    fn screen_highlights(&self, rows: std::ops::Range<usize>) -> HistoryHighlights {
        if self.raw_highlights.is_empty() {
            return HistoryHighlights::new();
        }
        rows.enumerate()
            .filter_map(|(index, row)| {
                let styles = self.highlights_on_line(row);
                (!styles.is_empty()).then_some((index, styles))
            })
            .collect()
    }
    fn print_controls(lines: &[crate::MessageLine], split: bool) -> PrintControls {
        let mut index = 0;
        let mut controls = PrintControls::new();
        for line in lines {
            if !line.print_controls().is_empty() {
                controls.insert(index, line.print_controls().to_vec());
            }
            index += if split {
                line.display().split('\n').count()
            } else {
                1
            };
        }
        controls
    }
    fn install_message_lines(&mut self, lines: Vec<crate::MessageLine>, columns: u16, split: bool) {
        self.raw_highlights = Self::raw_highlights(&lines, split);
        let controls = Self::print_controls(&lines, split);
        if !controls.is_empty() {
            self.print_controls = controls;
            self.rewrap(columns);
        }
        self.paint_wrapped_listing_echo(&lines);
        self.keep_message_lines(lines);
    }
    fn paint_wrapped_listing_echo(&mut self, lines: &[crate::MessageLine]) {
        use unicode_segmentation::UnicodeSegmentation;

        let Some(echo) = lines.first() else {
            return;
        };
        let [first, ..] = echo.wrapped_listing_rows() else {
            return;
        };
        self.lines[0].clone_from(first);
        if echo.listing_echo_scrolled() && self.more() {
            // The first input row has scrolled off the screen. Its last
            // chunk is still available when the pager redraws the first page.
            self.page_end += 1;
            self.shown += 1;
            self.printed = self.shown;
        }
        for (row, (line, background)) in self
            .lines
            .iter_mut()
            .zip(echo.wrapped_listing_rows())
            .enumerate()
            .take(self.shown)
            .skip(1)
        {
            let width = self.ambiwidth.width(line);
            let mut column = 0;
            let suffix = background
                .grapheme_indices(true)
                .find_map(|(offset, glyph)| {
                    let start = column;
                    column += self.ambiwidth.width(glyph);
                    (start >= width).then_some((start, &background[offset..]))
                });
            if let Some((start, suffix)) = suffix {
                self.listing_rows_before_overlay
                    .insert(self.positions[row], line.clone());
                line.extend(std::iter::repeat_n(' ', start - width));
                line.push_str(suffix);
            }
        }
    }
    fn keep_message_lines(&mut self, lines: Vec<crate::MessageLine>) {
        self.logical_lines = Some(Self::prepare_lines(
            &lines
                .iter()
                .map(|line| line.text().to_owned())
                .collect::<Vec<_>>(),
            true,
        ));
        self.message_lines = Some(lines);
    }
    pub fn retains_visible_body(&self) -> bool {
        self.retains_visible_body
    }
    pub fn restores_edited_body(&self) -> bool {
        self.restore_edited_body.is_some()
    }
    pub fn body_restore_scroll(&self, columns: u16) -> usize {
        let prompt_scroll = match self.restore_edited_body {
            Some(EditedBodyRestore::WrappedSearch) => {
                self.wrapped_prompt(columns).len().saturating_sub(1)
            }
            _ => 0,
        };
        self.shown() + prompt_scroll
    }
    /// Whether the most recently drawn cells supply the output background.
    pub fn uses_cached_body(&self) -> bool {
        self.retains_visible_body && self.pre_read_metrics.is_none()
    }
    pub(super) fn has_ex_output_prefix(&self, lines: &[crate::MessageLine]) -> bool {
        (self.print_cursor.is_some() || self.undolist)
            && self
                .message_lines()
                .is_some_and(|prefix| lines.starts_with(prefix))
    }
    pub fn message_echo(&self) -> Option<&[crate::CommandLineEchoCell]> {
        self.message_echo.as_deref()
    }
    pub fn lines(&self) -> &[String] {
        &self.lines
    }
    pub fn prompt(&self) -> &'static str {
        if self.streaming && !self.more() {
            ""
        } else if !self.more() && self.interrupted {
            "Interrupt: Press ENTER or type command to continue"
        } else if !self.more() {
            "Press ENTER or type command to continue"
        } else {
            more_prompt(self.help)
        }
    }
    pub fn wrapped_prompt(&self, columns: u16) -> Vec<String> {
        Self::wrap_from(
            &[self.prompt().into()],
            (0, 0),
            columns,
            self.ambiwidth,
            true,
        )
        .0
    }
    pub fn file_report_search_rows(&self, columns: u16, rows: u16) -> usize {
        let height = usize::from(rows);
        let prompt = self.wrapped_prompt(columns).len().min(height);
        let padding = self.minimum_scroll().saturating_sub(self.shown());
        (prompt + padding + 1).min(height)
    }
    pub fn file_report_prompt_cursor_at_bottom(&self) -> bool {
        self.file_report_search
            .is_some_and(|search| search.input_reached_bottom)
    }
    pub(super) fn use_background(&mut self, background: HistoryBackground) {
        self.background = background;
    }
    pub(super) fn use_pre_read_background(
        &mut self,
        background: HistoryBackground,
        metrics: crate::TextMetrics,
    ) {
        self.use_background(background);
        self.pre_read_metrics = Some(metrics);
    }
    pub(super) fn keep_message_after_ack(&mut self, message: String) {
        self.kept_message = Some(message);
    }
    pub fn shown(&self) -> usize {
        self.shown
    }
    pub fn more(&self) -> bool {
        if self.is_completion_listing() {
            self.paging && self.page_end <= self.lines.len()
        } else {
            self.shown < self.lines.len()
        }
    }
    pub fn is_completion_listing(&self) -> bool {
        self.completion_candidates.is_some()
    }
    pub fn completion_preview(&self) -> Option<&str> {
        self.completion_preview.as_deref()
    }
    pub fn completion_list_continuation(&self) -> CompletionListContinuation {
        self.completion_list_continuation
    }
    /// The heading and visible candidate rows from the latest listing.
    pub fn latest_completion_listing(&self) -> Option<(&str, &[String])> {
        let (&first_candidate, _) = self.completion_candidates.as_ref()?.first_key_value()?;
        let heading = self
            .positions
            .iter()
            .position(|&position| position == (first_candidate, 0))?;
        let (heading, lines) = self.lines.get(heading..self.shown)?.split_first()?;
        Some((heading, lines))
    }
    fn quit_completion_page(&mut self, cols: u16) {
        self.paging = false;
        if self.screen_changes.is_empty() {
            return;
        }
        let (row, offset) = self.positions[self.printed - 1];
        let mut tail = Vec::new();
        if offset != 0 {
            let line = &self.raw_lines[row];
            let end = self
                .completion_candidates
                .as_ref()
                .and_then(|rows| rows.get(&row))
                .and_then(|candidates| {
                    candidates
                        .iter()
                        .find(|c| c.start < offset && offset < c.end)
                })
                .map_or(offset, |candidate| candidate.end);
            if end < line.len() {
                let (lines, positions) = Self::wrap_from(
                    std::slice::from_ref(line),
                    (0, end),
                    cols,
                    self.ambiwidth,
                    false,
                );
                self.positions.truncate(self.shown);
                self.positions.extend(
                    positions
                        .into_iter()
                        .map(|(index, byte)| (row + index, byte)),
                );
                tail = lines;
            }
        }
        self.lines.truncate(self.shown);
        self.lines.extend(tail.iter().cloned());
        self.shown = self.lines.len();
        self.printed = self.shown;
        self.positions.truncate(self.shown);
        self.record_screen_change(HistoryScreenChange::Forward {
            lines: tail,
            highlights: HistoryHighlights::default(),
            replayed: 0,
            positioned: Vec::new(),
            prompt: "",
        });
    }
    fn completion_scrollback_chunks(&self, physical: usize) -> Option<Vec<(usize, String)>> {
        if physical == 0
            && let Some(report) = &self.completion_read_report
        {
            let name = if report.command_end.is_some() {
                report.name.clone()
            } else {
                report.name.trim_end_matches(' ').to_owned()
            };
            return Some(
                report
                    .command_end
                    .iter()
                    .cloned()
                    .chain([(0, name), (0, self.lines[0].clone())])
                    .collect(),
            );
        }
        let candidates = self.completion_candidates.as_ref()?;
        let (row, start) = physical
            .checked_sub(1)
            .map_or((0, 0), |prev| self.positions[prev]);
        let spans = candidates.get(&row)?;
        let (next_row, next_offset) = self.positions[physical];
        let line = &self.raw_lines[row];
        let end = if next_row == row {
            next_offset
        } else {
            line.len()
        };
        let mut chunks = Vec::new();
        let mut offset = start;
        let mut col = 0;
        for span in spans {
            while offset < span.start.min(end) {
                chunks.push((col, " ".to_owned()));
                col += 1;
                offset += 1;
            }
            let limit = span.end.min(end);
            if offset < limit {
                let text = &line[offset..limit];
                chunks.push((col, text.to_owned()));
                col += self.ambiwidth.width(text);
                offset = limit;
            }
        }
        Some(chunks)
    }
    fn reveal_completion_preceding_output(&mut self) -> bool {
        let Some(prefix) = self.completion_preceding_output.take() else {
            return false;
        };
        let rows = prefix.lines.len();
        if rows != 0 {
            let candidates = self
                .completion_candidates
                .as_mut()
                .expect("completion listing");
            *candidates = std::mem::take(candidates)
                .into_iter()
                .map(|(row, spans)| (row + rows, spans))
                .collect();
            self.lines.splice(..0, prefix.lines.iter().cloned());
            self.raw_lines.splice(..0, prefix.lines.iter().cloned());
            self.completion_read_report = prefix.file_read_report.clone();
            for (row, _) in &mut self.positions {
                *row += rows;
            }
            self.positions.splice(..0, (1..=rows).map(|row| (row, 0)));
            self.shown += rows;
            self.printed += rows;
            self.page_end = self.page_end.saturating_add(rows);
        }
        true
    }
    fn prepare_listing_scrollback(&mut self, page: usize) -> bool {
        if !self
            .message_lines
            .as_deref()
            .and_then(|lines| lines.first())
            .is_some_and(crate::MessageLine::is_listing_echo)
        {
            return true;
        }
        // The physical newline after a completely full row draws an empty
        // row, but has no text chunk to replay from the message history.
        let gaps: Vec<_> = (1..self.printed)
            .filter(|&row| {
                let (raw, offset) = self.positions[row - 1];
                offset != 0
                    && offset == self.raw_lines[raw].len()
                    && self.positions[row] == (raw + 1, 0)
            })
            .collect();
        if self.shown - gaps.partition_point(|&row| row < self.shown) <= page {
            return false;
        }
        for row in gaps.into_iter().rev() {
            self.listing_rows_before_overlay
                .remove(&self.positions[row]);
            self.positions.remove(row - 1);
            self.lines.remove(row);
            self.printed -= 1;
            self.shown -= usize::from(row < self.shown);
            self.page_end -= usize::from(row < self.page_end);
        }
        true
    }
    fn navigate_page(&mut self, key: Key, rows: u16) -> bool {
        let page = usize::from(rows.saturating_sub(1)).max(1);
        if self.positioned_replay.is_some() && self.navigate_positioned(key, rows, page) {
            return true;
        }
        if let Some(count) = more_back(key, rows, self.more()).filter(|_| self.paging) {
            let revealed = self.shown.saturating_sub(count) <= page
                && self.reveal_completion_preceding_output();
            let before = self.shown;
            let first_page = page + usize::from(self.completion_preceding_output.is_some());
            if before <= page || self.prepare_listing_scrollback(page) {
                self.page_end = self
                    .shown
                    .saturating_sub(count)
                    .max(first_page)
                    .min(self.shown);
                self.shown = self.lines.len().min(self.page_end);
            }
            if revealed || !self.is_completion_listing() || self.tracks_screen_changes() {
                let first = self.shown.saturating_sub(page);
                let moved = before != self.shown;
                if moved
                    && first == 0
                    && let Some(fragment) = self
                        .message_lines
                        .as_deref()
                        .and_then(|lines| lines.first())
                        .and_then(crate::MessageLine::scrollback)
                    && let Some(line) = self.lines.first_mut()
                {
                    line.clear();
                    line.push_str(fragment);
                }
                if moved && !self.listing_rows_before_overlay.is_empty() {
                    let end = if count == 1 { first + 1 } else { self.shown };
                    for row in first..end {
                        if let Some(line) = self
                            .listing_rows_before_overlay
                            .remove(&self.positions[row])
                        {
                            self.lines[row] = line;
                        }
                    }
                }
                let change = HistoryScreenChange::Backward {
                    lines: self.lines[first..self.shown].to_vec(),
                    highlights: self.screen_highlights(first..self.shown),
                    chunks: (first..if count == 1 { first + 1 } else { self.shown })
                        .filter_map(|physical| {
                            self.completion_scrollback_chunks(physical)
                                .map(|chunks| (physical - first, chunks))
                        })
                        .collect(),
                    positioned: Vec::new(),
                    insert: count == 1,
                    moved,
                };
                if revealed {
                    self.screen_changes.push(change);
                } else {
                    self.record_screen_change(change);
                }
            }
            return true;
        }
        if !self.more() {
            return false;
        }
        let Some(count) = more_advance(key, rows) else {
            return false;
        };
        let first = self.shown;
        self.page_end = self.shown.saturating_add(count);
        self.shown = self.lines.len().min(self.page_end);
        let replayed = self.printed.min(self.shown).saturating_sub(first);
        self.printed = self.printed.max(self.shown);
        if !self.is_completion_listing() || !self.screen_changes.is_empty() {
            self.record_screen_change(HistoryScreenChange::Forward {
                lines: self.lines[first..self.shown].to_vec(),
                highlights: self.screen_highlights(first..self.shown),
                replayed,
                positioned: Vec::new(),
                prompt: self.prompt(),
            });
        }
        true
    }

    fn prepare_positioned_replay(&mut self, command: Option<&str>, cols: u16, rows: u16) {
        let upper_rows = self
            .command_line_scroll
            .min(usize::from(rows.saturating_sub(1)));
        if upper_rows == 0 || !self.more() {
            return;
        }
        let Some(messages) = &self.message_lines else {
            return;
        };
        if !messages
            .iter()
            .any(|line| !line.terminal_breaks().is_empty())
        {
            return;
        }
        let breaks = messages
            .iter()
            .flat_map(|line| {
                let parts = line.display().split('\n').count();
                let offsets = if parts == 1 {
                    line.terminal_breaks()
                } else {
                    &[]
                };
                std::iter::repeat_n(offsets, parts)
            })
            .collect::<Vec<_>>();
        let mut ends = Vec::new();
        let command = command.map(|fragment| {
            if self.ambiwidth.width(fragment) == usize::from(cols) {
                ends.push(0);
            }
            let text = fragment.trim_start_matches(' ');
            HistoryReplayChunk {
                column: (fragment.len() - text.len()) as u16,
                text: text.to_owned(),
                highlights: Vec::new(),
            }
        });
        for row in 0..self.shown {
            let (index, end) = self.positions[row];
            let previous_index = row.checked_sub(1).map_or(0, |prev| self.positions[prev].0);
            let joins_next = row < upper_rows
                && row + 1 < self.shown
                && index == previous_index
                && self
                    .raw_lines
                    .get(index)
                    .is_some_and(|line| end < line.len())
                && breaks
                    .get(index)
                    .is_some_and(|breaks| breaks.contains(&end))
                && self.ambiwidth.width(&self.lines[row]) == usize::from(cols);
            if !joins_next {
                ends.push(row + 1);
            }
        }
        self.positioned_replay = Some(PositionedReplay {
            command,
            ends,
            initial: self.shown,
        });
    }

    fn replay_rows(
        &self,
        replay: &PositionedReplay,
        rows: std::ops::Range<usize>,
    ) -> Vec<Vec<HistoryReplayChunk>> {
        rows.map(|index| {
            let first = replay.after_rows(index);
            let last = replay.after_rows(index + 1);
            let command = replay.command.as_ref().filter(|_| index == 0);
            command
                .into_iter()
                .cloned()
                .chain((first..last).map(|row| HistoryReplayChunk {
                    column: 0,
                    text: self.lines[row].clone(),
                    highlights: self.highlights_on_line(row),
                }))
                .collect()
        })
        .collect()
    }

    fn navigate_positioned(&mut self, key: Key, rows: u16, page: usize) -> bool {
        let replay = self.positioned_replay.as_ref().expect("positioned history");
        let before = replay.row_count(self.shown);
        if let Some(count) = more_back(key, rows, self.more()).filter(|_| self.paging) {
            let end = before.saturating_sub(count).max(page).min(before);
            let moved = end != before;
            let insert = count == 1;
            let positioned = if moved {
                let first = end.saturating_sub(page);
                self.replay_rows(replay, first..if insert { first + 1 } else { end })
            } else {
                Vec::new()
            };
            self.shown = replay.after_rows(end);
            self.page_end = self.shown;
            self.screen_changes.push(HistoryScreenChange::Backward {
                lines: Vec::new(),
                highlights: HistoryHighlights::new(),
                chunks: BTreeMap::new(),
                positioned,
                insert,
                moved,
            });
            return true;
        }
        if !self.more() {
            return false;
        }
        let Some(count) = more_advance(key, rows) else {
            return false;
        };
        let replay_end = before
            .saturating_add(count)
            .min(replay.row_count(self.printed));
        let positioned = self.replay_rows(replay, before..replay_end);
        let first = replay.after_rows(replay_end);
        self.page_end = first.saturating_add(count - positioned.len());
        self.shown = self.page_end.min(self.lines.len());
        self.printed = self.printed.max(self.shown);
        self.screen_changes.push(HistoryScreenChange::Forward {
            lines: self.lines[first..self.shown].to_vec(),
            highlights: self.screen_highlights(first..self.shown),
            replayed: 0,
            positioned,
            prompt: self.prompt(),
        });
        true
    }

    pub fn screen_changes(&self) -> &[HistoryScreenChange] {
        &self.screen_changes
    }
    pub(super) fn wrap(lines: &[String], columns: u16, ambiwidth: crate::Ambiwidth) -> Vec<String> {
        Self::wrap_from(lines, (0, 0), columns, ambiwidth, false).0
    }
    pub(super) fn wrap_from(
        lines: &[String],
        start: (usize, usize),
        columns: u16,
        ambiwidth: crate::Ambiwidth,
        print_newlines: bool,
    ) -> (Vec<String>, Vec<(usize, usize)>) {
        Self::wrap_lines(
            lines,
            &PrintControls::new(),
            start,
            columns,
            ambiwidth,
            print_newlines,
        )
    }
    fn wrap_lines(
        lines: &[String],
        controls: &PrintControls,
        start: (usize, usize),
        columns: u16,
        ambiwidth: crate::Ambiwidth,
        print_newlines: bool,
    ) -> (Vec<String>, Vec<(usize, usize)>) {
        let limit = usize::from(columns).max(1);
        let mut output = Vec::new();
        let mut positions = Vec::new();
        for (index, line) in lines.iter().enumerate().skip(start.0) {
            let offset = if index == start.0 { start.1 } else { 0 };
            if let Some((mut rows, mut offsets)) = controls.get(&index).and_then(|controls| {
                crate::print_screen::wrap_print_controls(line, controls, offset, columns, ambiwidth)
            }) {
                if !print_newlines && offsets.last() == Some(&line.len()) {
                    rows.pop();
                    offsets.pop();
                }
                output.extend(rows);
                positions.extend(offsets.into_iter().map(|offset| (index, offset)));
                positions.push((index + 1, 0));
                continue;
            }
            let mut row = String::new();
            let mut width = 0;
            for (byte, glyph) in line[offset..].grapheme_indices(true) {
                let c1 = matches!(glyph.chars().next(), Some('\u{80}'..='\u{9f}'));
                let glyph = if c1 { "  " } else { glyph };
                let glyph_width = ambiwidth.width(glyph);
                if width + glyph_width > limit && !row.is_empty() {
                    if glyph_width > 1 && width < limit {
                        row.push('>');
                    }
                    output.push(std::mem::take(&mut row));
                    positions.push((index, offset + byte));
                    width = 0;
                }
                if glyph_width > limit {
                    row.push('>');
                    width += 1;
                } else {
                    row.push_str(glyph);
                    width += glyph_width;
                }
            }
            output.push(row);
            if print_newlines && width == limit {
                positions.push((index, line.len()));
                output.push(String::new());
            }
            positions.push((index + 1, 0));
        }
        (output, positions)
    }
    fn rewrap(&mut self, columns: u16) {
        let (lines, positions) = Self::wrap_lines(
            &self.raw_lines,
            &self.print_controls,
            (0, 0),
            columns,
            self.ambiwidth,
            self.print_newlines,
        );
        self.lines = lines;
        self.positions = positions;
        self.listing_rows_before_overlay.clear();
        self.shown = self.lines.len().min(self.page_end);
        self.printed = self.shown;
        self.screen_changes.clear();
        self.positioned_replay = None;
    }
    fn record_screen_change(&mut self, change: HistoryScreenChange) {
        if self.tracks_screen_changes() {
            self.screen_changes.push(change);
        }
    }
    fn tracks_screen_changes(&self) -> bool {
        self.track_screen_changes || !self.screen_changes.is_empty()
    }
    fn new(
        lines: Vec<String>,
        columns: u16,
        rows: u16,
        background: HistoryBackground,
        ambiwidth: crate::Ambiwidth,
        paging: bool,
    ) -> Self {
        let page_end = if paging {
            usize::from(rows.saturating_sub(1)).max(1)
        } else {
            usize::MAX
        };
        let (wrapped, positions) = Self::wrap_from(&lines, (0, 0), columns, ambiwidth, false);
        let shown = wrapped.len().min(page_end);
        Self {
            display_identity: Rc::new(()),
            starts_on_blank_screen: false,
            ends_on_blank_screen: false,
            opening_file_report: false,
            kept_message: None,
            kept_text_message: None,
            retain_file_report_on_ack: false,
            file_report_search: None,
            reuse_read_screen: false,
            restore_edited_body: None,
            command_line_scroll: 0,
            background,
            pre_read_metrics: None,
            raw_lines: lines,
            print_controls: PrintControls::new(),
            raw_highlights: HistoryHighlights::new(),
            logical_lines: None,
            message_lines: None,
            listing_rows_before_overlay: BTreeMap::new(),
            message_echo: None,
            retains_visible_body: false,
            positions,
            printed: shown,
            print_newlines: false,
            print_cursor: None,
            undolist: false,
            continuing_ex_output: false,
            screen_changes: Vec::new(),
            track_screen_changes: false,
            positioned_replay: None,
            lines: wrapped,
            shown,
            page_end,
            paging,
            help: false,
            interrupted: false,
            streaming: false,
            completion_candidates: None,
            completion_preview: None,
            completion_list_continuation: CompletionListContinuation::None,
            completion_preceding_output: None,
            completion_read_report: None,
            completion_input: None,
            ambiwidth,
        }
    }
    fn append(&mut self, lines: Vec<String>, columns: u16) {
        if let Some(mut messages) = self.message_lines.take() {
            messages.extend(lines.into_iter().map(Into::into));
            self.replace_message_lines(messages, columns, true);
        } else {
            let mut raw = self.raw_lines.clone();
            raw.extend(lines);
            self.replace_raw(raw, PrintControls::new(), HistoryHighlights::new(), columns);
        }
    }
    fn replace_message_lines(&mut self, lines: Vec<crate::MessageLine>, columns: u16, split: bool) {
        let display = lines
            .iter()
            .map(|line| line.display().to_owned())
            .collect::<Vec<_>>();
        let raw = if split {
            Self::prepare_lines(&display, true)
        } else {
            display
        };
        self.replace_raw(
            raw,
            Self::print_controls(&lines, split),
            Self::raw_highlights(&lines, split),
            columns,
        );
        self.keep_message_lines(lines);
    }
    fn replace_raw(
        &mut self,
        raw: Vec<String>,
        controls: PrintControls,
        highlights: HistoryHighlights,
        columns: u16,
    ) {
        self.logical_lines = None;
        self.message_lines = None;
        self.positioned_replay = None;
        if !self.tracks_screen_changes() {
            self.display_identity = Rc::new(());
            self.raw_lines = raw;
            self.print_controls = controls;
            self.raw_highlights = highlights;
            self.rewrap(columns);
            return;
        }
        let common = self
            .raw_lines
            .iter()
            .zip(&raw)
            .enumerate()
            .take_while(|(index, (a, b))| {
                a == b
                    && self.print_controls.get(index) == controls.get(index)
                    && self.raw_highlights.get(index) == highlights.get(index)
            })
            .count();
        let first = (0..self.printed)
            .find(|&n| {
                let start = if n == 0 {
                    (0, 0)
                } else {
                    self.positions[n - 1]
                };
                start.0 >= common
            })
            .unwrap_or(self.printed);
        let start = if first == 0 {
            (0, 0)
        } else {
            self.positions[first - 1]
        };
        let before = self.shown;
        self.raw_lines = raw;
        self.print_controls = controls;
        self.raw_highlights = highlights;
        self.lines.truncate(first);
        self.positions.truncate(first);
        let (lines, positions) = Self::wrap_lines(
            &self.raw_lines,
            &self.print_controls,
            start,
            columns,
            self.ambiwidth,
            self.print_newlines,
        );
        self.lines.extend(lines);
        self.positions.extend(positions);
        self.shown = self.lines.len().min(self.page_end);
        self.printed = self.shown;
        if first < before {
            self.screen_changes.push(HistoryScreenChange::Replace {
                rows_back: before - first,
                lines: self.lines[first..before.min(self.shown)].to_vec(),
                highlights: self.screen_highlights(first..before.min(self.shown)),
            });
        }
        if self.shown > before {
            self.screen_changes.push(HistoryScreenChange::Forward {
                lines: self.lines[before..self.shown].to_vec(),
                highlights: self.screen_highlights(before..self.shown),
                replayed: 0,
                positioned: Vec::new(),
                prompt: self.prompt(),
            });
        } else {
            self.screen_changes.push(HistoryScreenChange::Prompt {
                text: self.prompt(),
                clear: true,
            });
        }
    }
    pub(super) fn for_read_messages(
        preview: &crate::readonly_warning::ReadonlyPreview,
        messages: &[crate::MessageLine],
        columns: u16,
        rows: u16,
        ambiwidth: crate::Ambiwidth,
        number_width: Option<u16>,
        paging: bool,
    ) -> Self {
        let background = HistoryBackground {
            buffer: Buffer::from_snapshot(preview.buffer.snapshot()),
            number_width,
            tabstop: preview.tabstop,
            cursor: preview.cursor,
            viewport: preview.viewport,
        };
        let lines: Vec<crate::MessageLine> = preview
            .command
            .iter()
            .cloned()
            .map(Into::into)
            .chain(messages.iter().cloned())
            .collect();
        let display = lines.iter().map(|line| line.display().to_owned()).collect();
        let mut output = Self::new(display, columns, rows, background, ambiwidth, paging);
        output.install_message_lines(lines, columns, false);
        output.reuse_read_screen = true;
        output.streaming = true;
        output
    }
    pub(super) fn for_global_prints(
        preview: &crate::readonly_warning::ReadonlyPreview,
        messages: &[crate::MessageLine],
        columns: u16,
        rows: u16,
        ambiwidth: crate::Ambiwidth,
        number_width: Option<u16>,
        paging: bool,
    ) -> Self {
        let mut output = Self::for_read_messages(
            preview,
            messages,
            columns,
            rows,
            ambiwidth,
            number_width,
            paging,
        );
        output.reuse_read_screen = false;
        output.print_newlines = true;
        output.print_cursor = Some(preview.cursor);
        output.rewrap(columns);
        output
    }
    pub(super) fn update_read_messages(
        &mut self,
        command: Option<&str>,
        messages: &[crate::MessageLine],
        columns: u16,
        complete: bool,
    ) {
        let lines: Vec<crate::MessageLine> = command
            .into_iter()
            .map(|text| text.to_owned().into())
            .chain(messages.iter().cloned())
            .collect();
        self.streaming = !complete;
        self.replace_message_lines(lines, columns, false);
    }
    pub(super) fn set_paging_enabled(&mut self, paging: bool, columns: u16, rows: u16) {
        if self.paging == paging {
            return;
        }
        self.paging = paging;
        self.page_end = if paging {
            self.shown.max(usize::from(rows.saturating_sub(1)).max(1))
        } else {
            usize::MAX
        };
        let messages = self.message_lines.clone();
        self.replace_raw(
            self.raw_lines.clone(),
            self.print_controls.clone(),
            self.raw_highlights.clone(),
            columns,
        );
        if let Some(messages) = messages {
            self.keep_message_lines(messages);
        }
    }
    pub(super) fn set_ambiwidth(&mut self, width: crate::Ambiwidth, columns: u16, rows: u16) {
        self.display_identity = Rc::new(());
        self.ambiwidth = width;
        self.resize(columns, rows);
    }
    pub(super) fn resize(&mut self, columns: u16, rows: u16) {
        if self.more() {
            let position = self
                .printed
                .checked_sub(1)
                .map_or((0, 0), |n| self.positions[n]);
            self.lines.truncate(self.printed);
            self.positions.truncate(self.printed);
            let (lines, positions) = Self::wrap_lines(
                &self.raw_lines,
                &self.print_controls,
                position,
                columns,
                self.ambiwidth,
                self.print_newlines,
            );
            self.lines.extend(lines);
            self.positions.extend(positions);
            self.help = true;
            self.screen_changes.push(HistoryScreenChange::Resize {
                cols: columns,
                rows,
                more: true,
            });
        } else if self.tracks_screen_changes() {
            self.screen_changes.push(HistoryScreenChange::Resize {
                cols: columns,
                rows,
                more: false,
            });
        } else {
            self.rewrap(columns);
            self.page_end = if self.paging {
                self.lines.len()
            } else {
                usize::MAX
            };
            self.shown = self.lines.len();
            self.printed = self.shown;
        }
    }
}
pub(super) struct PendingHistoryOutput {
    request: RequestId,
    branches: Vec<UndoBranch>,
    preceding_messages: Vec<crate::MessageLine>,
    continuation: rv_core::ByteText,
    input: Option<QueuedKey>,
    silent: bool,
    previous_command: Option<rv_core::ByteText>,
    background: HistoryBackground,
}
pub(super) struct HistoryContinuation {
    command: rv_core::ByteText,
    input: Option<QueuedKey>,
    silent: bool,
    previous_command: Option<rv_core::ByteText>,
}
impl Editor {
    /// Record pager operations for a terminal that renders messages incrementally.
    pub fn track_history_screen_changes(&mut self) {
        if let Some(output) = self.history_output.as_mut() {
            output.track_screen_changes = true;
            if output.positioned_replay.is_none() && output.screen_changes().is_empty() {
                output.prepare_positioned_replay(
                    self.ex_scrollback_fragment.as_deref(),
                    self.cols,
                    self.rows,
                );
            }
        }
    }

    /// Record backtracking when the terminal paints the completion pager directly.
    pub fn track_completion_page_changes(&mut self) {
        if let Some(output) = self.command_completion_output.as_mut() {
            output.track_screen_changes = true;
        }
    }

    pub(super) fn show_scrolled_search_output(&mut self, lines: Vec<crate::MessageLine>) {
        let display = lines
            .iter()
            .map(|line| line.display().to_owned())
            .collect::<Vec<_>>();
        self.show_wrapped_search_output(
            HistoryOutput::prepare_lines(&display, true),
            HistoryBackground::capture(self),
            false,
        );
        if let Some(output) = &mut self.history_output {
            output.install_message_lines(lines, self.cols, true);
        }
    }

    pub(super) fn show_wrapped_search_output(
        &mut self,
        lines: Vec<String>,
        background: HistoryBackground,
        restore_edited_body: bool,
    ) {
        self.command_line_echo = None;
        self.message = None;
        let mut output = HistoryOutput::new(
            lines,
            self.cols,
            self.rows,
            background,
            self.ambiwidth(),
            self.message_paging_enabled(),
        );
        output.restore_edited_body =
            restore_edited_body.then_some(EditedBodyRestore::WrappedSearch);
        self.history_output = Some(output);
    }
    /// Start a resumed Ex command with the output it already produced.
    pub fn take_ex_output_messages(&mut self) -> Vec<crate::MessageLine> {
        let Some(output) = self.history_output.as_mut() else {
            return Vec::new();
        };
        if !std::mem::take(&mut output.continuing_ex_output) && !output.retains_visible_body() {
            return Vec::new();
        }
        if output.ends_on_blank_screen {
            self.quickfix.blank_output_carry = true;
        }
        output.message_lines().map_or_else(
            || output.raw_lines().iter().cloned().map(Into::into).collect(),
            |lines| lines.to_vec(),
        )
    }
    pub(super) fn replace_last_page_message(&mut self, report: crate::MessageLine, resume: bool) {
        let Some(output) = self.history_output.as_mut() else {
            return;
        };
        let Some(mut messages) = output.message_lines.take() else {
            return;
        };
        if let Some(last) = messages.last_mut() {
            *last = report;
        }
        output.replace_message_lines(messages, self.cols, true);
        output.reuse_read_screen = true;
        output.continuing_ex_output = resume;
    }
    pub fn defer_paged_ex(&mut self, command: &str) -> bool {
        self.defer_paged_ex_text(&command.into())
    }
    pub fn defer_paged_ex_text(&mut self, command: &rv_core::ByteText) -> bool {
        self.activate_text_cursor_lines();
        if !self
            .history_output
            .as_ref()
            .is_some_and(|output| output.more())
        {
            return false;
        }
        if !command.is_empty() {
            self.pending_history_continuation = Some(HistoryContinuation {
                command: command.into(),
                input: self.current_input,
                silent: self.input_silent,
                previous_command: self.last_command.clone(),
            });
        }
        true
    }
    pub(super) fn activate_text_cursor_lines(&mut self) {
        let has_ex_output = self
            .history_output
            .as_ref()
            .zip(
                self.text_cursor_message
                    .as_ref()
                    .and_then(|message| message.lines.as_deref()),
            )
            .is_some_and(|(output, lines)| output.has_ex_output_prefix(lines));
        if (self.current_input.is_none() && !has_ex_output)
            || self.command_line.is_some()
            || !self.text_cursor_message_visible()
        {
            return;
        }
        let footer_columns = self.message_footer_columns();
        let limit_option_report =
            footer_columns != self.cols && self.option_report_clears_on_redraw();
        let Some(lines) = self
            .text_cursor_message
            .as_mut()
            .filter(|message| message.keep_cursor)
            .and_then(|message| message.lines.take())
        else {
            return;
        };
        let display = lines
            .iter()
            .map(|line| line.display().to_owned())
            .collect::<Vec<_>>();
        if lines.len() == 1
            && (!limit_option_report || lines[0].fits_footer(footer_columns, self.ambiwidth()))
            && lines[0]
                .wrap_print(self.cols, self.ambiwidth())
                .map_or_else(
                    || {
                        HistoryOutput::wrap_from(
                            &display,
                            (0, 0),
                            self.cols,
                            self.ambiwidth(),
                            true,
                        )
                        .0
                        .len()
                            == 1
                    },
                    |(rows, _)| rows.len() == 1,
                )
        {
            return;
        }
        if let Some(output) = self
            .history_output
            .as_mut()
            .filter(|o| o.retains_visible_body() || o.has_ex_output_prefix(&lines))
        {
            output.replace_message_lines(lines, self.cols, true);
            self.message = None;
            self.command_line_echo = None;
            return;
        }
        self.show_output_with_newlines(display, true, true);
        if let Some(output) = self.history_output.as_mut() {
            output.install_message_lines(lines, self.cols, true);
            output.retains_visible_body = true;
        }
    }
    /// 初期画面の描画前に出た情報を、空の画面上で確認する。
    pub fn show_startup_output(&mut self, lines: Vec<String>, kept_message: Option<String>) {
        self.show_output(lines);
        if let Some(output) = self.history_output.as_mut() {
            output.starts_on_blank_screen = true;
            output.kept_message = kept_message;
        }
    }
    pub fn show_message_lines_output(&mut self, lines: Vec<crate::MessageLine>) {
        self.show_output(lines.iter().map(|line| line.display().to_owned()).collect());
        if let Some(output) = self.history_output.as_mut() {
            output.install_message_lines(lines, self.cols, true);
        }
    }
    pub(super) fn show_message_output_lines(&mut self, lines: Vec<crate::MessageLine>) {
        let echo = lines
            .first()
            .filter(|line| {
                line.display()
                    .chars()
                    .any(|c| matches!(c, '\u{80}'..='\u{9f}'))
            })
            .and_then(|_| {
                self.command_line_echo
                    .as_ref()
                    .map(|echo| echo.cells.clone())
            });
        self.show_output_with_newlines(
            lines.iter().map(|line| line.display().to_owned()).collect(),
            true,
            true,
        );
        if let Some(output) = self.history_output.as_mut() {
            output.install_message_lines(lines, self.cols, true);
            output.message_echo = echo;
        }
    }
    pub fn startup_message_rows(&self, message: &rv_core::ByteText) -> Vec<String> {
        let line = crate::format_native_message(&message.to_bytes(), false);
        HistoryOutput::wrap(&[line.display().to_owned()], self.cols, self.ambiwidth())
    }
    pub fn show_startup_message_lines_output(
        &mut self,
        lines: Vec<crate::MessageLine>,
        kept_message: Option<rv_core::ByteText>,
    ) {
        self.show_message_lines_output(lines);
        if let Some(output) = self.history_output.as_mut() {
            output.starts_on_blank_screen = true;
            output.kept_text_message = kept_message;
        }
    }
    pub fn scroll_startup_output_to_end(&mut self) {
        if let Some(output) = &mut self.history_output {
            output.paging = false;
            output.page_end = usize::MAX;
            output.shown = output.lines.len();
            output.printed = output.shown;
        }
    }
    pub fn show_output(&mut self, lines: Vec<String>) {
        self.show_output_with_newlines(lines, false, false);
    }
    /// Message lines keep the newline after filling the terminal width.
    pub fn show_message_output(&mut self, lines: Vec<String>) {
        let echo = self
            .command_line_echo
            .as_ref()
            .map(|echo| echo.cells.clone());
        self.show_output_with_newlines(lines, true, true);
        if let Some(output) = self.history_output.as_mut() {
            output.message_echo = echo;
        }
    }
    pub(super) fn show_print_output(
        &mut self,
        lines: Vec<crate::MessageLine>,
        cursor: (usize, usize),
        appending: bool,
    ) {
        let display = lines
            .iter()
            .map(|line| line.display().to_owned())
            .collect::<Vec<_>>();
        if let Some(output) = self
            .history_output
            .as_mut()
            .filter(|o| appending && (o.retains_visible_body() || o.has_ex_output_prefix(&lines)))
        {
            output.print_cursor.get_or_insert(cursor);
            output.replace_message_lines(lines, self.cols, true);
            self.command_line_echo = None;
            self.message = None;
            return;
        }
        self.show_output_with_newlines(display, true, true);
        if let Some(output) = self.history_output.as_mut() {
            output.install_message_lines(lines, self.cols, true);
            output.print_cursor = Some(cursor);
        }
    }

    pub fn use_ex_line_edit_background(&mut self, background: HistoryBackground) {
        if let Some(output) = self.history_output.as_mut() {
            output.use_background(background);
            output.restore_edited_body = Some(EditedBodyRestore::Ex);
        }
    }

    pub(super) fn use_global_error_background(
        &mut self,
        background: crate::readonly_warning::ReadonlyPreview,
    ) {
        self.use_ex_line_edit_background(HistoryBackground {
            buffer: background.buffer,
            number_width: self.minimum_number_width(),
            tabstop: self.tabstop(),
            cursor: background.cursor,
            viewport: background.viewport,
        });
    }

    fn show_output_with_newlines(&mut self, lines: Vec<String>, print: bool, preserve_c1: bool) {
        let lines = HistoryOutput::prepare_lines(&lines, preserve_c1);
        if lines.is_empty() {
            return;
        }
        self.command_line_echo = None;
        self.message = None;
        self.history_output = Some(HistoryOutput::new(
            lines,
            self.cols,
            self.rows,
            HistoryBackground::capture(self),
            self.ambiwidth(),
            self.message_paging_enabled(),
        ));
        if std::mem::take(&mut self.quickfix.blank_output_carry) {
            // The output continues one shown on the cleared screen after
            // :make (see `settle_quickfix_jump()`).
            self.history_output.as_mut().unwrap().ends_on_blank_screen = true;
        }
        if print {
            let output = self.history_output.as_mut().unwrap();
            output.print_newlines = true;
            output.rewrap(self.cols);
        }
    }

    pub(super) fn cancel_history_command(&mut self) {
        if let Some(pending) = self.pending_history_output.take()
            && !pending.continuation.is_empty()
        {
            self.last_command = pending.previous_command;
        }
        if let Some(pending) = self.pending_history_continuation.take() {
            self.last_command = pending.previous_command;
        }
    }
    fn resume_history_continuation(&mut self) -> Vec<Effect> {
        let Some(pending) = self.pending_history_continuation.take() else {
            return Vec::new();
        };
        self.current_input = pending.input;
        self.input_silent = pending.silent;
        if let Some(output) = self.history_output.as_mut() {
            output.continuing_ex_output = output.print_cursor.is_some() || output.undolist;
        }
        let effects = self.execute_ex_text(&pending.command);
        if let Some(output) = self.history_output.as_mut() {
            output.continuing_ex_output = false;
        }
        if self.preserve_ex_command_register {
            self.last_command = pending.previous_command;
        }
        effects
    }
    pub(super) fn normal_history_input(&self, input: QueuedKey) -> bool {
        !self.normal_frames.is_empty()
            && input.source != KeySource::Typed
            && self
                .history_output
                .as_ref()
                .is_some_and(|output| !output.more())
    }
    pub(super) fn clear_history_output(&mut self) {
        if let Some(output) = self.history_output.take() {
            self.prepare_history_restore(&output, false);
        }
    }
    fn prepare_history_restore(&mut self, output: &HistoryOutput, before_input: bool) {
        self.history_restore = Some(HistoryRestore {
            viewport: output.background.viewport,
            pre_read_screen: output
                .pre_read_metrics
                .filter(|_| output.screen_changes.is_empty())
                .map(|metrics| (output.background.buffer.snapshot(), metrics)),
            before_input,
        });
    }
    /// Prepare the body viewport before delivering the queued continuation.
    pub fn history_restore_needs_preparation(&self) -> bool {
        self.history_restore
            .as_ref()
            .is_some_and(|restore| restore.before_input)
    }
    pub fn take_history_restore_viewport(&mut self) -> Option<(usize, usize)> {
        self.take_history_restore().map(|restore| restore.viewport)
    }
    pub fn take_history_restore(&mut self) -> Option<HistoryRestore> {
        self.history_restore.take()
    }
    pub fn presentation_cursor(&self) -> (usize, usize) {
        if let Some(preview) = self.readonly_message_preview.as_ref() {
            return preview.cursor;
        }
        self.history_output.as_ref().map_or_else(
            || self.cursor(),
            |output| {
                output
                    .cursor_before_print()
                    .unwrap_or(output.background.cursor)
            },
        )
    }
    pub fn presentation_viewport(&self) -> (usize, usize) {
        if let Some(preview) = self.readonly_message_preview.as_ref() {
            return preview.viewport;
        }
        self.history_output.as_ref().map_or_else(
            || {
                let window = self.window(self.active_window_id()).expect("active window");
                (window.topline(), window.top_screen_row())
            },
            |output| output.background.viewport,
        )
    }
    pub(super) fn show_completion_diagnostic(&mut self, message: String) {
        self.show_completion_diagnostics(vec![message]);
    }
    /// A completion diagnostic is displayed over or immediately above the command line.
    pub fn has_completion_input_diagnostic(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| {
                matches!(
                    output.completion_input,
                    Some(CompletionInputOutput::Overlay | CompletionInputOutput::History)
                )
            })
    }
    pub(super) fn finish_redrawn_completion_diagnostic(&mut self) {
        if self.command_line.is_some() {
            return;
        }
        let Some(output) = self.command_completion_output.as_mut() else {
            return;
        };
        match output.completion_input {
            Some(CompletionInputOutput::History) => {
                output.completion_input = Some(CompletionInputOutput::Continuation);
                self.finish_completion_acknowledgement(false);
            }
            Some(CompletionInputOutput::Overlay) if self.history_output.is_none() => {
                self.command_completion_output = None;
            }
            _ => {}
        }
    }
    pub(super) fn completion_input_overlay(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| output.completion_input == Some(CompletionInputOutput::Overlay))
    }
    pub(super) fn preserve_completion_input_overlay(&mut self) {
        if self.completion_input_overlay() {
            self.scroll_completion_input(CompletionInputOutput::History);
        }
    }
    pub(super) fn cancel_completion_input(&mut self) {
        if self.completion_input_overlay() {
            self.scroll_completion_input(CompletionInputOutput::Cancelled);
            return;
        }
        let rows = self.command_line_display_rows();
        if let Some(output) = self.command_completion_output.as_mut() {
            if output.is_completion_listing() && !output.more() {
                output.command_line_scroll = output.shown + rows.saturating_sub(1);
                output.completion_input = Some(CompletionInputOutput::ListingDismissed);
            } else if output.completion_input == Some(CompletionInputOutput::History) {
                output.command_line_scroll = output.shown + rows.saturating_sub(1);
                output.completion_input = Some(CompletionInputOutput::Cancelled);
            }
        }
    }
    pub(super) fn completion_listing_dismissed(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| {
                output.completion_input == Some(CompletionInputOutput::ListingDismissed)
            })
    }
    pub fn take_dismissed_completion_listing(&mut self) -> Option<HistoryOutput> {
        self.completion_listing_dismissed()
            .then(|| self.command_completion_output.take())
            .flatten()
    }
    pub fn completion_cancellation_pending(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| output.completion_input == Some(CompletionInputOutput::Cancelled))
    }
    pub fn finish_completion_cancellation(&mut self) {
        if self.completion_cancellation_pending() {
            self.command_completion_output = None;
        }
    }
    fn scroll_completion_input(&mut self, input: CompletionInputOutput) {
        let replaces_overlay = self.completion_input_overlay()
            && matches!(
                input,
                CompletionInputOutput::Overlay | CompletionInputOutput::Cancelled
            );
        let mut lines = self
            .command_completion_output
            .take()
            .map_or_else(Vec::new, |output| output.raw_lines);
        let echo = self.command_line_echo.take().unwrap_or_else(|| {
            crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line_text().expect("completion command"),
                self.cols,
                self.ambiwidth(),
            )
        });
        let rows = echo.physical_rows(self.cols);
        if replaces_overlay {
            // Vim starts the next message or the blank cancellation footer
            // below the input cursor, overwriting later rows of the overlay.
            lines.extend(rows.take(echo.cursor_row(self.cols) + 1));
        } else {
            lines.extend(rows);
        }
        let mut output = HistoryOutput::new(
            lines,
            self.cols,
            self.rows,
            HistoryBackground::capture(self),
            self.ambiwidth(),
            false,
        );
        output.streaming = true;
        output.completion_input = Some(input);
        self.command_completion_output = Some(output);
    }
    pub(super) fn show_completion_input_diagnostic(&mut self, message: String) {
        self.scroll_completion_input(CompletionInputOutput::Overlay);
        self.overlay_completion_input_diagnostic(&message);
        self.message = Some(message);
    }
    pub(super) fn show_error_after_completion_input(&mut self, message: &str) -> bool {
        if self.command_line.is_some()
            || self.history_output.is_some()
            || !self.completion_input_overlay()
        {
            return false;
        }
        let previous = self
            .command_completion_output
            .take()
            .expect("completion input overlay");
        let mut lines: Vec<_> = previous
            .raw_lines
            .into_iter()
            .map(crate::MessageLine::from)
            .collect();
        if let Some(report) = self
            .text_cursor_message
            .as_mut()
            .filter(|report| report.text == message)
            && let Some(diagnostics) = report.lines.take()
        {
            lines.extend(diagnostics);
        } else {
            lines.push(message.to_owned().into());
        }
        self.show_message_output_lines(lines);
        let output = self
            .history_output
            .as_mut()
            .expect("completion error output");
        output.use_background(previous.background);
        output.completion_input = Some(CompletionInputOutput::Acknowledgement);
        true
    }
    pub(super) fn continues_completion_acknowledgement(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(HistoryOutput::continues_completion_acknowledgement)
    }
    pub(super) fn start_file_report_continuation(
        &mut self,
        previous: &HistoryOutput,
        search_input_rows: Option<usize>,
    ) {
        let mut lines = previous.lines[..previous.shown()].to_vec();
        let overwrote_report = lines.last().is_some_and(|line| !line.is_empty());
        if search_input_rows.is_some() {
            lines.pop();
        } else {
            let mut prompt = previous.wrapped_prompt(self.cols);
            prompt.pop();
            lines.extend(prompt);
        }
        let mut output = HistoryOutput::new(
            lines,
            self.cols,
            self.rows,
            previous.background.copy_snapshot(),
            self.ambiwidth(),
            self.message_paging_enabled(),
        );
        output.retain_file_report_on_ack = true;
        if let Some(input_rows) = search_input_rows {
            let available = previous.file_report_search_rows(self.cols, self.rows);
            output.file_report_search = Some(FileReportSearch {
                input_reached_bottom: input_rows >= available,
                overwrote_report,
            });
            output.command_line_scroll = output.shown()
                + available
                    .max(input_rows)
                    .saturating_sub(output.wrapped_prompt(self.cols).len());
        }
        output.streaming = true;
        output.completion_input = Some(CompletionInputOutput::Continuation);
        self.command_completion_output = Some(output);
    }
    pub(super) fn continues_file_report(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| {
                output.retain_file_report_on_ack && output.continues_completion_acknowledgement()
            })
    }
    pub(super) fn file_report_search_overwrites_report(&self) -> bool {
        self.command_completion_output
            .as_ref()
            .is_some_and(|output| {
                output
                    .file_report_search
                    .is_some_and(|search| search.overwrote_report)
            })
    }
    pub(super) fn finish_completion_acknowledgement(&mut self, keep_without_output: bool) {
        let Some(mut previous) = self
            .command_completion_output
            .take_if(|output| output.continues_completion_acknowledgement())
        else {
            return;
        };
        if self.history_output.is_none() && self.message.is_none() {
            if keep_without_output {
                previous.streaming = false;
                previous.completion_input = Some(CompletionInputOutput::Acknowledgement);
                previous.retain_file_report_on_ack &= previous.file_report_search.is_none();
                self.history_output = Some(previous);
                self.command_line_echo = None;
            }
            return;
        }
        let file_report = previous.retain_file_report_on_ack;
        let file_report_search = previous.file_report_search;
        let previous_scroll = previous.command_line_scroll;
        let background = previous.background;
        let mut lines = previous
            .message_lines
            .unwrap_or_else(|| previous.raw_lines.into_iter().map(Into::into).collect());
        if let Some(output) = self.history_output.as_mut() {
            lines.extend(
                output
                    .message_lines
                    .take()
                    .unwrap_or_else(|| output.raw_lines.iter().cloned().map(Into::into).collect()),
            );
            if file_report {
                output.print_newlines = false;
            }
            output.replace_message_lines(lines, self.cols, true);
        } else if let Some(message) = self.message.as_ref() {
            if let Some(report) = self
                .text_cursor_message
                .as_mut()
                .filter(|report| &report.text == message)
            {
                lines.extend(report.lines.take().unwrap_or_else(|| {
                    vec![crate::MessageLine::new(
                        report.bytes.clone(),
                        report.display.clone(),
                    )]
                }));
            } else {
                lines.push(message.clone().into());
            }
            if file_report {
                self.show_message_lines_output(lines);
            } else {
                self.show_message_output_lines(lines);
            }
        }
        if let Some(output) = self.history_output.as_mut() {
            output.use_background(background);
            output.completion_input = Some(CompletionInputOutput::Acknowledgement);
            output.retain_file_report_on_ack = file_report && file_report_search.is_none();
            output.file_report_search = file_report_search;
            if file_report_search.is_some() {
                output.command_line_scroll = previous_scroll;
            }
        }
    }
    pub(super) fn show_completion_diagnostics(&mut self, messages: Vec<String>) {
        let Some(message) = messages.last().cloned() else {
            return;
        };
        // #TODO(agent): UNVERIFIED long/raw command prefixes, repeated diagnostics, resize and paging intersections.
        let mut lines = self
            .command_completion_output
            .take()
            .map_or_else(Vec::new, |output| output.raw_lines);
        lines.push(format!(
            "{}{}...",
            self.command_line_prompt(),
            self.command_line
                .as_ref()
                .expect("completion command")
                .as_str()
        ));
        lines.extend(messages);
        let mut output = HistoryOutput::new(
            HistoryOutput::prepare_lines(&lines, false),
            self.cols,
            self.rows,
            HistoryBackground::capture(self),
            self.ambiwidth(),
            false,
        );
        output.streaming = true;
        self.command_completion_output = Some(output);
        self.message = Some(message);
        self.command_line_echo = None;
    }
    pub(super) fn remember_ex_scrollback_output(&mut self, message: &str) {
        if self.ex_scrollback_fragment.is_none()
            && self.text_cursor_message_visible()
            && self.presentation_message() == Some(message)
        {
            return;
        }
        let lines = message.split('\n').map(str::to_owned).collect::<Vec<_>>();
        self.remember_ex_scrollback_rows(HistoryOutput::wrap(&lines, self.cols, self.ambiwidth()));
    }
    fn remember_ex_scrollback_rows(&mut self, mut lines: Vec<String>) {
        if let Some(first) = lines.first_mut()
            && let Some(fragment) = self.ex_scrollback_fragment.as_deref()
        {
            let mut echo = CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &fragment.into(),
                self.cols,
                self.ambiwidth(),
            );
            echo.overwrite_message(&first.as_str().into(), self.cols);
            *first = echo.physical_rows(self.cols).next().unwrap_or_default();
        }
        self.ex_scrollback = Rc::new(ExScrollback {
            lines,
            file_read_report: None,
        });
    }
    pub(super) fn show_completion_candidates(&mut self, matches: &[rv_core::ByteText]) {
        self.reset_command_line_layout();
        let ambiwidth = self.ambiwidth();
        let candidates: Vec<_> = matches
            .iter()
            .map(|candidate| crate::format_native_message(&candidate.to_bytes(), false))
            .collect();
        let width = candidates
            .iter()
            .map(|candidate| ambiwidth.width(candidate.display()))
            .max()
            .unwrap_or(0)
            + 2;
        let columns = ((usize::from(self.cols) + 2) / width).max(1);
        let rows = candidates.len().div_ceil(columns);
        let snapshot;
        let echo = if let Some(echo) = self.command_line_echo() {
            echo
        } else {
            snapshot = CommandLineEcho::snapshot_text_with_ambiwidth(
                self.command_line_prompt(),
                self.command_line.as_ref().expect("completion command"),
                self.cols,
                ambiwidth,
            );
            &snapshot
        };
        let heading = echo.physical_rows(self.cols).next().unwrap_or_default();
        let previous = self
            .command_completion_output
            .take()
            .filter(HistoryOutput::is_completion_listing);
        let mut lines = previous
            .as_ref()
            .map(|output| output.lines[..output.shown].to_vec())
            .unwrap_or_default();
        let begin = lines.len();
        lines.push(heading);
        let mut candidate_rows = BTreeMap::new();
        for row in 0..rows {
            let mut line = String::new();
            let mut spans = Vec::new();
            for candidate in candidates.iter().skip(row).step_by(rows) {
                if !line.is_empty() {
                    let padding = (width - ambiwidth.width(&line) % width) % width;
                    line.extend(std::iter::repeat_n(' ', padding));
                }
                let start = line.len();
                line.push_str(candidate.display());
                spans.push(start..line.len());
            }
            candidate_rows.insert(lines.len(), spans);
            lines.push(line);
        }
        let mut output = HistoryOutput::new(
            lines,
            self.cols,
            self.rows,
            HistoryBackground::capture(self),
            ambiwidth,
            self.message_paging_enabled(),
        );
        output.streaming = true;
        output.completion_candidates = Some(candidate_rows);
        output.completion_preceding_output = previous.as_ref().map_or_else(
            || Some(self.ex_scrollback.clone()),
            |output| output.completion_preceding_output.clone(),
        );
        let replay = previous.filter(|output| !output.screen_changes.is_empty());
        let replaying = replay.is_some();
        if let Some(previous) = replay {
            let prefix_end = output
                .positions
                .iter()
                .position(|&position| position == (begin, 0))
                .map_or(0, |index| index + 1);
            output
                .lines
                .splice(..prefix_end, previous.lines[..begin].iter().cloned());
            output
                .positions
                .splice(..prefix_end, (1..=begin).map(|index| (index, 0)));
            output.display_identity = previous.display_identity;
            output.screen_changes = previous.screen_changes;
            output.completion_read_report = previous.completion_read_report;
        }
        if output.paging {
            output.page_end = begin.saturating_add(usize::from(self.rows).max(1));
        }
        output.shown = output.lines.len().min(output.page_end);
        output.printed = output.shown;
        if replaying {
            output.record_screen_change(HistoryScreenChange::Forward {
                lines: output.lines[begin..output.shown].to_vec(),
                highlights: HistoryHighlights::default(),
                replayed: 0,
                positioned: Vec::new(),
                prompt: output.prompt(),
            });
        }
        self.command_completion_output = Some(output);
    }
    pub(super) fn resize_completion_listing(&mut self, cols: u16, rows: u16) {
        if let Some(output) = self
            .command_completion_output
            .as_mut()
            .filter(|output| output.is_completion_listing())
        {
            if output.more() {
                output.resize(cols, rows);
            } else {
                self.command_completion_output = None;
            }
        }
    }
    pub(super) fn consume_completion_page_key(&mut self, key: Key) -> bool {
        let Some(output) = self
            .command_completion_output
            .as_mut()
            .filter(|output| output.is_completion_listing() && output.more())
        else {
            return false;
        };
        output.help = false;
        if matches!(key, Key::Char('q' | '\x03') | Key::Escape) {
            output.quit_completion_page(self.cols);
        } else if !output.navigate_page(key, self.rows) {
            output.help = true;
            output.record_screen_change(HistoryScreenChange::Prompt {
                text: output.prompt(),
                clear: false,
            });
        }
        true
    }
    pub(super) fn completion_page_active(&self) -> bool {
        self.command_completion_output()
            .is_some_and(|output| output.is_completion_listing() && output.more())
    }
    pub fn command_completion_output(&self) -> Option<&HistoryOutput> {
        self.command_completion_output.as_ref().filter(|output| {
            output.completion_input != Some(CompletionInputOutput::ListingDismissed)
        })
    }
    pub fn history_output(&self) -> Option<&HistoryOutput> {
        self.history_output.as_ref()
    }
    pub fn execute_undolist(&mut self, continuation: &str) -> Vec<Effect> {
        self.execute_undolist_text(&continuation.into())
    }
    pub fn execute_undolist_text(&mut self, continuation: &rv_core::ByteText) -> Vec<Effect> {
        self.execute_undolist_with_messages(continuation, Vec::new())
    }
    pub fn execute_undolist_with_messages(
        &mut self,
        continuation: &rv_core::ByteText,
        mut messages: Vec<crate::MessageLine>,
    ) -> Vec<Effect> {
        if self.pending_history_output.is_some() {
            self.message = Some("前のコマンドの完了をお待ちください".into());
            return Vec::new();
        }
        let branches = self.buffer().undo_branches();
        if branches.is_empty() {
            if let Some(output) = self.history_output.as_mut() {
                output.append(vec!["Nothing to undo".into()], self.cols);
            } else if !messages.is_empty() {
                messages.push("Nothing to undo".to_owned().into());
                self.show_undolist_output(messages, HistoryBackground::capture(self));
            } else if self.history_empty_continuation {
                self.command_line_echo = None;
                self.history_output = Some(HistoryOutput::new(
                    vec!["Nothing to undo".into(); 2],
                    self.cols,
                    self.rows,
                    HistoryBackground::capture(self),
                    self.ambiwidth(),
                    self.message_paging_enabled(),
                ));
            } else {
                let mut echo = CommandLineEcho::snapshot("", "Nothing to undo", self.cols);
                echo.cursor = None;
                self.command_line_echo = Some(echo);
            }
            self.message = None;
            let previous = self.history_empty_continuation;
            self.history_empty_continuation = true;
            let effects = if continuation.is_empty() {
                Vec::new()
            } else if let Some(output) = self.history_output.as_ref() {
                self.pending_history_continuation = Some(HistoryContinuation {
                    command: continuation.clone(),
                    input: self.current_input,
                    silent: self.input_silent,
                    previous_command: self.last_command.clone(),
                });
                if output.more() {
                    Vec::new()
                } else {
                    self.resume_history_continuation()
                }
            } else {
                self.execute_ex_text_with_message(continuation, "Nothing to undo".to_owned().into())
            };
            self.history_empty_continuation = previous;
            return effects;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        let timestamps = branches.iter().map(|branch| branch.timestamp).collect();
        self.pending_history_output = Some(PendingHistoryOutput {
            request,
            branches,
            preceding_messages: messages,
            continuation: continuation.into(),
            input: self.current_input,
            silent: self.input_silent,
            previous_command: self.last_command.clone(),
            background: HistoryBackground::capture(self),
        });
        vec![Effect::FormatHistoryTimes {
            request,
            now: self.clock,
            timestamps,
        }]
    }
    fn show_undolist_output(
        &mut self,
        lines: Vec<crate::MessageLine>,
        background: HistoryBackground,
    ) {
        let display = lines
            .iter()
            .map(|line| line.display().to_owned())
            .collect::<Vec<_>>();
        let mut output = HistoryOutput::new(
            HistoryOutput::prepare_lines(&display, true),
            self.cols,
            self.rows,
            background,
            self.ambiwidth(),
            self.message_paging_enabled(),
        );
        output.install_message_lines(lines, self.cols, true);
        output.undolist = true;
        self.history_output = Some(output);
        self.command_line_echo = None;
    }
    pub(super) fn mark_history_interrupted(&mut self) {
        if let Some(output) = self.history_output.as_mut() {
            output.interrupted = true;
            output.display_identity = Rc::new(());
        } else {
            self.mark_global_history_interrupted();
        }
    }
    pub(super) fn interrupt_retained_file_report(&mut self, mut output: HistoryOutput, hint: &str) {
        output.retain_file_report_on_ack = false;
        if output.lines.last().is_some_and(String::is_empty) {
            output.print_newlines = false;
            output.append(vec![hint.into()], self.cols);
        } else {
            let rows = (output.wrapped_prompt(self.cols).len() + 1).min(usize::from(self.rows));
            let room = (rows * usize::from(self.cols)).saturating_sub(1);
            let display = if self.short_message(b'T') {
                middle_truncate(hint, room, self.ambiwidth())
            } else {
                hint.to_owned()
            };
            let prefix = &output.lines[..output.shown.saturating_sub(1)];
            if prefix.is_empty() {
                let message = crate::MessageLine::new(hint.as_bytes().to_vec(), display);
                output.replace_message_lines(vec![message], self.cols, true);
            } else {
                let (hint_rows, _) =
                    HistoryOutput::wrap_from(&[display], (0, 0), self.cols, self.ambiwidth(), true);
                let lines = prefix
                    .iter()
                    .cloned()
                    .chain(hint_rows)
                    .map(Into::into)
                    .collect();
                output.print_newlines = false;
                output.replace_message_lines(lines, self.cols, true);
            }
        }
        self.history_output = Some(output);
        self.mark_history_interrupted();
    }
    pub(super) fn show_global_prints(
        &mut self,
        preview: crate::readonly_warning::ReadonlyPreview,
        mut messages: Vec<crate::MessageLine>,
    ) {
        if preview.command.is_none()
            && messages.len() == 1
            && messages[0].fits_footer(self.message_footer_columns(), self.ambiwidth())
        {
            self.report_text_cursor_message_lines(vec![messages.pop().unwrap()]);
            return;
        }
        self.command_line_echo = None;
        self.message = messages.last().map(|line| line.text().to_owned());
        let mut output = HistoryOutput::for_global_prints(
            &preview,
            &messages,
            self.cols,
            self.rows,
            self.ambiwidth(),
            self.minimum_number_width(),
            self.message_paging_enabled(),
        );
        output.streaming = false;
        self.history_output = Some(output);
    }
    pub(super) fn show_history_messages(
        &mut self,
        preview: crate::readonly_warning::ReadonlyPreview,
        messages: Vec<String>,
    ) {
        self.show_history_message_lines(preview, messages.into_iter().map(Into::into).collect());
    }
    pub(super) fn show_history_message_lines(
        &mut self,
        preview: crate::readonly_warning::ReadonlyPreview,
        messages: Vec<crate::MessageLine>,
    ) {
        self.command_line_echo = None;
        self.message = None;
        let mut lines: Vec<crate::MessageLine> = Vec::new();
        if let Some(command) = preview.command {
            lines.push(command.into());
        }
        lines.extend(messages);
        let background = HistoryBackground {
            buffer: preview.buffer,
            number_width: self.minimum_number_width(),
            tabstop: self.tabstop(),
            cursor: preview.cursor,
            viewport: preview.viewport,
        };
        let mut output = HistoryOutput::new(
            lines.iter().map(|line| line.display().to_owned()).collect(),
            self.dimensions().0,
            self.dimensions().1,
            background,
            self.ambiwidth(),
            self.message_paging_enabled(),
        );
        output.install_message_lines(lines, self.cols, false);
        self.history_output = Some(output);
    }
    pub(super) fn finish_history_times(
        &mut self,
        request: RequestId,
        result: Result<Vec<String>, IoError>,
    ) -> Vec<Effect> {
        if self.history_report_is_request(request) {
            return self.finish_history_report_time(request, result);
        }
        if self
            .pending_history_output
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self
            .pending_history_output
            .take()
            .expect("matching history request");
        self.current_input = pending.input;
        self.input_silent = pending.silent;
        let times = match result.and_then(|times| {
            if times.len() != pending.branches.len()
                || times.iter().any(|time| {
                    !time.is_ascii() || time.bytes().any(|byte| byte.is_ascii_control())
                })
            {
                Err(IoError("履歴時刻の整形結果が不正です".into()))
            } else {
                Ok(times)
            }
        }) {
            Ok(times) => times,
            Err(error) => {
                self.fail_global();
                self.history_output = None;
                self.message = Some(error.0);
                self.flush_generated_input();
                return self.drain_input();
            }
        };
        let mut rows = Vec::new();
        for (branch, time) in pending.branches.iter().zip(times) {
            let mut row = format!("{:6} {:7}  {time}", branch.sequence, branch.changes);
            if branch.save_number > 0 {
                while row.len() < 33 {
                    row.push(' ');
                }
                row.push_str(&format!("  {:3}", branch.save_number));
            }
            rows.push(row);
        }
        rows.sort();
        rows.insert(0, "number changes  when               saved".into());
        self.command_line_echo = None;
        self.message = None;
        if let Some(output) = self.history_output.as_mut() {
            output.append(rows, self.cols);
        } else {
            let mut lines = pending.preceding_messages;
            lines.extend(rows.into_iter().map(crate::MessageLine::from));
            self.show_undolist_output(lines, pending.background);
        }
        if !pending.continuation.is_empty() {
            self.pending_history_continuation = Some(HistoryContinuation {
                command: pending.continuation,
                input: pending.input,
                silent: pending.silent,
                previous_command: pending.previous_command,
            });
        }
        let mut effects = if self
            .history_output
            .as_ref()
            .is_some_and(|output| output.more())
        {
            Vec::new()
        } else {
            self.resume_history_continuation()
        };
        effects.extend(self.drain_input());
        effects
    }
    pub(super) fn consume_history_output_key(&mut self, key: Key) -> Vec<Effect> {
        let mut output = self.history_output.take().expect("history output");
        output.help = false;
        let was_more = output.more();
        if output.navigate_page(key, self.rows) {
            let completed = was_more && !output.more();
            self.history_output = Some(output);
            return if completed {
                self.resume_history_continuation()
            } else {
                Vec::new()
            };
        }
        if output.more() {
            if matches!(key, Key::Char('q' | ':' | '\x03') | Key::Escape) {
                self.remember_ex_scrollback_rows(output.lines[..output.printed].to_vec());
                self.history_restore = None;
                if output.screen_changes.is_empty() {
                    self.set_viewport(output.background.viewport.0, output.background.viewport.1);
                    if output.pre_read_metrics.is_some() && key != Key::Char(':') {
                        self.prepare_history_restore(&output, false);
                    }
                }
                self.cancel_history_command();
                self.cancel_normal();
                self.cancel_global();
                self.input.clear();
                if key == Key::Char(':') {
                    let input = self.current_input.expect("typed More response");
                    self.input.prepend_with_silence(vec![input], 1, false);
                }
                return Vec::new();
            }
            if key != Key::Char(':') {
                output.help = true;
                output.record_screen_change(HistoryScreenChange::Prompt {
                    text: output.prompt(),
                    clear: false,
                });
                self.history_output = Some(output);
                return Vec::new();
            }
        }
        if output.paging
            && output.shown() > usize::from(self.rows.saturating_sub(2))
            && matches!(
                key,
                Key::Char('j' | 'd' | 'f')
                    | Key::Down
                    | Key::Special {
                        name: [b'k', b'N'],
                        modifiers: 0
                    }
            )
        {
            self.history_output = Some(output);
            return Vec::new();
        }
        self.remember_ex_scrollback_rows(output.lines[..output.printed].to_vec());
        self.prepare_history_restore(&output, !matches!(key, Key::Char(':' | '/' | '?')));
        if output.starts_on_blank_screen
            && output.kept_message.is_none()
            && output.kept_text_message.is_none()
        {
            self.clear_file_report();
            self.message = None;
        }
        if output.print_newlines && !output.starts_on_blank_screen {
            self.message = None;
        }
        if let Some(message) = output.kept_message.take() {
            let display = middle_truncate(
                &message,
                usize::from(self.cols.saturating_sub(1)),
                self.ambiwidth(),
            );
            self.report_text_cursor_message_lines(vec![crate::MessageLine::new(
                message.into_bytes(),
                display,
            )]);
        }

        if let Some(message) = output.kept_text_message.take() {
            let message = crate::native_message::truncate_native_message(
                &message.to_bytes(),
                usize::from(self.cols.saturating_sub(1)),
                self.ambiwidth(),
            );
            self.report_file_message(&message);
        }
        self.command_line_echo = None;
        if output.retain_file_report_on_ack
            && matches!(key, Key::Enter | Key::Char('\r' | '\n' | ' '))
        {
            let display = if output.completion_input == Some(CompletionInputOutput::Acknowledgement)
            {
                FileReportDisplay::AfterDirectOutput
            } else {
                FileReportDisplay::Confirmed
            };
            self.retained_file_report_output = Some((output, display));
            return Vec::new();
        }
        if matches!(key, Key::Char(':' | '/' | '?')) {
            if output.retain_file_report_on_ack {
                self.retained_file_report_output = Some((output, FileReportDisplay::DirectInput));
            } else if output.completion_input == Some(CompletionInputOutput::Acknowledgement) {
                output.streaming = true;
                output.completion_input = Some(CompletionInputOutput::Continuation);
                self.command_completion_output = Some(output);
            }
        }
        if matches!(
            key,
            Key::Enter | Key::Escape | Key::Char('\r' | '\n' | ' ' | '\x03')
        ) {
            return Vec::new();
        }
        let input = self.current_input.expect("history response input");
        self.input
            .prepend_with_silence(vec![input], 1, self.input_silent);
        Vec::new()
    }
}

fn middle_truncate(message: &str, room: usize, ambiwidth: crate::Ambiwidth) -> String {
    if ambiwidth.width(message) <= room {
        return message.to_owned();
    }
    if room < 3 {
        return ".".repeat(room);
    }
    let available = room - 3;
    let half = available / 2;
    let glyphs: Vec<_> = message.graphemes(true).collect();
    let mut used = 0;
    let mut prefix = 0;
    while prefix < glyphs.len() {
        let width = ambiwidth.width(glyphs[prefix]);
        if used + width > half {
            break;
        }
        used += width;
        prefix += 1;
    }
    let mut suffix = glyphs.len();
    while suffix > prefix {
        let width = ambiwidth.width(glyphs[suffix - 1]);
        if used + width > available {
            break;
        }
        used += width;
        suffix -= 1;
    }
    format!(
        "{}...{}",
        glyphs[..prefix].concat(),
        glyphs[suffix..].concat()
    )
}
