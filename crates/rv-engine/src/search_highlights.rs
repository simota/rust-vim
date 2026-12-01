use crate::{BufferId, Editor, Effect, OptionValue, RequestId, WindowId};
use rv_core::{Pos, Snapshot};
use rv_regex::{CompileOptions, HighlightMap, Regex};
use std::{
    ops::{Range, RangeInclusive},
    sync::Arc,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncSearchRequest {
    pub origin: Pos,
    pub forward: bool,
    pub count: u32,
    pub wrapscan: bool,
    pub previous_pattern: Option<rv_core::ByteText>,
    pub previous_magic: bool,
    pub selection: Option<(Pos, crate::VisualKind)>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchPreviewMatch {
    /// 実在する捕捉byteの領域。UTF-8途中の終端も含む。
    pub range: Range<usize>,
    /// 入力中の報告位置。編集時は保存したoriginへ戻してから処理する。
    pub cursor: Pos,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHighlightResult {
    pub map: HighlightMap,
    pub preview: Option<SearchPreviewMatch>,
    pub show_all: bool,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchHighlightRequest {
    pub id: RequestId,
    pub snapshot: Snapshot,
    pub pattern: rv_core::ByteText,
    pub ignore_case: bool,
    pub smart_case: bool,
    pub magic: bool,
    pub allow_overlap: bool,
    pub visual: Option<RangeInclusive<usize>>,
    pub preview: Option<IncSearchRequest>,
}
impl SearchHighlightRequest {
    /// 実行ファイル側のワーカーから呼ぶ、I/Oのない走査。
    pub fn run(
        &self,
        mut cancelled: impl FnMut() -> bool,
    ) -> Result<Option<Arc<SearchHighlightResult>>, String> {
        if cancelled() {
            return Ok(None);
        }
        let (pattern, preview, visual, magic) = if let Some(input) = &self.preview {
            let mut editor = Editor::default();
            let buffer = editor.windows[editor.active_window].buffer;
            editor.buffers[buffer] = rv_core::Buffer::from_snapshot(self.snapshot.clone());
            editor.search_pattern = input.previous_pattern.clone();
            editor.search_pattern_magic = input.previous_magic;
            editor.set_option("magic", OptionValue::Bool(self.magic))?;
            if self.allow_overlap {
                editor.set_option("cpo", OptionValue::Str("".into()))?;
            }
            editor.set_option("ignorecase", OptionValue::Bool(self.ignore_case))?;
            editor.set_option("smartcase", OptionValue::Bool(self.smart_case))?;
            editor.set_option("wrapscan", OptionValue::Bool(input.wrapscan))?;
            if let Some(visual) = &self.visual {
                for (name, byte) in [('<', *visual.start()), ('>', *visual.end())] {
                    if let Some(pos) = editor.buffer().byte_to_pos(byte) {
                        editor.set_mark(name, pos);
                    }
                }
            }
            let found = editor.preview_search(&self.pattern, input, &mut cancelled)?;
            let visual =
                if let (Some((anchor, kind)), Some(found)) = (input.selection, found.as_ref()) {
                    editor.mode = crate::Mode::Visual {
                        anchor,
                        kind,
                        replay: false,
                    };
                    editor.set_cursor(
                        editor
                            .buffer()
                            .byte_to_pos(found.range.start)
                            .expect("preview start"),
                    );
                    editor.search_visual_range()
                } else {
                    self.visual.clone()
                };
            (
                editor
                    .search_pattern
                    .as_ref()
                    .expect("preview pattern")
                    .clone(),
                found,
                visual,
                editor.search_pattern_magic,
            )
        } else {
            (self.pattern.clone(), None, self.visual.clone(), self.magic)
        };
        Regex::compile_text(
            &pattern,
            CompileOptions {
                ignore_case: self.ignore_case,
                smart_case: self.smart_case,
                magic,
                ..Default::default()
            },
        )
        .map_err(|error| error.to_string())?
        .highlights_with_overlap(&self.snapshot, visual, self.allow_overlap, cancelled)
        .map(|map| {
            map.map(|map| {
                Arc::new(SearchHighlightResult {
                    map,
                    preview,
                    show_all: self.preview.as_ref().is_none_or(|input| {
                        !crate::search_pattern::suppress_preview_highlights(
                            self.pattern.as_str(),
                            input.forward,
                            self.magic,
                        )
                    }),
                })
            })
        })
        .map_err(|error| error.to_string())
    }
}

pub(super) struct HighlightState {
    job: SearchHighlightRequest,
    window: WindowId,
    buffer: BufferId,
    pending: bool,
    result: Option<Arc<SearchHighlightResult>>,
}
fn enabled(editor: &Editor, name: &str) -> bool {
    matches!(editor.option(name), Some(OptionValue::Bool(true)))
        && !(name == "hlsearch" && editor.search_highlights_suppressed())
}
fn input(editor: &Editor) -> Option<(&rv_core::ByteText, crate::search::SearchInput)> {
    (enabled(editor, "incsearch") && !editor.input_silent).then_some(())?;
    let raw = editor.command_line_text()?;
    let input = editor.search_input?;
    (!raw.is_empty() || input.preview_started).then_some((raw, input))
}
fn saved_pattern(editor: &Editor) -> Option<&rv_core::ByteText> {
    editor.search_pattern.as_ref()
}

impl HighlightState {
    fn matches(&self, editor: &Editor) -> bool {
        let snapshot = editor.buffer().snapshot();
        let pattern_matches = match (&self.job.preview, input(editor)) {
            (Some(preview), Some((raw, current))) => {
                &self.job.pattern == raw
                    && preview.origin == current.origin
                    && preview.forward == current.forward
                    && preview.count == current.count.unwrap_or(1)
                    && preview.wrapscan == enabled(editor, "wrapscan")
                    && preview.previous_pattern.as_ref() == saved_pattern(editor)
                    && preview.previous_magic == editor.search_pattern_magic
                    && self.job.magic == editor.magic()
                    && preview.selection
                        == editor
                            .visual_selection()
                            .map(|(anchor, _, kind)| (anchor, kind))
            }
            (None, None) => {
                enabled(editor, "hlsearch")
                    && saved_pattern(editor) == Some(&self.job.pattern)
                    && self.job.magic == editor.search_pattern_magic
            }
            _ => false,
        };
        pattern_matches
            && self.window == editor.active_window
            && self.buffer == editor.windows[editor.active_window].buffer
            && self.job.snapshot.version() == snapshot.version()
            && self.job.snapshot.shares_text(&snapshot)
            && self.job.ignore_case == enabled(editor, "ignorecase")
            && self.job.smart_case == enabled(editor, "smartcase")
            && self.job.allow_overlap != editor.cpoptions_contains(b'c')
            && (!self.job.pattern.as_str().contains(r"\%V")
                || self.job.visual
                    == editor.search_visual_range_at(
                        self.job.preview.as_ref().map(|preview| preview.origin),
                    ))
    }
}
impl Editor {
    pub fn search_highlights(&self) -> Option<&HighlightMap> {
        if self.pending_substitute.is_some()
            || self.readonly_confirmation().is_some()
            || self.readonly_message_preview.is_some()
            || self.unreported_move_is_visible()
        {
            return None;
        }
        if !enabled(self, "hlsearch") {
            return None;
        }
        let result = self.current_search_result()?;
        result.show_all.then_some(&result.map)
    }
    pub fn search_preview_started(&self) -> bool {
        self.search_input.is_some_and(|input| input.preview_started)
    }

    pub fn search_preview(&self) -> Option<&SearchPreviewMatch> {
        if let Some(task) = self
            .pending_substitute
            .as_ref()
            .or_else(|| self.readonly_confirmation())
        {
            return task.highlight.as_ref();
        }
        if let Some(preview) = self.readonly_message_preview.as_ref() {
            return preview.highlight.as_ref();
        }
        if let Some(view) = self.unreported_move_background() {
            return view.highlight.as_ref();
        }
        self.current_search_result()?.preview.as_ref()
    }
    fn current_search_result(&self) -> Option<&SearchHighlightResult> {
        self.search_highlights
            .as_ref()
            .filter(|state| state.matches(self))?
            .result
            .as_deref()
    }
    pub(super) fn complete_search_character(&mut self) -> bool {
        if !enabled(self, "incsearch") || self.input_silent {
            return false;
        }
        self.insert_search_character();
        true
    }
    fn insert_search_character(&mut self) {
        let input = self.search_input.expect("preview input");
        let Some(mut text) = input
            .last_preview_end
            .and_then(|position| search_character(self.buffer(), position))
        else {
            return;
        };
        if enabled(self, "ignorecase")
            && enabled(self, "smartcase")
            && !crate::search_pattern::has_uppercase_pattern(
                self.command_line().expect("search command"),
                self.magic(),
            )
        {
            text = crate::substitute::lowercase_text(&text);
        }
        let delimiter = if input.forward { '/' } else { '?' };
        let special = if self.magic() { "\\~^$.*[" } else { "\\^$" };
        if text
            .as_str()
            .chars()
            .next()
            .is_some_and(|c| c == delimiter || special.contains(c))
        {
            text.insert(0, '\\');
        }
        self.insert_command_line_text(&text);
    }
    pub(super) fn refresh_search_highlights(&mut self) -> Vec<Effect> {
        if self.pending_substitute.is_some()
            || self.readonly_confirmation().is_some()
            || self.readonly_message_preview.is_some()
            || self.unreported_move_is_visible()
        {
            return Vec::new();
        }
        if self
            .search_highlights
            .as_ref()
            .is_some_and(|state| state.matches(self))
        {
            return Vec::new();
        }
        if input(self).is_some()
            || self
                .search_highlights
                .as_ref()
                .is_some_and(|state| state.job.preview.is_some())
        {
            self.restore_search_origin();
        }
        let preview = input(self);
        let empty_pattern = rv_core::ByteText::default();
        let pattern = if let Some((raw, _)) = preview {
            raw
        } else if enabled(self, "hlsearch") {
            saved_pattern(self).unwrap_or(&empty_pattern)
        } else {
            &empty_pattern
        };
        if pattern.is_empty() {
            return if self.search_highlights.take().is_some() {
                vec![Effect::CancelSearchHighlights]
            } else {
                Vec::new()
            };
        }
        let visual = pattern
            .as_str()
            .contains(r"\%V")
            .then(|| self.search_visual_range_at(preview.map(|(_, input)| input.origin)))
            .flatten();
        let preview = preview.map(|(_, input)| IncSearchRequest {
            origin: input.origin,
            forward: input.forward,
            count: input.count.unwrap_or(1),
            wrapscan: enabled(self, "wrapscan"),
            previous_pattern: saved_pattern(self).cloned(),
            previous_magic: self.search_pattern_magic,
            selection: self
                .visual_selection()
                .map(|(anchor, _, kind)| (anchor, kind)),
        });
        let pattern = pattern.to_owned();
        if preview.is_some() {
            let input = self.search_input.as_mut().expect("search input");
            input.preview_started = true;
            input.on_scrolled_screen = false;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let job = SearchHighlightRequest {
            id: RequestId(self.next_request),
            snapshot: self.buffer().snapshot(),
            pattern,
            ignore_case: enabled(self, "ignorecase"),
            smart_case: enabled(self, "smartcase"),
            magic: if preview.is_some() {
                self.magic()
            } else {
                self.search_pattern_magic
            },
            allow_overlap: !self.cpoptions_contains(b'c'),
            visual,
            preview,
        };
        self.search_highlights = Some(HighlightState {
            job: job.clone(),
            window: self.active_window,
            buffer: self.windows[self.active_window].buffer,
            pending: true,
            result: None,
        });
        vec![Effect::SearchHighlights(job)]
    }
    pub(super) fn finish_search_highlights(
        &mut self,
        request: RequestId,
        result: Result<Arc<SearchHighlightResult>, String>,
    ) {
        if self
            .search_highlights
            .as_ref()
            .is_some_and(|state| state.pending && state.job.id == request && state.matches(self))
        {
            let state = self.search_highlights.as_mut().expect("pending search");
            state.pending = false;
            state.result = result.ok();
            let preview = state
                .result
                .as_ref()
                .and_then(|result| result.preview.as_ref());
            if let Some(preview) = preview {
                self.windows[self.active_window].cursor = preview.cursor;
            }
            if let Some(input) = self
                .search_input
                .as_mut()
                .filter(|_| state.job.preview.is_some())
            {
                if let Some(preview) = preview {
                    input.last_preview_end = Some(preview.cursor);
                } else {
                    input
                        .last_preview_end
                        .get_or_insert(Pos { line: 0, byte: 0 });
                }
                // Applying an incsearch preview redraws the body over the message area.
                let retained_file_report = self.retained_file_report_output.take().is_some();
                if self.continues_completion_acknowledgement() || retained_file_report {
                    self.command_completion_output = None;
                    self.history_restore = None;
                }
            }
        }
    }
}

fn search_character(buffer: &rv_core::Buffer, position: Pos) -> Option<rv_core::ByteText> {
    let line = buffer.line_content(position.line)?;
    let start = buffer.pos_to_byte(position)?;
    let limit = start + line.len_bytes() - position.byte;
    let snapshot = buffer.snapshot();
    let mut end = start;
    while end < limit {
        let (character, width) = if let Some((value, width)) = snapshot.raw_utf8_at(end) {
            (char::from_u32(value).unwrap_or('\u{fffd}'), width)
        } else {
            let (chunk, offset) = snapshot.chunk_at_byte(end)?;
            let character = chunk.get(end - offset..)?.chars().next()?;
            (character, character.len_utf8())
        };
        if character == '\0' || (end != start && !rv_core::is_composing(character)) {
            break;
        }
        end += width;
    }
    (end != start)
        .then(|| snapshot.text_range(start..end))
        .flatten()
}

impl Editor {
    fn preview_search(
        &mut self,
        raw: &rv_core::ByteText,
        input: &IncSearchRequest,
        cancelled: &mut dyn FnMut() -> bool,
    ) -> Result<Option<SearchPreviewMatch>, String> {
        let mut query = raw.clone();
        let mut forward = input.forward;
        let mut position = self.buffer().floor_pos(input.origin);
        loop {
            let delimiter = if forward { '/' } else { '?' };
            let end =
                crate::search_pattern_end_with_magic(query.as_str(), 0, delimiter, self.magic());
            let pattern = query.slice(0..end.map_or(query.len(), |end| end - 1));
            let pattern =
                crate::normalize_search_pattern_text_with_magic(&pattern, forward, self.magic());
            if !pattern.is_empty() {
                self.set_command_search_pattern(pattern);
            }
            let suffix = end.map_or("", |end| &query.as_str()[end..]);
            let (offset, rest) = crate::search::parse_offset(suffix)?;
            self.search_offset = offset;
            let chain = rest.strip_prefix(';');
            let found = self.find_search_match(
                position,
                forward,
                input.count.max(1),
                chain.is_none(),
                cancelled,
            );
            let found = match found {
                Ok(found) => found,
                Err(crate::search::SearchFailure::NotFound) => {
                    return Ok(None);
                }
                Err(error) => return Err(error.to_string()),
            };
            if let Some(next_query) = chain {
                let Some(delimiter) = next_query.chars().next().filter(|c| matches!(c, '/' | '?'))
                else {
                    return Err("検索の;の後には/か?が必要です".into());
                };
                position = found.target;
                forward = delimiter == '/';
                let at = next_query.as_ptr() as usize - query.as_str().as_ptr() as usize + 1;
                query = query.slice(at..query.len());
            } else {
                let mut cursor = found.end;
                cursor.byte = cursor.byte.min(
                    self.buffer()
                        .line_content(cursor.line)
                        .expect("preview match line")
                        .len_bytes(),
                );
                let mut range = found.range;
                let snapshot = self.buffer().snapshot();
                if range.is_empty()
                    && cursor.byte > 0
                    && let Some((chunk, offset)) = snapshot.chunk_at_byte(range.end)
                    && let Some(character) = chunk[range.end - offset..].chars().next()
                {
                    range.end += character.len_utf8();
                }
                return Ok(Some(SearchPreviewMatch { range, cursor }));
            }
        }
    }
}
