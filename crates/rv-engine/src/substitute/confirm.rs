use super::{Replacement, SubstituteOptions};
use crate::{BufferId, Editor, Effect, Key, QueuedKey, RequestId, SearchPreviewMatch};
use rv_core::{Buffer, ByteText, Edit, MarkPolicy, Pos, Snapshot, Transaction, UndoSave};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReadonlyWrite {
    Prefix,
    Row,
}

pub(crate) struct PendingSubstitute {
    readonly_write: Option<(RequestId, ReadonlyWrite)>,
    startup_load: bool,
    buffer: BufferId,
    regex: rv_regex::Regex,
    replacement: Replacement,
    options: SubstituteOptions,
    question: Option<crate::MessageLine>,
    question_echo: Option<crate::CommandLineEcho>,
    first: usize,
    end: isize,
    next: usize,
    resume: Option<usize>,
    row: Option<Row>,
    found: Option<rv_regex::Match>,
    pub(crate) preview: Option<Buffer>,
    pub(crate) highlight: Option<SearchPreviewMatch>,
    got_match: bool,
    changes: usize,
    changed_lines: usize,
    warning_background: Option<crate::readonly_warning::ReadonlyPreview>,
    changed: Option<Pos>,
    cursor: Pos,
    stop: bool,
    replacement_error: Option<String>,
    after: ByteText,
    parent: Option<QueuedKey>,
    pub(crate) scroll: Option<RequestId>,
}
struct Row {
    snapshot: Snapshot,
    row: usize,
    at: usize,
    limit: usize,
    copied: usize,
    previous_end: Option<usize>,
    start: Option<usize>,
    output: ByteText,
    last: usize,
    advanced: bool,
    virtual_end: bool,
    finish: bool,
}
fn slice(snapshot: &Snapshot, range: Range<usize>) -> ByteText {
    if let Some(text) = snapshot.text_range(range.clone()) {
        return text;
    }
    let mut first = range.start;
    let mut end = range.end;
    while first > 0 {
        let (chunk, offset) = snapshot.chunk_at_byte(first).unwrap();
        if chunk.is_char_boundary(first - offset) {
            break;
        }
        first -= 1;
    }
    while end < snapshot.len_bytes() {
        let (chunk, offset) = snapshot.chunk_at_byte(end).unwrap();
        if chunk.is_char_boundary(end - offset) {
            break;
        }
        end += 1;
    }
    let full = snapshot.text_range(first..end).expect("capture boundary");
    ByteText::from_bytes(
        &full.to_bytes()[super::native_offset(&full, range.start - first)
            ..super::native_offset(&full, range.end - first)],
    )
}
impl Editor {
    pub fn startup_substitution_prompt(&self) -> Option<String> {
        self.pending_substitute.as_ref().map(|task| {
            task.replacement
                .startup_question_line()
                .display()
                .to_owned()
        })
    }
    pub fn startup_cursor_before_substitution(&self) -> Option<(usize, usize)> {
        let cursor = self.pending_substitute.as_ref()?.cursor;
        Some((cursor.line, cursor.byte))
    }
    pub fn startup_substitute_highlights(
        &self,
        lines: Range<usize>,
    ) -> Option<crate::HighlightMap> {
        if self.startup_prints.is_none()
            || self.option("hlsearch") != Some(&crate::OptionValue::Bool(true))
        {
            return None;
        }
        let task = self.pending_substitute.as_ref()?;
        let buffer = self.presentation_buffer();
        let snapshot = buffer.snapshot();
        let start = buffer.pos_to_byte(Pos {
            line: lines.start,
            byte: 0,
        })?;
        let end = buffer
            .pos_to_byte(Pos {
                line: lines.end,
                byte: 0,
            })
            .unwrap_or(snapshot.len_bytes() + 1);
        task.regex
            .highlights_in_lines(
                &snapshot,
                start..end,
                self.search_visual_range(),
                !self.cpoptions_contains(b'c'),
                || false,
            )
            .ok()
            .flatten()
    }
    pub(crate) fn substitute_question(&self) -> Option<&crate::MessageLine> {
        self.pending_substitute
            .as_ref()?
            .question
            .as_ref()
            .filter(|question| self.message.as_deref() == Some(question.text()))
    }
    pub fn substitution_prompt_echo(&self) -> Option<&crate::CommandLineEcho> {
        self.substitute_question()?;
        self.pending_substitute.as_ref()?.question_echo.as_ref()
    }
    pub fn substitution_is_waiting(&self) -> bool {
        self.pending_substitute.is_some()
    }
    pub fn substitution_prompt_is_silent(&self) -> bool {
        self.substitution_silence() != crate::ExSilence::Inherit
    }
    pub fn substitution_silence(&self) -> crate::ExSilence {
        self.pending_substitute
            .as_ref()
            .map_or(crate::ExSilence::Inherit, |task| task.options.silence)
    }
    pub fn presentation_buffer(&self) -> &Buffer {
        self.pending_substitute
            .as_ref()
            .or_else(|| self.readonly_confirmation())
            .and_then(|task| task.preview.as_ref())
            .or_else(|| {
                self.readonly_message_preview
                    .as_ref()
                    .map(|preview| &preview.buffer)
            })
            .or_else(|| self.unreported_move_background().map(|view| &view.buffer))
            .or_else(|| {
                self.history_output
                    .as_ref()
                    .map(|output| &output.background.buffer)
            })
            .unwrap_or_else(|| self.buffer())
    }
    pub fn defer_substitute(&mut self, after: &str) {
        self.defer_substitute_text(&after.into());
    }
    pub fn defer_substitute_text(&mut self, after: &ByteText) {
        self.input_scheduled = true;
        if let Some(task) = self.pending_substitute.as_mut() {
            task.after = after.into();
        }
    }
    pub(super) fn start_substitute_confirmation(
        &mut self,
        lines: Range<usize>,
        regex: rv_regex::Regex,
        replacement: Replacement,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        let question_echo = replacement.source.has_raw_bytes().then(|| {
            self.completed_command_line_echo()
                .cloned()
                .unwrap_or_else(|| {
                    crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                        "",
                        &ByteText::default(),
                        self.cols,
                        self.ambiwidth(),
                    )
                })
        });
        let mut task = PendingSubstitute {
            readonly_write: None,
            startup_load: false,
            buffer: self.windows[self.active_window].buffer,
            regex,
            replacement,
            options,
            question: None,
            question_echo,
            first: lines.start,
            end: lines.end as isize,
            next: lines.start,
            resume: None,
            row: None,
            found: None,
            preview: None,
            highlight: None,
            got_match: false,
            changes: 0,
            changed_lines: 0,
            warning_background: None,
            changed: None,
            cursor: self.windows[self.active_window].cursor,
            stop: false,
            replacement_error: None,
            after: "".into(),
            parent: self.current_input,
            scroll: None,
        };
        if self.advance_substitute(&mut task)? {
            if let Some((request, _)) = task.readonly_write {
                self.suspend_readonly(
                    request,
                    crate::readonly_warning::ReadonlyIntent::Confirmation(Box::new(task)),
                    false,
                );
            } else {
                self.pending_substitute = Some(task);
            }
        } else {
            let error = task.replacement_error.take();
            self.finish_substitute(task, false);
            if let Some(error) = error {
                return Err(error);
            }
        }
        Ok(())
    }
    pub(crate) fn answer_substitute(&mut self, key: Key) -> Vec<Effect> {
        let mut task = self.pending_substitute.take().expect("substitute answer");
        if matches!(key, Key::Char('\x05' | '\x19')) {
            self.next_request = self
                .next_request
                .checked_add(1)
                .expect("request ID overflow");
            let request = RequestId(self.next_request);
            task.scroll = Some(request);
            let window = &self.windows[self.active_window];
            let effect = Effect::ScrollSubstituteConfirmation {
                request,
                snapshot: task
                    .preview
                    .as_ref()
                    .expect("confirmation preview")
                    .snapshot(),
                cursor: task.cursor,
                topline: window.topline,
                top_screen_row: window.top_screen_row,
                cols: self.text_metrics().columns,
                rows: self.rows,
                up: key == Key::Char('\x05'),
                ambiwidth: self.ambiwidth(),
                tabstop: self.tabstop(),
            };
            self.pending_substitute = Some(task);
            return vec![effect];
        }

        if !matches!(
            key,
            Key::Char('y' | 'n' | 'a' | 'q' | 'l' | '\x03') | Key::Escape
        ) {
            self.present_substitute_question(&mut task);
            self.pending_substitute = Some(task);
            return Vec::new();
        }
        let found = task.found.take().expect("substitute match");
        if matches!(key, Key::Char('q' | '\x03') | Key::Escape) {
            task.stop = true;
        } else {
            if key == Key::Char('a') {
                task.options.confirm = false;
            }
            if key == Key::Char('l') {
                task.stop = true;
                task.end = self.buffers[task.buffer]
                    .byte_to_pos(found.range.start)
                    .unwrap()
                    .line as isize
                    + 1;
            }
            self.accept_substitute(&mut task, found, key != Key::Char('n'));
        }
        self.continue_substitute_confirmation(task)
    }

    pub(crate) fn interrupt_readonly_substitute_confirmation(
        &mut self,
        mut task: PendingSubstitute,
    ) -> (crate::readonly_warning::ReadonlyPreview, Option<String>) {
        let report = self.confirmation_report(&task, task.parent, true);
        let preview = task
            .preview
            .take()
            .unwrap_or_else(|| Buffer::from_snapshot(self.buffers[task.buffer].snapshot()));
        let highlight = task.highlight.take();
        let cursor = (task.cursor.line, task.cursor.byte);
        let viewport = self.presentation_viewport();
        let command = self.readonly_warning_command().map(str::to_owned);
        if task
            .readonly_write
            .take()
            .expect("readonly substitute write")
            .1
            == ReadonlyWrite::Prefix
        {
            self.insert_substitute_prefix(&mut task);
        }
        self.pending_substitute = Some(task);
        let _ = self.cancel_substitute_confirmation();
        (
            crate::readonly_warning::ReadonlyPreview {
                tabstop: self.tabstop(),
                buffer: preview,
                highlight,
                cursor,
                viewport,
                command,
            },
            report,
        )
    }

    pub(crate) fn resume_readonly_substitute_confirmation(
        &mut self,
        mut task: PendingSubstitute,
        cooked_startup: bool,
    ) -> Vec<Effect> {
        task.warning_background =
            (!cooked_startup).then(|| crate::readonly_warning::ReadonlyPreview {
                tabstop: self.tabstop(),
                buffer: task.preview.as_ref().map_or_else(
                    || Buffer::from_snapshot(self.buffers[task.buffer].snapshot()),
                    |preview| Buffer::from_snapshot(preview.snapshot()),
                ),
                highlight: task.highlight.clone(),
                cursor: (task.cursor.line, task.cursor.byte),
                viewport: self.presentation_viewport(),
                command: self.readonly_warning_command().map(str::to_owned),
            });
        let (_, step) = task
            .readonly_write
            .take()
            .expect("readonly substitute write");
        let result = match step {
            ReadonlyWrite::Prefix => {
                self.insert_substitute_prefix(&mut task);
                Ok(())
            }
            ReadonlyWrite::Row => self.commit_substitute_row(&mut task),
        };
        if let Err(error) = result {
            task.warning_background = None;
            return self.fail_substitute_confirmation(task, error);
        }
        self.continue_substitute_confirmation(task)
    }

    fn continue_substitute_confirmation(&mut self, mut task: PendingSubstitute) -> Vec<Effect> {
        match self.advance_substitute(&mut task) {
            Ok(true) => {
                if task.startup_load {
                    let after = std::mem::take(&mut task.after);
                    self.current_input = task.parent;
                    return self.suspend_startup_confirmation(task, after);
                }
                if let Some((request, _)) = task.readonly_write {
                    if self.cooked_startup_confirmation() {
                        self.startup_readonly_warning =
                            Some(crate::StartupReadonlyWarning::Substitute { confirmed: true });
                    }
                    self.suspend_readonly(
                        request,
                        crate::readonly_warning::ReadonlyIntent::Confirmation(Box::new(task)),
                        true,
                    );
                    vec![Effect::WarnReadonly { request }]
                } else {
                    task.warning_background = None;
                    self.pending_substitute = Some(task);
                    Vec::new()
                }
            }
            Ok(false) => {
                if let Some(error) = task.replacement_error.take() {
                    self.fail_substitute_confirmation(task, error)
                } else {
                    self.finish_substitute(task, true)
                }
            }
            Err(error) => {
                task.warning_background = None;
                self.fail_substitute_confirmation(task, error)
            }
        }
    }

    fn fail_substitute_confirmation(
        &mut self,
        task: PendingSubstitute,
        error: String,
    ) -> Vec<Effect> {
        if task.options.silence == crate::ExSilence::MessagesAndErrors {
            return self.finish_substitute(task, true);
        }
        self.fail_global();
        let effects = self.finish_substitute(task, false);
        self.message = Some(error);
        effects
    }
    fn accept_substitute(
        &mut self,
        task: &mut PendingSubstitute,
        found: rv_regex::Match,
        accept: bool,
    ) {
        let row = task.row.as_mut().expect("substitute row");
        let first = self.buffers[task.buffer]
            .byte_to_pos(found.range.start)
            .expect("match start");
        let multiline = task.regex.may_match_newline();
        let limit = if multiline {
            row.snapshot.len_bytes()
        } else {
            row.limit
        };
        let end = found.range.end.min(limit);
        let last = if multiline {
            self.buffers[task.buffer]
                .byte_to_pos(end)
                .expect("match end")
                .line
        } else {
            first.line
        };
        row.previous_end = Some(found.range.end);
        row.at = found.next_start(&row.snapshot).unwrap_or(row.limit);
        let crossed = last > row.row;
        let at_end = found.range.end >= row.limit;
        if accept {
            let text = if multiline {
                task.replacement.render_capture(&found, &row.snapshot, true)
            } else {
                match task.replacement.render(&found, &row.snapshot) {
                    Ok(text) => text,
                    Err(error) => {
                        task.replacement_error = Some(error);
                        task.stop = true;
                        return;
                    }
                }
            };
            if row.start.is_none() {
                row.advanced |= first.line > row.row;
                row.row = first.line;
                let start = if multiline {
                    found.range.start
                } else {
                    self.buffers[task.buffer]
                        .pos_to_byte(Pos {
                            line: first.line,
                            byte: 0,
                        })
                        .unwrap()
                };
                row.start = Some(start);
                row.copied = start;
            }
            row.output
                .push_text(&slice(&row.snapshot, row.copied..found.range.start));
            row.output.push_text(&text);
            row.copied = end;
            row.last = last;
            row.virtual_end = multiline && found.range.end > row.snapshot.len_bytes();
            task.changes += 1;
            task.cursor = Pos {
                line: first.line,
                byte: 0,
            };
            self.insert_substitute_prefix(task);
        }
        let row = task.row.as_mut().unwrap();
        row.finish = task.stop || !task.options.global || row.virtual_end || crossed;
        if !accept && crossed {
            row.finish = true;
        }
        if !multiline && at_end {
            row.finish = true;
        }
    }
    fn insert_substitute_prefix(&mut self, task: &mut PendingSubstitute) {
        let row = task.row.as_mut().unwrap();
        let Some(at) = row.output.as_str().rfind('\n') else {
            return;
        };
        if let Some(request) = self.readonly_warning_with_silence(task.options.silence) {
            task.readonly_write = Some((request, ReadonlyWrite::Prefix));
            return;
        }
        let output = row.output.clone();
        if self.defer_startup_confirmed_row(task, output) {
            return;
        }
        let row = task.row.as_mut().unwrap();
        let mut prefix = row.output.slice(0..at + 1);
        let count = prefix.as_str().bytes().filter(|b| *b == b'\n').count();
        let start = self.buffers[task.buffer]
            .pos_to_byte(Pos {
                line: row.row,
                byte: 0,
            })
            .unwrap();
        if let Some(first) = row.start.filter(|&first| first > start) {
            let mut leading = slice(&row.snapshot, start..first);
            leading.push_text(&prefix);
            prefix = leading;
            row.start = Some(start);
        }
        let before = task.cursor;
        let origin = Pos {
            line: row.row,
            byte: 0,
        };
        if !self.buffers[task.buffer].undo_group_is_open() {
            task.changed = Some(origin);
        } else {
            task.changed.get_or_insert(origin);
        }
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![Edit {
                    range: start..start,
                    text: prefix.clone(),
                }],
                mark_policy: MarkPolicy::SubstituteInsert {
                    at: row.row,
                    inserted: count,
                },
                undo_save: UndoSave::Save,
                cursor_before: before,
                cursor_after: Pos {
                    line: row.row + count,
                    byte: 0,
                },
            })
        });
        if task.options.confirm {
            task.changed = Some(Pos {
                line: origin.line + count - 1,
                byte: 0,
            });
        } else {
            task.changed.get_or_insert(before);
        }
        task.end += count as isize;
        task.cursor.line += count;
        row.row += count;
        row.last += count;
        row.at += prefix.len();
        row.limit += prefix.len();
        row.copied += prefix.len();
        row.previous_end = row.previous_end.map(|end| end + prefix.len());
        row.start = row.start.map(|start| start + prefix.len());
        row.output = row.output.slice(at + 1..row.output.len());
        row.snapshot = self.buffers[task.buffer].snapshot();
    }
    fn advance_substitute(&mut self, task: &mut PendingSubstitute) -> Result<bool, String> {
        loop {
            if task.readonly_write.is_some() || task.startup_load {
                return Ok(true);
            }
            if task.stop {
                self.commit_substitute_row(task)?;
                return Ok(task.readonly_write.is_some() || task.startup_load);
            }
            if task.row.is_none() {
                if task.next as isize >= task.end
                    || task.next >= self.buffers[task.buffer].line_count()
                {
                    break;
                }
                let buffer = &self.buffers[task.buffer];
                let snapshot = buffer.snapshot();
                let start = buffer
                    .pos_to_byte(Pos {
                        line: task.next,
                        byte: 0,
                    })
                    .unwrap();
                let at = task.resume.take().unwrap_or(start);
                task.row = Some(Row {
                    snapshot,
                    row: task.next,
                    at,
                    limit: start + buffer.line_content(task.next).unwrap().len_bytes(),
                    copied: at,
                    previous_end: None,
                    start: None,
                    output: ByteText::from(""),
                    last: task.next,
                    advanced: false,
                    virtual_end: false,
                    finish: false,
                });
            }
            if task.row.as_ref().unwrap().finish {
                self.commit_substitute_row(task)?;
                continue;
            }
            let row = task.row.as_mut().unwrap();
            let found = if task.regex.may_match_newline() {
                task.regex
                    .find_in_buffer(&row.snapshot, row.at, self.search_visual_range())
            } else {
                task.regex
                    .find(&row.snapshot, row.at, self.search_visual_range())
            }
            .map_err(|e| e.to_string())?;
            let Some(found) = found else {
                self.commit_substitute_row(task)?;
                break;
            };
            if found.consumed.start > row.limit
                || (!task.regex.may_match_newline() && found.range.start > row.limit)
            {
                self.commit_substitute_row(task)?;
                continue;
            }
            if found.range.start > row.snapshot.len_bytes() {
                self.commit_substitute_row(task)?;
                break;
            }
            let first = self.buffers[task.buffer]
                .byte_to_pos(found.range.start)
                .unwrap();
            if row.start.is_some() && first.line != row.row {
                self.commit_substitute_row(task)?;
                continue;
            }
            if row.start.is_none() && first.line > row.row {
                row.advanced = true;
                row.row = first.line;
                row.limit = self.buffers[task.buffer]
                    .pos_to_byte(Pos {
                        line: first.line,
                        byte: 0,
                    })
                    .unwrap()
                    + self.buffers[task.buffer]
                        .line_content(first.line)
                        .unwrap()
                        .len_bytes();
            }
            if row.previous_end == Some(found.range.end) && found.range.is_empty() {
                let buffer = Buffer::from_snapshot(row.snapshot.clone());
                let pos = buffer.byte_to_pos(row.at).unwrap();
                if let Some(next) = buffer
                    .line_content(pos.line)
                    .unwrap()
                    .next_boundary(pos.byte)
                {
                    row.at += next - pos.byte;
                    if !task.regex.may_match_newline() && row.at >= row.limit {
                        self.commit_substitute_row(task)?;
                    }
                    continue;
                }
                self.commit_substitute_row(task)?;
                continue;
            }
            if !task.got_match {
                self.set_pcmark();
                task.got_match = true;
            }
            if !task.options.confirm {
                self.accept_substitute(task, found, true);
                continue;
            }
            self.present_substitute(task, &found)?;
            task.found = Some(found);
            return Ok(true);
        }
        if task.readonly_write.is_some() {
            return Ok(true);
        }
        if !task.got_match && !task.options.suppress_error && self.global.is_none() {
            return Err(self.substitute_not_found_message());
        }
        Ok(false)
    }
    fn commit_substitute_row(&mut self, task: &mut PendingSubstitute) -> Result<(), String> {
        if task.row.as_ref().is_some_and(|row| row.start.is_some())
            && let Some(request) = self.readonly_warning_with_silence(task.options.silence)
        {
            task.readonly_write = Some((request, ReadonlyWrite::Row));
            return Ok(());
        }
        let Some(mut row) = task.row.take() else {
            return Ok(());
        };
        let Some(start) = row.start else {
            task.next = row.row + 1;
            return Ok(());
        };
        task.changed_lines += 1;
        let end_start = self.buffers[task.buffer]
            .pos_to_byte(Pos {
                line: row.last,
                byte: 0,
            })
            .unwrap();
        let end = end_start
            + self.buffers[task.buffer]
                .line_content(row.last)
                .unwrap()
                .len_bytes();
        let prefix = row.output.len();
        row.output.push_text(&slice(&row.snapshot, row.copied..end));
        if self.defer_startup_confirmed_row(task, row.output.clone()) {
            return Ok(());
        }
        let inserted = row.output.as_str().bytes().filter(|b| *b == b'\n').count();
        let deleted = row.last - row.row;
        let before = task.cursor;
        let origin = Pos {
            line: row.row,
            byte: 0,
        };
        if task.options.confirm || !self.buffers[task.buffer].undo_group_is_open() {
            task.changed = Some(origin);
        } else {
            task.changed.get_or_insert(origin);
        }
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![Edit {
                    range: start..end,
                    text: row.output,
                }],
                mark_policy: if task.regex.may_match_newline() {
                    MarkPolicy::SubstituteSpan
                } else {
                    MarkPolicy::Substitute
                },
                undo_save: UndoSave::Save,
                cursor_before: before,
                cursor_after: before,
            })
        });
        task.changed.get_or_insert(Pos {
            line: row.row,
            byte: 0,
        });
        task.end += inserted as isize - deleted as isize;
        let last = row.row + inserted;
        if (deleted > 0 || row.advanced)
            && (row.last as isize) < task.end - inserted as isize + deleted as isize
            && !row.virtual_end
        {
            task.next = last;
            task.resume = Some(start + prefix);
        } else {
            task.next = last + 1;
        }
        Ok(())
    }
    fn present_substitute(
        &mut self,
        task: &mut PendingSubstitute,
        found: &rv_regex::Match,
    ) -> Result<(), String> {
        let row = task.row.as_ref().unwrap();
        let mut preview = Buffer::from_snapshot(self.buffers[task.buffer].snapshot());
        let mut delta = 0isize;
        if let Some(start) = row.start {
            let end = self.buffers[task.buffer]
                .pos_to_byte(Pos {
                    line: row.row,
                    byte: 0,
                })
                .unwrap()
                + self.buffers[task.buffer]
                    .line_content(row.row)
                    .unwrap()
                    .len_bytes();
            let mut text = row.output.clone();
            text.push_text(&slice(&row.snapshot, row.copied..end));
            delta = row.output.len() as isize - (row.copied - start) as isize;
            preview.apply(Transaction {
                edits: vec![Edit {
                    range: start..end,
                    text,
                }],
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_before: Pos::default(),
                cursor_after: Pos::default(),
            });
        }
        let end = if task.regex.may_match_newline() {
            found.range.end
        } else {
            found.range.end.min(row.limit)
        };
        let mut range =
            (found.range.start as isize + delta) as usize..(end as isize + delta) as usize;
        let cursor = preview
            .byte_to_pos(range.start.min(preview.len_bytes()))
            .unwrap();
        if range.is_empty() && cursor.byte > 0 {
            let line = preview.line_content(cursor.line).unwrap();
            range.end += line
                .graphemes_from(cursor.byte)
                .and_then(|mut graphemes| graphemes.next())
                .map_or(1, |(_, g)| g.len());
        }
        task.cursor = cursor;
        self.windows[self.active_window].cursor = cursor;
        task.highlight = Some(SearchPreviewMatch { range, cursor });
        task.preview = Some(preview);
        self.present_substitute_question(task);
        Ok(())
    }
    fn present_substitute_question(&mut self, task: &mut PendingSubstitute) {
        if !task.options.shows_reports() {
            return;
        }
        let source = crate::native_message::truncate_native_message(
            &task.replacement.question_source().to_bytes(),
            usize::from(self.cols.saturating_sub(1)),
            self.ambiwidth(),
        );
        let mut question = crate::native_message::format_native_screen_message(&source.to_bytes());
        if let Some(echo) = task.question_echo.as_mut() {
            if task.question.is_some() {
                echo.clear_message(self.cols);
            }
            echo.repaint_message(&source, self.cols);
            question = crate::MessageLine::new(question.bytes().to_vec(), echo.physical_text());
        }
        self.message = Some(question.text().to_owned());
        task.question = Some(question);
    }
    fn defer_startup_confirmed_row(
        &mut self,
        task: &mut PendingSubstitute,
        text: ByteText,
    ) -> bool {
        if self.defer_startup_substitute(
            task.first..task.first + 1,
            &[(task.first, text)],
            task.changes,
            task.options.clone(),
        ) {
            task.startup_load = true;
            true
        } else {
            false
        }
    }
    pub(crate) fn finish_startup_confirmation(
        &mut self,
        mut task: PendingSubstitute,
        inserted: usize,
    ) {
        task.changed_lines = 1;
        task.end += inserted as isize;
        task.cursor = Pos {
            line: inserted,
            byte: 0,
        };
        task.changed = Some(task.cursor);
        self.finish_substitute(task, false);
    }
    fn finish_substitute(&mut self, task: PendingSubstitute, run_after: bool) -> Vec<Effect> {
        let id = task.buffer;
        if task.changes > 0 {
            self.buffers[id].set_operation_marks(
                Pos {
                    line: task.first,
                    byte: 0,
                },
                (task.end > 0).then(|| Pos {
                    line: task.end as usize - 1,
                    byte: 0,
                }),
            );
            if let Some(before) = task.changed {
                self.buffers[id].set_change_mark(before);
            }
            self.global_beginline();
        }
        self.set_cursor(task.cursor);
        if !task.options.confirm && task.changes > 0 {
            self.finish_substitute_column(task.options.keep_end_column);
        }
        self.check_pcmark();
        let answer = self.current_input;
        self.current_input = task.parent;
        if !task.options.shows_reports() {
            self.record_global_substitute(task.changes, task.changed_lines, None);
            return if run_after && !task.after.is_empty() {
                self.execute_ex_text_retaining_messages(&task.after, Vec::new())
            } else {
                Vec::new()
            };
        }
        if self.message_acknowledgement != Some(crate::MessageAcknowledgement::ReadonlySubstitute) {
            self.message = None;
        }
        if self.global.is_some() {
            self.record_global_substitute(
                task.changes,
                task.changed_lines,
                task.warning_background,
            );
        } else if let Some(background) = task.warning_background {
            self.show_readonly_substitute_report(
                background,
                task.changes,
                task.changed_lines,
                task.options.confirm,
            );
        } else if run_after {
            let mut lines: Vec<_> = self
                .confirmation_report(&task, answer, false)
                .into_iter()
                .map(crate::MessageLine::from)
                .collect();
            if task.options.print && task.changes > 0 {
                lines.push(self.formatted_report_line(
                    self.cursor().0,
                    task.options.numbered,
                    task.options.list,
                ));
            }
            if !lines.is_empty() {
                self.report_text_cursor_message_lines(lines.clone());
                if self.defer_paged_ex_text(&task.after) || task.after.is_empty() {
                    return Vec::new();
                }
                return self.execute_ex_text_retaining_messages(&task.after, lines);
            }
        }
        if task.options.print && task.changes > 0 {
            self.report_current_line(task.options.numbered, task.options.list);
        }
        if run_after && !task.after.is_empty() {
            self.execute_ex_text(&task.after)
        } else {
            Vec::new()
        }
    }
    pub(crate) fn substitute_confirmation_scrolled(
        &mut self,
        request: RequestId,
        topline: usize,
        top_screen_row: usize,
    ) -> Vec<Effect> {
        let Some(task) = self
            .pending_substitute
            .as_mut()
            .filter(|task| task.scroll == Some(request))
        else {
            return Vec::new();
        };
        task.scroll = None;
        self.set_viewport(topline, top_screen_row);
        let mut task = self.pending_substitute.take().expect("pending scroll");
        self.present_substitute_question(&mut task);
        self.pending_substitute = Some(task);
        self.drain_input()
    }
    pub(crate) fn cancel_substitute_confirmation(&mut self) -> Option<(String, bool)> {
        let task = self.pending_substitute.take()?;
        if task.startup_load {
            self.cancel_startup_argument();
        }
        let pending_row = task.row.as_ref().is_some_and(|row| row.start.is_some());
        let report = self.confirmation_report(&task, self.current_input, true);
        let silence = task.options.silence;
        let print = task.options.shows_reports() && task.options.print && task.changes > 0;
        // 行本体のu_savesubは割り込み時に空headerだけを残す。
        if pending_row {
            self.with_context_marks(|buffer| buffer.save_undo_header(task.cursor));
        }
        self.finish_substitute(task, false);
        match silence {
            crate::ExSilence::MessagesAndErrors => None,
            crate::ExSilence::Messages if report.is_some() => None,
            _ => Some((report.unwrap_or_else(|| "Interrupted".into()), print)),
        }
    }

    fn confirmation_report(
        &self,
        task: &PendingSubstitute,
        input: Option<QueuedKey>,
        interrupted: bool,
    ) -> Option<String> {
        let pending_row = interrupted && task.row.as_ref().is_some_and(|row| row.start.is_some());
        self.substitute_report_message(
            task.changes,
            task.changed_lines + usize::from(pending_row),
            input.is_some_and(|input| input.source == crate::KeySource::Typed),
            interrupted,
        )
    }
}

#[cfg(test)]
mod native_question_tests {
    use super::*;
    #[test]
    fn a_pending_native_question_owns_message_bytes_cells_cursor_and_answer() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_replacement_messages.json"
        ))
        .unwrap();
        check_pending_questions(&fixture, 8);
    }
    #[test]
    fn native_alias_questions_preserve_canonical_bytes_and_run_boundaries() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_replacement_alias_messages.json"
        ))
        .unwrap();
        check_pending_questions(&fixture, 8);
    }
    #[test]
    fn answering_clears_the_previous_question_before_the_next_match() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_repeated_replacement_messages.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let mut editor = Editor::with_text("x x".into());
            editor.cols = 80;
            editor.rows = 24;
            editor.command_line_echo = Some(crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &ByteText::from(case["background"].as_str().unwrap()),
                80,
                Default::default(),
            ));
            let replacement: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("x")),
                    Some(&ByteText::from_bytes(&replacement)),
                    SubstituteOptions {
                        confirm: true,
                        global: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            for (index, question) in case["questions"].as_array().unwrap().iter().enumerate() {
                let echo = editor.substitution_prompt_echo().unwrap();
                assert_eq!(
                    echo.physical_text().trim_end(),
                    question["display"].as_str().unwrap(),
                    "{} display",
                    case["name"]
                );
                assert_eq!(
                    echo.cursor,
                    Some(question["cursor"].as_u64().unwrap() as usize),
                    "{} cursor",
                    case["name"]
                );
                editor.handle(crate::Event::Key(Key::Char(if index == 0 {
                    'n'
                } else {
                    'y'
                })));
            }
            assert!(!editor.substitution_is_waiting());
            let expected: Vec<u8> = serde_json::from_value(case["buffer"].clone()).unwrap();
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
        }
    }
    #[test]
    fn native_arabic_questions_shape_neighbors_without_changing_replacement_bytes() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_arabic_replacement_messages.json"
        ))
        .unwrap();
        check_pending_questions(&fixture, 8);
    }
    #[test]
    fn long_native_questions_truncate_the_original_source_before_screen_conversion() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_long_replacement_messages.json"
        ))
        .unwrap();
        check_pending_questions(&fixture, 4);
    }
    #[test]
    fn invalid_answers_clear_and_repaint_the_same_native_question() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_invalid_replacement_answers.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let mut editor = Editor::with_text("x x".into());
            editor.cols = 80;
            editor.rows = 24;
            editor.command_line_echo = Some(crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &ByteText::from(case["background"].as_str().unwrap()),
                80,
                Default::default(),
            ));
            let replacement: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("x")),
                    Some(&ByteText::from_bytes(&replacement)),
                    SubstituteOptions {
                        confirm: true,
                        global: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            for (index, question) in case["questions"].as_array().unwrap().iter().enumerate() {
                let echo = editor.substitution_prompt_echo().unwrap();
                assert_eq!(
                    echo.physical_text().trim_end(),
                    question["display"].as_str().unwrap(),
                    "{} display",
                    case["name"]
                );
                assert_eq!(
                    echo.cursor,
                    Some(question["cursor"].as_u64().unwrap() as usize),
                    "{} cursor",
                    case["name"]
                );
                editor.handle(crate::Event::Key(Key::Char(['z', 'n', 'y'][index])));
            }
            assert!(!editor.substitution_is_waiting());
            let expected: Vec<u8> = serde_json::from_value(case["buffer"].clone()).unwrap();
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
        }
    }
    #[test]
    fn native_replacement_survives_readonly_row_commit_warning() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_readonly_replacement_messages.json"
        ))
        .unwrap();
        check_readonly_questions(&fixture, 1);
    }
    #[test]
    fn native_question_resumes_after_readonly_prefix_warning() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_readonly_prefix_replacement_messages.json"
        ))
        .unwrap();
        check_readonly_questions(&fixture, 0);
    }
    fn check_readonly_questions(fixture: &serde_json::Value, warning_at: usize) {
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let mut editor = Editor::with_text("x x".into());
            editor.cols = 80;
            editor.rows = 24;
            editor
                .set_option("ro", crate::OptionValue::Bool(true))
                .unwrap();
            editor.command_line_echo = Some(crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &ByteText::from(case["background"].as_str().unwrap()),
                80,
                Default::default(),
            ));
            let replacement: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("x")),
                    Some(&ByteText::from_bytes(&replacement)),
                    SubstituteOptions {
                        confirm: true,
                        global: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            for (index, question) in case["questions"].as_array().unwrap().iter().enumerate() {
                let echo = editor.substitution_prompt_echo().unwrap();
                assert_eq!(
                    echo.physical_text().trim_end(),
                    question["display"].as_str().unwrap(),
                    "{} display",
                    case["name"]
                );
                assert_eq!(
                    echo.cursor,
                    Some(question["cursor"].as_u64().unwrap() as usize),
                    "{} cursor",
                    case["name"]
                );
                let effects = editor.handle(crate::Event::Key(Key::Char(if index == 0 {
                    'y'
                } else {
                    'n'
                })));
                if index == warning_at {
                    let request = effects
                        .iter()
                        .find_map(|effect| match effect {
                            Effect::WarnReadonly { request } => Some(*request),
                            _ => None,
                        })
                        .expect("completed row suspends before writing");
                    assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), b"x x");
                    assert!(editor.substitution_prompt_echo().is_none());
                    editor.handle(crate::Event::ReadonlyWarningDone {
                        request,
                        interrupted: false,
                    });
                } else {
                    assert!(
                        !effects
                            .iter()
                            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
                    );
                    if warning_at == 1 {
                        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), b"x x");
                    }
                }
            }
            assert!(!editor.substitution_is_waiting());
            let expected: Vec<u8> = serde_json::from_value(case["buffer"].clone()).unwrap();
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
        }
    }
    #[test]
    fn startup_prompts_keep_printf_encoding_separate_from_screen_shaping() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_startup_replacement_messages.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let mut editor = Editor::with_text("".into());
            let bytes: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("^")),
                    Some(&ByteText::from_bytes(&bytes)),
                    SubstituteOptions {
                        confirm: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            let prompt = editor.startup_substitution_prompt().unwrap();
            assert_eq!(
                prompt,
                case["prompt"].as_str().unwrap(),
                "{} caption",
                case["name"]
            );
            assert_eq!(
                prompt.len(),
                case["cursor"].as_u64().unwrap() as usize,
                "{} byte column",
                case["name"]
            );
            editor.handle(crate::Event::Key(Key::Char('y')));
            assert!(editor.startup_substitution_prompt().is_none());
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), bytes);
        }
    }
    #[test]
    fn native_scroll_completion_refreshes_the_pending_question() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../tests/fixtures/native_scroll_replacement_messages.json"
        ))
        .unwrap();
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), 3);
        for case in cases {
            let mut editor = Editor::with_text("x x".into());
            editor.cols = 80;
            editor.rows = 24;
            editor.command_line_echo = Some(crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &ByteText::from(case["background"].as_str().unwrap()),
                80,
                Default::default(),
            ));
            let bytes: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("x")),
                    Some(&ByteText::from_bytes(&bytes)),
                    SubstituteOptions {
                        confirm: true,
                        global: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            for (index, question) in case["questions"].as_array().unwrap().iter().enumerate() {
                let echo = editor.substitution_prompt_echo().unwrap();
                assert_eq!(
                    echo.physical_text().trim_end(),
                    question["display"].as_str().unwrap(),
                    "{} display",
                    case["name"]
                );
                assert_eq!(
                    echo.cursor,
                    Some(question["cursor"].as_u64().unwrap() as usize),
                    "{} cursor",
                    case["name"]
                );
                if index < 2 {
                    let effects =
                        editor.handle(crate::Event::Key(Key::Char(['\x05', '\x19'][index])));
                    let request = effects
                        .iter()
                        .find_map(|effect| match effect {
                            Effect::ScrollSubstituteConfirmation { request, .. } => Some(*request),
                            _ => None,
                        })
                        .expect("scroll request");
                    editor.handle(crate::Event::SubstituteConfirmationScrolled {
                        request,
                        topline: 0,
                        top_screen_row: 0,
                    });
                }
            }
            editor.handle(crate::Event::Key(Key::Char('n')));
            editor.handle(crate::Event::Key(Key::Char('y')));
            assert!(!editor.substitution_is_waiting());
            let expected: Vec<u8> = serde_json::from_value(case["buffer"].clone()).unwrap();
            assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), expected);
        }
    }
    fn check_pending_questions(fixture: &serde_json::Value, expected_count: usize) {
        let cases = fixture["cases"].as_array().unwrap();
        assert_eq!(cases.len(), expected_count);
        for case in cases {
            let mut editor = Editor::with_text("x y".into());
            editor.cols = 80;
            editor.rows = 24;
            editor.command_line_echo = Some(crate::CommandLineEcho::snapshot_text_with_ambiwidth(
                "",
                &ByteText::from(case["background"].as_str().unwrap()),
                80,
                Default::default(),
            ));
            let replacement: Vec<u8> = serde_json::from_value(case["replacement"].clone()).unwrap();
            editor
                .substitute_bytes(
                    0..1,
                    Some(&ByteText::from("x")),
                    Some(&ByteText::from_bytes(&replacement)),
                    SubstituteOptions {
                        confirm: true,
                        ..Default::default()
                    },
                )
                .unwrap();
            assert!(editor.substitution_is_waiting());
            let message: Vec<u8> = serde_json::from_value(case["message_bytes"].clone()).unwrap();
            assert_eq!(
                editor.message_bytes().unwrap(),
                message,
                "{} bytes",
                case["name"]
            );
            if ByteText::from_bytes(&replacement).has_raw_bytes() {
                let echo = editor.substitution_prompt_echo().unwrap();
                assert_eq!(
                    echo.physical_text().trim_end(),
                    case["display"].as_str().unwrap(),
                    "{} cells",
                    case["name"]
                );
                assert_eq!(
                    echo.cursor,
                    Some(case["cursor"].as_u64().unwrap() as usize),
                    "{} cursor",
                    case["name"]
                );
            } else {
                assert!(editor.substitution_prompt_echo().is_none());
                assert_eq!(
                    editor.presentation_message().unwrap().trim_end(),
                    case["display"].as_str().unwrap(),
                    "{} UTF8 display",
                    case["name"]
                );
            }
            editor.handle(crate::Event::Key(Key::Char('y')));
            assert!(!editor.substitution_is_waiting());
            assert!(editor.substitution_prompt_echo().is_none());
            let expected: Vec<u8> = serde_json::from_value(case["buffer"].clone()).unwrap();
            assert_eq!(
                editor.buffer().snapshot().byte_text().to_bytes(),
                expected,
                "{} buffer",
                case["name"]
            );
        }
    }
}
