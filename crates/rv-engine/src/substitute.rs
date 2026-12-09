use crate::{Editor, OptionValue};
use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};
mod case;
pub(super) mod confirm;
mod global_batch;
mod multiline;

/// Lines a substitution changes, with the counts it reports.
#[derive(Default)]
struct SubstitutePlan {
    planned: Vec<(usize, ByteText)>,
    matches: usize,
    lines: usize,
    last_line: Option<usize>,
    /// The line being matched when the plan stopped, or the last one.
    visited: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubstituteOptions {
    pub global: bool,
    pub confirm: bool,
    pub use_last_pattern: bool,
    pub use_search_pattern: bool,
    pub ignore_case: Option<bool>,
    pub suppress_error: bool,
    pub count_only: bool,
    pub print: bool,
    pub numbered: bool,
    pub list: bool,
    pub keep_end_column: bool,
    pub silence: crate::ExSilence,
}

impl SubstituteOptions {
    pub(super) fn shows_reports(&self) -> bool {
        self.silence == crate::ExSilence::Inherit
    }
}

#[derive(Clone)]
pub(super) struct PreviousSubstitute {
    replacement: ByteText,
    options: SubstituteOptions,
}

#[derive(Clone, Debug)]
enum ReplacementPart {
    Literal(ByteText),
    Quoted(ByteText),
    KeyCode([u8; 3]),
    Capture(usize),
    Case(char),
}
struct Replacement {
    source: ByteText,
    parts: Vec<ReplacementPart>,
}
struct ReplacementBytes<'a> {
    text: &'a ByteText,
    bytes: Vec<u8>,
    source_offsets: Vec<usize>,
    byte_offsets: Vec<usize>,
}
impl<'a> ReplacementBytes<'a> {
    fn new(text: &'a ByteText) -> Self {
        let bytes = text.to_bytes();
        let mut source_offsets = Vec::with_capacity(bytes.len() + 1);
        let mut byte_offsets = vec![0; text.len() + 1];
        for (at, c) in text.as_str().char_indices() {
            let width = c.len_utf8();
            let raw = text.raw_byte_at(at).is_some();
            let native = source_offsets.len();
            for offset in 0..width {
                byte_offsets[at + offset] = native + if raw { 0 } else { offset };
            }
            if raw {
                source_offsets.push(at);
            } else {
                source_offsets.extend(at..at + width);
            }
        }
        byte_offsets[text.len()] = bytes.len();
        source_offsets.push(text.len());
        Self {
            text,
            bytes,
            source_offsets,
            byte_offsets,
        }
    }
    fn end(&self, at: usize, composing: bool) -> usize {
        let source = self.source_offsets[at];
        if !self.text.as_str().is_char_boundary(source) {
            return at + 1;
        }
        let end = if composing {
            native_string_step(self.text, source).expect("replacement unit")
        } else {
            replacement_unit_end(self.text, source)
        };
        self.byte_offsets[end]
    }
}
impl Replacement {
    fn compile(
        source: &ByteText,
        previous: Option<&ByteText>,
        magic: bool,
    ) -> Result<Self, String> {
        Self::compile_text_mode(source, previous, false, magic)
    }
    fn compile_text_mode(
        source: &ByteText,
        previous: Option<&ByteText>,
        string_mode: bool,
        magic: bool,
    ) -> Result<Self, String> {
        if source.as_str().starts_with(r"\=") {
            return Err("式置換（\\=）は未対応です".into());
        }
        let mut expanded = ByteText::default();
        let mut at = 0;
        while at < source.len() {
            let end = replacement_unit_end(source, at);
            let c = source.as_str()[at..].chars().next().unwrap();
            let quoted_tilde = !magic
                && c == '\\'
                && source.as_str()[end..].starts_with('~')
                && source.raw_byte_at(end).is_none();
            if !string_mode
                && (quoted_tilde || (magic && c == '~' && source.raw_byte_at(at).is_none()))
            {
                if let Some(previous) = previous {
                    expanded.push_text(previous);
                }
                at = end + usize::from(quoted_tilde);
                continue;
            }
            expanded.push_text(&source.slice(at..end));
            at = end;
            if c == '\\' && at < source.len() {
                let end = replacement_unit_end(source, at);
                expanded.push_text(&source.slice(at..end));
                at = end;
            }
        }
        if expanded.as_str().starts_with(r"\=") {
            return Err("式置換（\\=）は未対応です".into());
        }
        let input = ReplacementBytes::new(&expanded);
        let mut parts = Vec::new();
        let mut literal = Vec::new();
        let mut at = 0;
        while at < input.bytes.len() {
            if let Some(packet) = input
                .bytes
                .get(at..at + 3)
                .filter(|packet| packet[0] == 0x80 && packet[1] != 0 && packet[2] != 0)
            {
                if !literal.is_empty() {
                    parts.push(ReplacementPart::Literal(ByteText::from_bytes(
                        &std::mem::take(&mut literal),
                    )));
                }
                parts.push(ReplacementPart::KeyCode([packet[0], packet[1], packet[2]]));
                at += 3;
                continue;
            }
            let end = input.end(at, false);
            let c = char::from(input.bytes[at]);
            let capture = if c == '&' && magic {
                Some(0)
            } else if c == '\\' && end < input.bytes.len() {
                at = end;
                let end = input.end(at, false);
                let c = char::from(input.bytes[at]);
                let capture = match c {
                    '&' if !magic => Some(0),
                    '0'..='9' => Some(c as usize - '0' as usize),
                    'r' => {
                        literal.push(if string_mode { b'\r' } else { b'\n' });
                        None
                    }
                    'n' => {
                        literal.push(if string_mode { b'\n' } else { 0 });
                        None
                    }
                    '\n' if !string_mode => {
                        literal.push(0);
                        None
                    }
                    't' => {
                        literal.push(b'\t');
                        None
                    }
                    'b' => {
                        literal.push(8);
                        None
                    }
                    control @ ('u' | 'U' | 'l' | 'L' | 'e' | 'E') => {
                        if !literal.is_empty() {
                            parts.push(ReplacementPart::Literal(ByteText::from_bytes(
                                &std::mem::take(&mut literal),
                            )));
                        }
                        parts.push(ReplacementPart::Case(control));
                        None
                    }
                    _ => {
                        if !literal.is_empty() {
                            parts.push(ReplacementPart::Literal(ByteText::from_bytes(
                                &std::mem::take(&mut literal),
                            )));
                        }
                        let end = input.end(at, true);
                        parts.push(ReplacementPart::Quoted(ByteText::from_bytes(
                            &input.bytes[at..end],
                        )));
                        at = end;
                        continue;
                    }
                };
                at = end;
                if let Some(group) = capture {
                    if !literal.is_empty() {
                        parts.push(ReplacementPart::Literal(ByteText::from_bytes(
                            &std::mem::take(&mut literal),
                        )));
                    }
                    parts.push(ReplacementPart::Capture(group));
                }
                continue;
            } else {
                match c {
                    '\r' if !string_mode => literal.push(b'\n'),
                    '\n' if !string_mode => literal.push(0),
                    _ => literal.extend_from_slice(&input.bytes[at..end]),
                }
                None
            };
            if let Some(group) = capture {
                if !literal.is_empty() {
                    parts.push(ReplacementPart::Literal(ByteText::from_bytes(
                        &std::mem::take(&mut literal),
                    )));
                }
                parts.push(ReplacementPart::Capture(group));
            }
            at = end;
        }
        if !literal.is_empty() {
            parts.push(ReplacementPart::Literal(ByteText::from_bytes(&literal)));
        }
        drop(input);
        Ok(Self {
            source: expanded,
            parts,
        })
    }
    fn question_source(&self) -> ByteText {
        let mut bytes = b"replace with ".to_vec();
        bytes.extend(self.source.to_bytes());
        bytes.extend_from_slice(b" (y/n/a/q/l/^E/^Y)?");
        ByteText::from_bytes(&bytes)
    }
    fn startup_question_line(&self) -> crate::MessageLine {
        let mut bytes = self.question_source().to_bytes();
        // Vim's smsg_attr formats into IObuff, with one byte reserved for NUL.
        bytes.truncate(1024);
        crate::format_native_message(&bytes, false)
    }
    fn render_string(&self, found: &rv_regex::Match, snapshot: &rv_core::Snapshot) -> ByteText {
        let mut output = ByteText::from("");
        let mut state = case::State::default();
        for part in &self.parts {
            match part {
                ReplacementPart::Case(control) => state.control(*control),
                ReplacementPart::KeyCode(bytes) => output.push_bytes(bytes),
                ReplacementPart::Literal(text) => state.append_string(&mut output, text, false),
                ReplacementPart::Quoted(text) => {
                    state.append_quoted(&mut output, text, true);
                }
                ReplacementPart::Capture(group) => {
                    if let Some(text) = found.capture(snapshot, *group) {
                        state.append_string(&mut output, &text, true);
                    }
                }
            }
        }
        output
    }
    fn render(
        &self,
        found: &rv_regex::Match,
        snapshot: &rv_core::Snapshot,
    ) -> Result<ByteText, String> {
        if let Some(Some(group)) = found.groups.first()
            && (group.end < found.range.end
                || snapshot
                    .chunk_at_byte(group.end)
                    .is_some_and(|(chunk, offset)| !chunk.is_char_boundary(group.end - offset)))
            && self
                .parts
                .iter()
                .any(|part| matches!(part, ReplacementPart::Capture(0)))
        {
            return Err("E43: Damaged match string".into());
        }
        Ok(self.render_capture(found, snapshot, false))
    }
    fn render_capture(
        &self,
        found: &rv_regex::Match,
        snapshot: &rv_core::Snapshot,
        final_newline: bool,
    ) -> ByteText {
        let mut output = ByteText::from("");
        let mut state = case::State::default();
        for part in &self.parts {
            match part {
                ReplacementPart::Case(control) => state.control(*control),
                ReplacementPart::KeyCode(bytes) => output.push_bytes(bytes),
                ReplacementPart::Literal(text) => state.append(&mut output, text, false),
                ReplacementPart::Quoted(text) => {
                    state.append_quoted(&mut output, text, false);
                }
                ReplacementPart::Capture(group) => {
                    let text = if final_newline {
                        found.capture_in_buffer(snapshot, *group)
                    } else {
                        found.capture(snapshot, *group)
                    };
                    if let Some(text) = text {
                        state.append(&mut output, &text, true);
                    }
                }
            }
        }
        case::finish(output)
    }
}

fn replacement_unit_end(text: &ByteText, at: usize) -> usize {
    at + text.raw_utf8_at(at).map_or_else(
        || text.as_str()[at..].chars().next().unwrap().len_utf8(),
        |(_, length)| length,
    )
}

// Match endpoints may bisect UTF-8 under Native's literal fast path.
fn native_offset(text: &ByteText, at: usize) -> usize {
    let at = at.min(text.len());
    let mut boundary = at;
    while !text.as_str().is_char_boundary(boundary) {
        boundary -= 1;
    }
    text.native_offset(boundary)
        + if text.raw_byte_at(boundary).is_some() {
            (at - boundary).min(1)
        } else {
            at - boundary
        }
}

// Native substitute() advances by utfc_ptr2len after a repeated empty match.
pub(super) fn native_string_step(text: &ByteText, at: usize) -> Option<usize> {
    fn unit(text: &ByteText, at: usize) -> Option<(u32, usize, bool)> {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            return Some((value, length, true));
        }
        let c = text.as_str().get(at..)?.chars().next()?;
        Some((c as u32, c.len_utf8(), text.raw_byte_at(at).is_none()))
    }
    let (mut previous, length, valid) = unit(text, at)?;
    let mut end = at + length;
    if !valid {
        return Some(end);
    }
    while let Some((next, length, valid)) = unit(text, end) {
        if !valid
            || !(char::from_u32(next).is_some_and(rv_core::is_composing)
                || previous == 0x644 && matches!(next, 0x622 | 0x623 | 0x625 | 0x627))
        {
            break;
        }
        previous = next;
        end += length;
    }
    Some(end)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameSubstitution {
    pub value: Vec<u8>,
    pub diagnostic: Option<String>,
    pub native_diagnostic: Option<String>,
}

impl Editor {
    /// filename用の文字列置換。buffer・検索・置換履歴は変更しない。
    pub fn substitute_filename(
        &self,
        name: &[u8],
        pattern: &str,
        replacement: &str,
        global: bool,
    ) -> Result<Vec<u8>, String> {
        let result =
            self.substitute_filename_with_diagnostic(name, pattern, replacement, global)?;
        match result.diagnostic {
            Some(message) => Err(message),
            None => Ok(result.value),
        }
    }
    pub fn substitute_filename_with_diagnostic(
        &self,
        name: &[u8],
        pattern: &str,
        replacement: &str,
        global: bool,
    ) -> Result<FilenameSubstitution, String> {
        Self::substitute_filename_bytes(
            name,
            pattern,
            replacement,
            global,
            matches!(self.option("ignorecase"), Some(OptionValue::Bool(true))),
        )
    }
    pub fn substitute_filename_bytes(
        name: &[u8],
        pattern: &str,
        replacement: &str,
        global: bool,
        ignore_case: bool,
    ) -> Result<FilenameSubstitution, String> {
        Self::substitute_filename_text(
            name,
            &pattern.into(),
            &replacement.into(),
            global,
            ignore_case,
        )
    }
    pub fn substitute_filename_text(
        name: &[u8],
        pattern: &ByteText,
        replacement: &ByteText,
        global: bool,
        ignore_case: bool,
    ) -> Result<FilenameSubstitution, String> {
        let name = &name[..name
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(name.len())];
        let text = ByteText::from_bytes(name);
        let snapshot = rv_core::Buffer::with_empty_buffer(text.clone(), false).snapshot();
        let regex = match rv_regex::Regex::compile_string_text(
            pattern,
            rv_regex::CompileOptions {
                ignore_case,
                ..Default::default()
            },
        ) {
            Ok(regex) => regex,
            Err(
                error @ rv_regex::Error::Parse {
                    kind: rv_regex::ParseErrorKind::Invalid,
                    ..
                },
            ) => {
                return Ok(FilenameSubstitution {
                    value: name.to_vec(),
                    diagnostic: Some(error.to_string()),
                    native_diagnostic: error.native_message().map(str::to_owned),
                });
            }
            Err(error) => return Err(error.to_string()),
        };
        let replacement = Replacement::compile_text_mode(replacement, None, true, true)?;
        let mut output = Vec::new();
        let mut copied = 0;
        let mut at = 0;
        let mut zero_width = None;
        while let Some(found) = regex
            .find(&snapshot, at, None)
            .map_err(|error| error.to_string())?
        {
            if found.range.is_empty() {
                if zero_width == Some(found.range.start) {
                    let Some(next) = native_string_step(&text, found.range.end) else {
                        break;
                    };
                    at = next;
                    continue;
                }
                zero_width = Some(found.range.start);
            }
            let begin = native_offset(&text, found.range.start);
            let end = native_offset(&text, found.range.end);
            output.extend_from_slice(&name[copied..begin]);
            output.extend_from_slice(&replacement.render_string(&found, &snapshot).to_bytes());
            copied = end;
            at = found.range.end;
            if !global || at >= text.len() {
                break;
            }
        }
        output.extend_from_slice(&name[copied..]);
        if let Some(end) = output.iter().position(|byte| *byte == 0) {
            output.truncate(end);
        }
        Ok(FilenameSubstitution {
            value: output,
            diagnostic: None,
            native_diagnostic: None,
        })
    }
}

impl Editor {
    pub fn substitute_join_with_silence(
        &mut self,
        lines: std::ops::Range<usize>,
        flags: &str,
        silence: crate::ExSilence,
    ) -> Result<(), String> {
        if lines.is_empty() || lines.end > self.buffer().line_count() {
            return Err("行番号が範囲外です".into());
        }
        let options = self.previous_substitute_options();
        self.prepare_substitute(Some(""), options)?;
        self.substitute_pattern = Some(r"\n".into());
        self.substitute_pattern_magic = self.magic();
        self.search_pattern = Some(r"\n".into());
        self.search_pattern_magic = self.magic();
        self.run_prepared_substitute_join(lines, flags, silence)
    }

    pub(super) fn run_prepared_substitute_join(
        &mut self,
        lines: std::ops::Range<usize>,
        flags: &str,
        silence: crate::ExSilence,
    ) -> Result<(), String> {
        let first = lines.start;
        let count = (lines.end + 1).min(self.buffer().line_count()) - first;
        let (_, byte) = self.cursor();
        self.set_cursor(Pos { line: first, byte });
        if count < 2 {
            let content = self.buffer().line_content(first).expect("join row");
            if self.cursor().1 == content.len_bytes() {
                let byte = content.previous_boundary(content.len_bytes()).unwrap_or(0);
                self.set_cursor(Pos { line: first, byte });
            }
            return Ok(());
        }
        self.ensure_modifiable()?;
        if self.defer_readonly_join(lines, flags, silence) {
            return Ok(());
        }
        let before = Pos { line: first, byte };
        self.with_context_marks(|buffer| buffer.save_undo_lines(first, count, before));
        let first_column = self
            .buffer()
            .line_content(first)
            .expect("join row")
            .len_bytes();
        let mut last_column = first_column;
        for _ in 1..count {
            let start = self
                .buffer()
                .pos_to_byte(Pos {
                    line: first,
                    byte: 0,
                })
                .expect("join row");
            last_column = self
                .buffer()
                .line_content(first)
                .expect("join row")
                .len_bytes();
            let at = start + last_column;
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: at..at + 1,
                        text: ByteText::from(""),
                    }],
                    mark_policy: MarkPolicy::Join,
                    undo_save: UndoSave::Continue,
                    cursor_before: before,
                    cursor_after: Pos {
                        line: first,
                        byte: last_column,
                    },
                })
            });
        }
        let end_column = self
            .buffer()
            .line_content(first)
            .expect("joined row")
            .len_bytes();
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: first,
                byte: first_column,
            },
            Pos {
                line: first,
                byte: end_column,
            },
        );
        self.buffers[id].set_change_mark(Pos {
            line: first + 1,
            byte: 0,
        });
        let content = self.buffer().line_content(first).expect("joined row");
        let byte = if last_column == content.len_bytes() {
            content.previous_boundary(last_column).unwrap_or(0)
        } else {
            last_column
        };
        self.set_cursor(Pos { line: first, byte });
        if silence == crate::ExSilence::Inherit && matches!(flags, "p" | "l" | "#") {
            self.report_current_line(flags == "#", flags == "l");
        }
        Ok(())
    }
    pub fn default_substitute_options(&self) -> SubstituteOptions {
        if matches!(self.option("edcompatible"), Some(OptionValue::Bool(true))) {
            let previous = self.previous_substitute_options();
            return SubstituteOptions {
                global: previous.global,
                confirm: previous.confirm,
                ..SubstituteOptions::default()
            };
        }
        SubstituteOptions {
            global: matches!(self.option("gdefault"), Some(OptionValue::Bool(true))),
            ..SubstituteOptions::default()
        }
    }

    pub fn previous_substitute_replacement(&self) -> Option<&ByteText> {
        self.previous_substitute
            .as_ref()
            .map(|previous| &previous.replacement)
    }

    pub fn previous_substitute_options(&self) -> SubstituteOptions {
        self.previous_substitute
            .as_ref()
            .map_or_else(SubstituteOptions::default, |previous| {
                previous.options.clone()
            })
    }

    pub fn cursor_prefers_line_end(&self) -> bool {
        matches!(
            self.windows[self.active_window].desired_column,
            Some(crate::motion::Column::End)
        )
    }

    /// Nativeは末尾引数の検証より先にraw replacementとflagsを保存する。
    pub fn prepare_substitute(
        &mut self,
        replacement: Option<&str>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        let replacement = replacement.map(ByteText::from);
        self.prepare_substitute_text(replacement.as_ref(), options)
    }
    pub fn prepare_substitute_text(
        &mut self,
        replacement: Option<&ByteText>,
        mut options: SubstituteOptions,
    ) -> Result<(), String> {
        if let Some(source) = replacement {
            if let Some(previous) = &mut self.previous_substitute {
                previous.replacement = source.clone();
            } else {
                self.previous_substitute = Some(PreviousSubstitute {
                    replacement: source.clone(),
                    options: SubstituteOptions::default(),
                });
            }
        }
        // Pattern selectors apply to this invocation, rather than saved flags.
        options.use_last_pattern = false;
        options.use_search_pattern = false;
        options.keep_end_column = false;
        options.silence = crate::ExSilence::Inherit;
        self.previous_substitute
            .as_mut()
            .ok_or("E33: No previous substitute regular expression")?
            .options = options;
        Ok(())
    }

    pub fn take_substitute_report_line(&mut self) -> Option<crate::MessageLine> {
        self.take_substitute_reports().pop()
    }

    pub fn take_substitute_reports(&mut self) -> Vec<crate::MessageLine> {
        std::mem::take(&mut self.substitute_reports)
    }

    pub(super) fn report_substitute_message(&mut self, message: String) {
        self.substitute_reports = vec![message.clone().into()];
        self.report_text_cursor_message(message);
    }

    fn substitute_not_found_message(&mut self) -> String {
        let mut bytes = b"E486: Pattern not found: ".to_vec();
        bytes.extend(
            self.substitute_pattern
                .as_ref()
                .expect("compiled substitution")
                .to_bytes(),
        );
        let formatted = crate::format_native_message(&bytes, false);
        let line = crate::MessageLine::new(bytes, formatted.display().to_owned());
        let message = line.text().to_owned();
        self.report_text_cursor_message_lines(vec![line]);
        message
    }

    fn finish_substitute_count(
        &mut self,
        matches: usize,
        lines: usize,
        options: &SubstituteOptions,
    ) {
        if self.global.is_some() {
            self.global_beginline();
            self.record_global_substitute(matches, lines, None);
            if options.print {
                self.report_substitute_line(options);
            }
            return;
        }
        self.finish_substitute_column(options.keep_end_column);
        if !options.shows_reports() {
            return;
        }
        let count = format!(
            "{matches} {} on {lines} {}",
            if matches == 1 { "match" } else { "matches" },
            if lines == 1 { "line" } else { "lines" }
        );
        let mut reports = vec![count.into()];
        if options.print {
            reports.push(self.formatted_report_line(
                self.cursor().0,
                options.numbered,
                options.list,
            ));
        }
        self.report_text_cursor_message_lines(reports.clone());
        self.substitute_reports = reports;
    }

    fn substitute_pattern_error(&mut self, primary: &str, options: &SubstituteOptions) -> String {
        if options.suppress_error || !self.ex_range_confirmation_is_interactive() {
            return primary.to_owned();
        }
        let secondary = "E476: Invalid command";
        self.report_text_cursor_lines(vec![primary.into(), secondary.into()]);
        format!("{primary}\n{secondary}")
    }

    fn compile_substitution(
        &mut self,
        pattern: Option<&ByteText>,
        replacement: Option<&ByteText>,
        options: &SubstituteOptions,
    ) -> Result<(rv_regex::Regex, Replacement), String> {
        self.prepare_substitute_text(replacement, options.clone())?;
        if !options.count_only {
            self.ensure_modifiable()?;
        }
        let new_pattern = pattern.is_some_and(|pattern| !pattern.is_empty());
        let (saved, magic) = match pattern {
            None if options.use_last_pattern => {
                (self.search_pattern.as_ref(), self.search_pattern_magic)
            }
            None if options.use_search_pattern => {
                (self.search_slot_pattern.as_ref(), self.search_slot_magic)
            }
            Some(pattern) if pattern.is_empty() => {
                (self.search_pattern.as_ref(), self.search_pattern_magic)
            }
            Some(pattern) => (Some(pattern), self.magic()),
            None => (
                self.substitute_pattern.as_ref(),
                self.substitute_pattern_magic,
            ),
        };
        let Some(pattern) = saved.cloned() else {
            let primary =
                if pattern.is_none() && !options.use_last_pattern && !options.use_search_pattern {
                    "E33: No previous substitute regular expression"
                } else {
                    "E35: No previous regular expression"
                };
            return Err(self.substitute_pattern_error(primary, options));
        };
        let previous = self
            .previous_substitute
            .as_mut()
            .expect("prepared substitution");
        let source = previous.replacement.clone();
        self.substitute_pattern = Some(pattern.clone());
        self.substitute_pattern_magic = magic;
        // Reusing the existing substitute slot does not change Native's last_idx.
        if new_pattern || options.use_search_pattern && !options.use_last_pattern {
            self.search_pattern = Some(pattern.clone());
            self.search_pattern_magic = magic;
            self.resume_search_highlights();
        }
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = rv_regex::Regex::compile_text(
            &pattern,
            rv_regex::CompileOptions {
                ignore_case: options.ignore_case.unwrap_or_else(|| enabled("ignorecase")),
                smart_case: options.ignore_case.is_none() && enabled("smartcase"),
                magic,
                ..Default::default()
            },
        )
        .map_err(|error| match error.native_message() {
            Some(primary) => self.substitute_pattern_error(primary, options),
            None => error.to_string(),
        })?;
        let replacement =
            Replacement::compile(&source, self.previous_replacement.as_ref(), self.magic())?;
        self.previous_replacement = Some(replacement.source.clone());
        Ok((regex, replacement))
    }

    pub fn substitute_without_lines_text(
        &mut self,
        pattern: Option<&ByteText>,
        replacement: Option<&str>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        let replacement = replacement.map(ByteText::from);
        self.substitute_without_lines_bytes(pattern, replacement.as_ref(), options)
    }
    pub fn substitute_without_lines_bytes(
        &mut self,
        pattern: Option<&ByteText>,
        replacement: Option<&ByteText>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        self.compile_substitution(pattern, replacement, &options)?;
        if options.suppress_error || self.global.is_some() {
            Ok(())
        } else {
            Err(self.substitute_not_found_message())
        }
    }

    /// 解決済み行範囲（0始まり/半開区間）への同期置換。
    /// Noneのpattern/replacementは直前の:s、空patternは直前の検索を使う。
    pub fn substitute(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: Option<&str>,
        replacement: Option<&str>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        let pattern = pattern.map(ByteText::from);
        self.substitute_text(lines, pattern.as_ref(), replacement, options)
    }
    pub fn substitute_text(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: Option<&ByteText>,
        replacement: Option<&str>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        let replacement = replacement.map(ByteText::from);
        self.substitute_bytes(lines, pattern, replacement.as_ref(), options)
    }
    pub fn substitute_bytes(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: Option<&ByteText>,
        replacement: Option<&ByteText>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        self.substitute_command_bytes(lines, pattern, replacement, options, None)
    }

    /// [`Editor::substitute_bytes`] for an Ex command. `global_step` is the
    /// command's source when its range is the cursor line by default and it
    /// has no count, so that a `:global` running exactly this command may
    /// substitute its remaining lines in one pass.
    pub fn substitute_command_bytes(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: Option<&ByteText>,
        replacement: Option<&ByteText>,
        options: SubstituteOptions,
        global_step: Option<&ByteText>,
    ) -> Result<(), String> {
        if lines.start > lines.end
            || (lines.is_empty() && !options.suppress_error)
            || lines.end > self.buffer().line_count()
        {
            return Err("行番号が範囲外です".into());
        }
        let (regex, replacement) = self.compile_substitution(pattern, replacement, &options)?;
        if !options.count_only && (options.confirm || self.readonly_warning_expected()) {
            return self.start_substitute_confirmation(lines, regex, replacement, options);
        }
        if regex.may_match_newline() {
            return self.substitute_multiline(lines, &regex, &replacement, &options);
        }
        if let Some(step) = global_step
            && self.global_substitute_batch_allowed(step, &lines, &regex, &replacement, &options)
        {
            return self.substitute_global_batch(lines.start, &regex, &replacement, &options);
        }
        let plan = self
            .plan_substitute(lines.clone(), &regex, &replacement, &options)
            .map_err(|(_, message)| message)?;
        if plan.matches == 0 {
            return if options.suppress_error || self.global.is_some() {
                Ok(())
            } else {
                Err(self.substitute_not_found_message())
            };
        }
        self.set_pcmark();
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: lines.start,
                byte: 0,
            },
            Pos {
                line: lines.end - 1,
                byte: 0,
            },
        );
        if options.count_only {
            self.finish_substitute_count(plan.matches, plan.lines, &options);
            self.check_pcmark();
            return Ok(());
        }
        if self.defer_startup_substitute(
            lines.clone(),
            &plan.planned,
            plan.matches,
            options.clone(),
        ) {
            return Ok(());
        }
        self.apply_substitute_plan(lines, plan.planned, plan.matches, &options);
        Ok(())
    }

    /// Match `regex` in each of `lines` (ascending) as a `:s` on that line
    /// alone would, against the current text. On an error, the plan holds the
    /// lines before the failing one.
    fn plan_substitute(
        &self,
        lines: impl IntoIterator<Item = usize>,
        regex: &rv_regex::Regex,
        replacement: &Replacement,
        options: &SubstituteOptions,
    ) -> Result<SubstitutePlan, (SubstitutePlan, String)> {
        let snapshot = self.buffer().snapshot();
        let visual = self.search_visual_range();
        let mut plan = SubstitutePlan::default();
        let mut pending: Option<rv_regex::Match> = None;
        let mut exhausted = false;
        for line in lines {
            if exhausted {
                break;
            }
            plan.visited = Some(line);
            let start = self
                .buffer()
                .pos_to_byte(Pos { line, byte: 0 })
                .expect("substitute line");
            let end = start
                + self
                    .buffer()
                    .line_content(line)
                    .expect("substitute line")
                    .len_bytes();
            // A match found from an earlier line may lie in a line that is
            // not substituted; this line searches again from its start.
            if pending
                .as_ref()
                .is_some_and(|found| found.consumed.start < start)
            {
                pending = None;
            }
            let original = (!options.count_only).then(|| self.buffer().byte_text(start..end));
            let bytes = original.as_ref().map_or_else(Vec::new, ByteText::to_bytes);
            let mut output = Vec::new();
            let mut copied = 0;
            let mut at = start;
            let mut previous_end = None;
            let mut matched = false;
            loop {
                let next = match pending.take() {
                    Some(found) => Some(found),
                    None => match regex.find(&snapshot, at, visual.clone()) {
                        Ok(found) => found,
                        Err(error) => return Err((plan, error.to_string())),
                    },
                };
                let Some(found) = next else {
                    exhausted = true;
                    break;
                };
                if found.consumed.start > end || found.range.start > end {
                    pending = Some(found);
                    break;
                }
                if previous_end == Some(found.range.end) && found.range.start == found.range.end {
                    let content = self.buffer().line_content(line).expect("substitute line");
                    let Some(next) = content.next_boundary(found.range.end - start) else {
                        break;
                    };
                    at = start + next;
                    if at >= end {
                        break;
                    }
                    continue;
                }
                if let Some(original) = &original {
                    let begin = native_offset(original, found.range.start - start);
                    let finish = native_offset(original, found.range.end - start);
                    output.extend_from_slice(&bytes[copied..begin]);
                    match replacement.render(&found, &snapshot) {
                        Ok(text) => output.extend_from_slice(&text.to_bytes()),
                        Err(message) => return Err((plan, message)),
                    }
                    copied = finish;
                }
                matched = true;
                plan.matches += 1;
                previous_end = Some(found.range.end);
                if !options.global || found.range.end >= end {
                    break;
                }
                at = found.next_start(&snapshot).unwrap_or(end);
            }
            if matched {
                plan.lines += 1;
                plan.last_line = Some(line);
                if !options.count_only {
                    output.extend_from_slice(&bytes[copied..]);
                    plan.planned.push((line, ByteText::from_bytes(&output)));
                }
            }
        }
        Ok(plan)
    }

    pub(super) fn apply_substitute_plan(
        &mut self,
        lines: std::ops::Range<usize>,
        mut planned: Vec<(usize, ByteText)>,
        matches: usize,
        options: &SubstituteOptions,
    ) {
        let before = Pos {
            line: planned[0].0,
            byte: 0,
        };
        let substituted_lines = planned.len();
        let mut added = 0;
        let mut last = lines.start;
        if planned
            .iter()
            .all(|(_, text)| !text.as_str().contains('\n'))
        {
            // Without inserted lines, each row keeps its number, and the rows
            // become one batch equal to a transaction per row.
            last = planned.last().expect("substituted line").0;
            let replacements = planned
                .into_iter()
                .map(|(line, text)| rv_core::LineReplacement {
                    line,
                    text,
                    cursor_before: before,
                    cursor_after: Pos { line, byte: 0 },
                })
                .collect();
            self.with_context_marks(|buffer| {
                buffer.apply_line_replacements(replacements, UndoSave::Save)
            });
            planned = Vec::new();
        }
        for (line, text) in planned {
            let line = line + added;
            let start = self
                .buffer()
                .pos_to_byte(Pos { line, byte: 0 })
                .expect("changed line");
            let end = start
                + self
                    .buffer()
                    .line_content(line)
                    .expect("changed line")
                    .len_bytes();
            let inserted = text.as_str().bytes().filter(|c| *c == b'\n').count();
            last = line + inserted;
            let after = Pos {
                line: last,
                byte: 0,
            };
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: start..end,
                        text,
                    }],
                    mark_policy: MarkPolicy::Substitute,
                    undo_save: UndoSave::Save,
                    cursor_before: before,
                    cursor_after: after,
                })
            });
            added += inserted;
        }
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: lines.start,
                byte: 0,
            },
            Pos {
                line: lines.end + added - 1,
                byte: 0,
            },
        );
        self.global_beginline();
        self.buffers[id].set_change_mark(before);
        self.set_cursor(Pos {
            line: last,
            byte: 0,
        });
        self.finish_substitute_column(options.keep_end_column);
        self.record_global_substitute(matches, substituted_lines, None);
        if options.shows_reports()
            && self.global.is_none()
            && let Some(report) = self.substitute_report_message(
                matches,
                substituted_lines,
                self.current_input
                    .is_some_and(|input| input.source == crate::KeySource::Typed),
                false,
            )
        {
            self.report_substitute_message(report);
        }
        if options.print {
            self.report_substitute_line(options);
        }
        self.check_pcmark();
    }

    fn finish_substitute_column(&mut self, keep_end_column: bool) {
        let motion = if keep_end_column && self.global.is_none() {
            crate::Motion::LineEnd
        } else {
            crate::Motion::FirstNonBlank
        };
        self.execute_motion(motion, None);
    }
}

pub(super) fn lowercase_text(text: &ByteText) -> ByteText {
    convert_case_text(text, |c| case::Case::Lower.convert(c), false)
}
pub(super) fn operator_case_text(text: &ByteText, op: crate::Operator) -> ByteText {
    convert_case_text(
        text,
        |c| {
            let upper = case::Case::Upper.convert(c);
            let lower = case::Case::Lower.convert(c);
            if upper != c || c == '\u{df}' {
                if op == crate::Operator::Lowercase {
                    c
                } else {
                    upper
                }
            } else if lower != c && op != crate::Operator::Uppercase {
                lower
            } else {
                c
            }
        },
        op == crate::Operator::Uppercase,
    )
}
fn convert_case_text(text: &ByteText, convert: impl Fn(char) -> char, sharp_s: bool) -> ByteText {
    fn scalar(bytes: &[u8], at: usize) -> (u32, usize) {
        let first = bytes[at];
        let width = match first {
            0xc0..=0xdf => 2,
            0xe0..=0xef => 3,
            0xf0..=0xf7 => 4,
            0xf8..=0xfb => 5,
            0xfc..=0xfd => 6,
            _ => return (u32::from(first), 1),
        };
        if let Some(part) = bytes.get(at..at + width)
            && part[1..].iter().all(|byte| (0x80..=0xbf).contains(byte))
        {
            let mut value = u32::from(first & (0x7f >> width));
            for byte in &part[1..] {
                value = (value << 6) | u32::from(byte & 63);
            }
            return (value, width);
        }
        (u32::from(first), 1)
    }
    fn composing_width(bytes: &[u8], at: usize) -> usize {
        // No ASCII character is composing (the table starts above 0x7f), so
        // an ASCII byte followed by ASCII or the end stands alone.
        if bytes[at].is_ascii() && bytes.get(at + 1).is_none_or(u8::is_ascii) {
            return 1;
        }
        let mut width = scalar(bytes, at).1;
        while at + width < bytes.len() {
            let (next, length) = scalar(bytes, at + width);
            if !char::from_u32(next).is_some_and(rv_core::is_composing) {
                break;
            }
            width += length;
        }
        width
    }
    let mut bytes = text.to_bytes();
    let mut at = 0;
    let mut remaining = bytes.len();
    while remaining > 0 && at < bytes.len() {
        remaining = remaining.saturating_sub(composing_width(&bytes, at));
        let (before, width) = scalar(&bytes, at);
        if sharp_s && before == 0xdf {
            bytes.splice(at..at + width, b"SS".iter().copied());
            at += 2;
            continue;
        }
        let after = char::from_u32(before).map_or(before, |c| convert(c) as u32);
        if before != after {
            if before < 0x80 && after < 0x80 {
                // Native swapcharのASCII経路は元の先頭byteだけを書き換える。
                bytes[at] = after as u8;
            } else {
                let mut encoded = [0; 4];
                bytes.splice(
                    at..at + width,
                    char::from_u32(after)
                        .expect("converted scalar")
                        .encode_utf8(&mut encoded)
                        .bytes(),
                );
            }
        }
        at += composing_width(&bytes, at);
    }
    ByteText::from_bytes(&bytes)
}
