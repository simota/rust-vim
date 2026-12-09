use crate::{Editor, OptionValue};
use rv_core::{ByteText, Pos};

const SEARCH_COUNT_LIMIT: usize = 99;
const SEARCH_COUNT_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(40);
const SEARCH_COUNT_SPACE: usize = 12;

pub(super) enum SearchFailure {
    NotFound,
    Regex(rv_regex::Error),
    Error(String),
}
impl std::fmt::Display for SearchFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound => f.write_str("検索パターンが見つかりません"),
            Self::Regex(error) => error.fmt(f),
            Self::Error(error) => f.write_str(error),
        }
    }
}
impl From<String> for SearchFailure {
    fn from(error: String) -> Self {
        Self::Error(error)
    }
}
impl From<&str> for SearchFailure {
    fn from(error: &str) -> Self {
        Self::Error(error.into())
    }
}

struct SearchPositions<'a> {
    buffer: &'a rv_core::Buffer,
    line: Option<(usize, usize, usize)>,
}
type SearchCandidate = ((u8, usize, usize), Pos, std::ops::Range<usize>, Pos);
pub(super) struct SearchMatch {
    pub target: Pos,
    pub wrapped: bool,
    pub range: std::ops::Range<usize>,
    pub end: Pos,
    before_offset: Pos,
}
impl SearchPositions<'_> {
    fn at(&mut self, byte: usize) -> Pos {
        if let Some((start, end, line)) = self.line
            && (start..=end).contains(&byte)
        {
            return Pos {
                line,
                byte: byte - start,
            };
        }
        let pos = self.buffer.byte_to_pos(byte).expect("match position");
        let start = byte - pos.byte;
        self.line = Some((
            start,
            start
                + self
                    .buffer
                    .line_content(pos.line)
                    .expect("match line")
                    .len_bytes(),
            pos.line,
        ));
        pos
    }
    fn length(&self, line: usize) -> usize {
        if let Some((start, end, row)) = self.line
            && row == line
        {
            end - start
        } else {
            self.buffer
                .line_content(line)
                .expect("match line")
                .len_bytes()
        }
    }
}

impl Editor {
    pub(super) fn search_visual_range(&self) -> Option<std::ops::RangeInclusive<usize>> {
        self.search_visual_range_at(None)
    }
    pub(super) fn search_visual_range_at(
        &self,
        cursor: Option<Pos>,
    ) -> Option<std::ops::RangeInclusive<usize>> {
        let (a, b) = if let Some((mut a, mut b, kind)) = self.visual_selection() {
            b = cursor.unwrap_or(b);
            if kind == crate::VisualKind::Line {
                let first = a.line.min(b.line);
                let last = a.line.max(b.line);
                a = Pos {
                    line: first,
                    byte: 0,
                };
                b = Pos {
                    line: last,
                    byte: self.buffer().line_content(last)?.len_bytes(),
                };
            }
            (a, b)
        } else {
            (self.mark('<')?, self.mark('>')?)
        };
        let a = self.buffer().pos_to_byte(self.buffer().floor_pos(a))?;
        let b = self.buffer().pos_to_byte(self.buffer().floor_pos(b))?;
        Some(a.min(b)..=a.max(b))
    }

    /// Ex用の1始まりの行アドレス。検索履歴は失敗時も更新する。
    pub fn search_address(
        &mut self,
        pattern: &str,
        forward: bool,
        current: usize,
    ) -> Result<usize, String> {
        self.search_address_text(&pattern.into(), forward, current)
    }
    pub fn search_address_text(
        &mut self,
        pattern: &rv_core::ByteText,
        forward: bool,
        current: usize,
    ) -> Result<usize, String> {
        self.search_line_address(
            pattern,
            forward,
            current.min(i64::MAX as usize) as i64,
            false,
        )
    }
    pub fn search_address_with_messages_text(
        &mut self,
        pattern: &rv_core::ByteText,
        forward: bool,
        current: i64,
    ) -> Result<usize, String> {
        self.search_line_address(pattern, forward, current, true)
    }
    fn search_line_address(
        &mut self,
        pattern: &rv_core::ByteText,
        forward: bool,
        current: i64,
        messages: bool,
    ) -> Result<usize, String> {
        self.search_forward = forward;
        self.search_offset = Default::default();
        if !pattern.is_empty() {
            self.set_command_search_pattern(pattern.clone());
        }
        self.remember_search_slot();
        let pattern = self
            .search_pattern
            .as_ref()
            .ok_or("直前の検索がありません")?;
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = rv_regex::Regex::compile_text(
            pattern,
            rv_regex::CompileOptions {
                ignore_case: enabled("ignorecase"),
                smart_case: enabled("smartcase") && !self.search_no_smartcase,
                magic: self.search_pattern_magic,
                ..Default::default()
            },
        )
        .map_err(|error| error.to_string())?;
        let snapshot = self.buffer().snapshot();
        let total = self.buffer().line_count();
        let origin = (current.saturating_sub(1).max(0) as usize).min(total - 1);
        let wrap = enabled("wrapscan");
        let visual = self.search_visual_range();
        let line_start = |line| {
            self.buffer()
                .pos_to_byte(Pos { line, byte: 0 })
                .expect("line start")
        };
        // A forward search from a line ranks matches by how far after the
        // origin they start, so the scan begins at the origin and ends at the
        // first match there or after; only if none counts does it wrap to the
        // top, up to the origin. Matches found from a line's start are those
        // the whole scan finds there, because the scan restarts at each line.
        let bounded = self.address_search_bounded;
        let from_origin = bounded && forward && current > 0;
        let mut wrapped_pass = false;
        let mut start = if from_origin { line_start(origin) } else { 0 };
        let mut best = None;
        loop {
            while let Some(found) = regex
                .find(&snapshot, start, visual.clone())
                .map_err(|error| error.to_string())?
            {
                let consumed = self
                    .buffer()
                    .byte_to_pos(found.consumed.start)
                    .expect("match start")
                    .line;
                let reported = self
                    .buffer()
                    .byte_to_pos(found.range.start)
                    .expect("reported start")
                    .line;
                let candidate = if forward && current <= 0 {
                    (current == 0 || wrap).then_some((consumed, current < 0))
                } else if forward {
                    if consumed == origin && reported > origin {
                        Some((0, false))
                    } else if consumed > origin {
                        Some((consumed - origin, false))
                    } else if wrap {
                        Some((total - origin + consumed, true))
                    } else {
                        None
                    }
                } else if consumed <= origin && reported < origin {
                    Some((origin - consumed, false))
                } else if wrap && consumed >= origin {
                    Some((origin + total - consumed, true))
                } else {
                    None
                };
                if wrapped_pass && consumed >= origin {
                    break;
                }
                if let Some((rank, wrapped)) = candidate
                    && best.is_none_or(|(previous, _, _)| {
                        rank < previous || (!forward && rank == previous)
                    })
                {
                    best = Some((rank, reported + 1, wrapped));
                }
                // Later matches start further on and rank lower.
                if bounded && forward && (current <= 0 || wrapped_pass) && best.is_some()
                    || from_origin && best.is_some_and(|(_, _, wrapped)| !wrapped)
                {
                    break;
                }
                // 後方検索は同じ行の最後の一致を使う。前方の初行では、
                // 通常の一致を飛ばした後に別の一致が\zsで次行へ届く場合がある。
                let continue_line = reported == consumed && (!forward || consumed == origin);
                if continue_line {
                    if let Some((chunk, offset)) = snapshot.chunk_at_byte(found.range.start)
                        && let Some(c) = chunk[found.range.start - offset..].chars().next()
                    {
                        start = found.range.start + c.len_utf8();
                        continue;
                    }
                    break;
                }
                if consumed + 1 >= total {
                    break;
                }
                start = line_start(consumed + 1);
            }
            if !from_origin
                || wrapped_pass
                || origin == 0
                || !wrap
                || best.is_some_and(|(_, _, wrapped)| !wrapped)
            {
                break;
            }
            wrapped_pass = true;
            start = 0;
        }
        let (_, line, wrapped) = best.ok_or_else(|| "検索パターンが見つかりません".to_owned())?;
        if messages && wrapped {
            self.report_search_wrap(forward);
        }
        Ok(line)
    }
    pub fn remember_search_line_offset(&mut self, offset: Option<i64>) {
        self.search_offset = offset.map_or_else(SearchOffset::default, |amount| SearchOffset {
            line: true,
            end: false,
            amount,
        });
    }
    pub fn search_forward(&self) -> bool {
        self.search_forward
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct SearchOffset {
    line: bool,
    end: bool,
    amount: i64,
}
pub(super) fn parse_offset(text: &str) -> Result<(SearchOffset, &str), String> {
    let mut result = SearchOffset::default();
    let mut rest = text;
    match rest.as_bytes().first() {
        Some(b'e' | b's' | b'b') => {
            result.end = rest.starts_with('e');
            rest = &rest[1..];
        }
        Some(b'+' | b'-' | b'0'..=b'9') => result.line = true,
        _ => return Ok((result, rest)),
    }
    let sign = if rest.starts_with('-') { -1i64 } else { 1 };
    let signed = rest.starts_with(['+', '-']);
    if signed {
        rest = &rest[1..];
    }
    let length = rest.bytes().take_while(u8::is_ascii_digit).count();
    result.amount = if length > 0 {
        rest[..length]
            .parse::<i64>()
            .ok()
            .and_then(|n| n.checked_mul(sign))
            .ok_or("検索オフセットが大きすぎます")?
    } else if signed {
        sign
    } else {
        0
    };
    Ok((result, &rest[length..]))
}

#[derive(Clone, Copy)]
pub(super) struct SearchInput {
    pub forward: bool,
    pub op: Option<crate::Operator>,
    pub register: Option<crate::RegisterName>,
    pub count: Option<u32>,
    pub origin: Pos,
    pub ex_line_context: Option<i64>,
    pub topline: usize,
    pub top_screen_row: usize,
    pub desired_column: Option<crate::motion::Column>,
    pub after_completion_acknowledgement: bool,
    pub on_scrolled_screen: bool,
    pub preview_started: bool,
    pub last_preview_end: Option<Pos>,
}
impl Editor {
    pub fn keep_scrolled_screen_for_search(&mut self) {
        if let Some(search) = &mut self.search_input {
            search.on_scrolled_screen = !search.preview_started;
        }
    }

    pub(super) fn restore_search_origin(&mut self) {
        if let Some(input) = self.search_input {
            let pos = self.buffer().floor_pos(input.origin);
            let window = &mut self.windows[self.active_window];
            window.cursor = pos;
            window.ex_line_context = input.ex_line_context;
            window.topline = input.topline;
            window.top_screen_row = input.top_screen_row;
            window.desired_column = input.desired_column;
        }
    }
    pub(super) fn complete_search_input(
        &mut self,
        raw: &ByteText,
        input: SearchInput,
        wrapped_echo: Option<Vec<String>>,
    ) -> bool {
        self.save_search_change(raw);
        self.search_forward = input.forward;
        let before = self.windows[self.active_window].cursor;
        let mut position = before;
        let mut query = raw.clone();
        let mut forward = input.forward;
        let mut wrapped = None;
        let mut count_wrap = false;
        let continuing_output = self.continues_completion_acknowledgement();
        let mut diagnostic = None;
        let mut wrapped_diagnostic = None;
        let mut ordinary_diagnostic = None;
        let result = loop {
            let delimiter = if forward { '/' } else { '?' };
            let end =
                crate::search_pattern_end_with_magic(query.as_str(), 0, delimiter, self.magic());
            let pattern = query.slice(0..end.map_or(query.len(), |end| end - 1));
            let pattern =
                crate::normalize_search_pattern_text_with_magic(&pattern, forward, self.magic());
            if !pattern.is_empty() {
                self.set_command_search_pattern(pattern);
            }
            self.remember_search_slot();
            let rest = if !query.is_empty() {
                let suffix = end.map_or("", |end| &query.as_str()[end..]);
                match parse_offset(suffix) {
                    Ok((offset, rest)) => {
                        self.search_offset = offset;
                        rest
                    }
                    Err(error) => break Err(error),
                }
            } else {
                ""
            };
            match self.find_search_position(position, forward, input.count.unwrap_or(1)) {
                Ok(found) => {
                    count_wrap |= found.wrap_for_count(position, forward);
                    position = found.target;
                    if found.wrapped {
                        wrapped = Some(forward);
                    }
                }
                Err(error) => {
                    if input.on_scrolled_screen {
                        wrapped_diagnostic =
                            self.search_acknowledgement_diagnostics(&error, forward);
                        if matches!(error, SearchFailure::NotFound)
                            && self.option("wrapscan") == Some(&OptionValue::Bool(true))
                        {
                            wrapped = Some(forward);
                        }
                    } else if input.after_completion_acknowledgement {
                        diagnostic = self.search_acknowledgement_diagnostics(&error, forward);
                    } else if wrapped_echo.is_some() && !continuing_output {
                        wrapped_diagnostic =
                            self.search_acknowledgement_diagnostics(&error, forward);
                        if matches!(error, SearchFailure::NotFound)
                            && !self.short_message(b's')
                            && self.option("wrapscan") == Some(&OptionValue::Bool(true))
                        {
                            wrapped = Some(forward);
                        }
                    } else if !continuing_output
                        && !self.input_silent
                        && matches!(error, SearchFailure::NotFound | SearchFailure::Regex(_))
                    {
                        ordinary_diagnostic =
                            self.search_acknowledgement_diagnostics(&error, forward);
                    }
                    break Err(error.to_string());
                }
            }
            if let Some(next) = rest.strip_prefix(';') {
                let Some(delimiter) = next.chars().next().filter(|c| matches!(c, '/' | '?')) else {
                    break Err(if input.after_completion_acknowledgement {
                        "E386: Expected '?' or '/'  after ';'"
                    } else {
                        "検索の;の後には/か?が必要です"
                    }
                    .into());
                };
                forward = delimiter == '/';
                let at = next.as_ptr() as usize - query.as_str().as_ptr() as usize + 1;
                query = query.slice(at..query.len());
            } else {
                break Ok(position);
            }
        };
        if result.is_ok() && input.forward && input.ex_line_context.is_some_and(|line| line < 0) {
            wrapped = Some(true);
        }
        if self.shell_ack_command == Some(crate::command_line_echo::ShellAckCommand::RetainedSearch)
        {
            wrapped = None;
        }
        if result.is_err() {
            self.mark_shell_ack_command_failed();
        }
        let scrolled_output = (input.on_scrolled_screen
            && (result.is_ok() || wrapped_diagnostic.is_some()))
        .then(|| {
            let mut lines = wrapped_diagnostic.take().unwrap_or_default();
            if let Some(direction) = wrapped.filter(|_| !self.short_message(b's')) {
                lines.insert(0, self.search_wrap_message(direction).to_owned().into());
            }
            lines
        });
        let wrapped_output = wrapped_echo
            .filter(|_| {
                scrolled_output.is_none()
                    && !continuing_output
                    && (result.is_ok() || wrapped_diagnostic.is_some())
            })
            .map(|mut lines| {
                if let Some(diagnostic) = wrapped_diagnostic {
                    lines = diagnostic
                        .into_iter()
                        .map(|line| line.display().to_owned())
                        .collect();
                } else if !lines.is_empty() {
                    let room = ((lines.len() + 1) * usize::from(self.cols)).saturating_sub(1);
                    if let Some(displayed) = self.search_count_display(forward, room) {
                        let echo = crate::CommandLineEcho::message_echo(
                            &displayed,
                            "",
                            self.cols,
                            self.ambiwidth(),
                        );
                        lines = echo.physical_rows(self.cols).take(lines.len()).collect();
                    }
                }
                if let Some(direction) = wrapped.filter(|_| !self.short_message(b's')) {
                    lines.insert(
                        0,
                        self.search_wrap_message(direction)
                            .chars()
                            .take(usize::from(self.cols))
                            .collect(),
                    );
                }
                (
                    lines,
                    crate::history_output::HistoryBackground::capture(self),
                )
            });
        if scrolled_output.is_none()
            && wrapped_output.is_none()
            && let Ok(next) = result
            && (!continuing_output || self.continues_file_report())
        {
            let counted = !continuing_output && self.echo_search_count(next, forward, count_wrap);
            let reported_wrap = wrapped
                .filter(|_| !counted)
                .is_some_and(|forward| self.report_search_wrap(forward));
            if !continuing_output && !counted && !reported_wrap {
                self.echo_search_pattern(forward);
            }
        }
        let previous_line_count = self.buffer().line_count();
        let successful_yank = result.is_ok() && input.op == Some(crate::Operator::Yank);
        self.commit_search_result(before, result, input.op, input.register);
        if let Some(lines) = diagnostic {
            if !continuing_output && let [line] = lines.as_slice() {
                let mut echo = crate::CommandLineEcho::message_echo(
                    &line.display().into(),
                    "",
                    self.cols,
                    self.ambiwidth(),
                );
                echo.cursor = None;
                self.command_line_echo = Some(echo);
            }
            self.report_text_cursor_message_lines(lines);
        }
        self.check_pcmark();
        self.finish_change();
        if let Some(lines) = scrolled_output {
            self.show_scrolled_search_output(lines);
            return true;
        }
        if let Some((mut lines, background)) = wrapped_output {
            if self.mode() != crate::Mode::Insert
                && !(successful_yank && (self.message.is_some() || self.history_output.is_some()))
            {
                let line_count = self.buffer().line_count();
                let deleted_lines =
                    input.op == Some(crate::Operator::Delete) && line_count < previous_line_count;
                if deleted_lines
                    && self.global.is_none()
                    && let Some(report) =
                        self.line_delta_report(line_count as isize - previous_line_count as isize)
                {
                    lines.push(report);
                }
                self.show_wrapped_search_output(lines, background, deleted_lines);
            }
            return true;
        }
        if let Some(lines) = ordinary_diagnostic {
            self.report_search_failure(lines);
        }
        false
    }
    fn search_acknowledgement_diagnostics(
        &self,
        error: &SearchFailure,
        forward: bool,
    ) -> Option<Vec<crate::MessageLine>> {
        match error {
            SearchFailure::NotFound => {
                let wrapscan = self.option("wrapscan") == Some(&OptionValue::Bool(true));
                let prefix = if wrapscan {
                    "E486: Pattern not found: "
                } else if forward {
                    "E385: search hit BOTTOM without match for: "
                } else {
                    "E384: search hit TOP without match for: "
                };
                let mut bytes = prefix.as_bytes().to_vec();
                bytes.extend(self.search_pattern.as_ref()?.to_bytes());
                let mut lines = Vec::new();
                if wrapscan && self.continues_file_report() && !self.short_message(b's') {
                    lines.push(self.search_wrap_message(forward).to_owned().into());
                }
                lines.push(crate::format_native_message(&bytes, false));
                Some(lines)
            }
            SearchFailure::Error(_) if self.search_pattern.is_none() => {
                let mut lines: Vec<_> = self
                    .completed_command_line_echo()
                    .into_iter()
                    .flat_map(|echo| echo.physical_rows(self.cols))
                    .map(Into::into)
                    .collect();
                lines.push("E35: No previous regular expression".to_owned().into());
                Some(lines)
            }
            SearchFailure::Regex(error) => error
                .native_message()
                .map(|message| vec![message.to_owned().into()]),
            SearchFailure::Error(_) => None,
        }
    }
    pub(super) fn repeat_search(
        &mut self,
        reverse: bool,
        count: Option<u32>,
        op: Option<crate::Operator>,
        register: Option<crate::RegisterName>,
    ) {
        self.execute_search(self.search_forward != reverse, count, op, register);
    }
    fn execute_search(
        &mut self,
        forward: bool,
        count: Option<u32>,
        op: Option<crate::Operator>,
        register: Option<crate::RegisterName>,
    ) {
        self.resume_search_highlights();
        let before = self.windows[self.active_window].cursor;
        let start = self.search_start_override.take().unwrap_or(before);
        self.remember_search_slot();
        let mut result = self.find_search_position(start, forward, count.unwrap_or(1));
        if forward
            && self.ex_current_line() < 0
            && let Ok(found) = result.as_mut()
        {
            found.wrapped = true;
        }
        if let Ok(found) = &result
            && !found.wrapped
            && !self.search_offset.line
            && self.normal_search_position(found.target) == start
        {
            self.set_pcmark();
            result =
                self.find_search_position(start, forward, count.unwrap_or(1).saturating_add(1));
        }
        if let Ok(found) = &result
            && !self.echo_search_count(found.target, forward, found.wrap_for_count(before, forward))
            && (!found.wrapped || !self.report_search_wrap(forward))
        {
            self.echo_search_pattern(forward);
        }
        let diagnostic = result.as_ref().err().and_then(|error| {
            if self.input_silent {
                return None;
            }
            match error {
                SearchFailure::Error(_) if self.search_pattern.is_none() => Some(vec![
                    "E35: No previous regular expression".to_owned().into(),
                ]),
                _ => self.search_acknowledgement_diagnostics(error, forward),
            }
        });
        self.commit_search_result(
            before,
            result
                .map(|found| found.target)
                .map_err(|error| error.to_string()),
            op,
            register,
        );
        if let Some(lines) = diagnostic {
            self.report_search_failure(lines);
        }
    }
    fn report_search_failure(&mut self, lines: Vec<crate::MessageLine>) {
        if let [line] = lines.as_slice()
            && self.ambiwidth().width(line.display()) < usize::from(self.message_footer_columns())
        {
            self.report_text_cursor_message_lines(lines);
        } else {
            self.show_message_output_lines(lines);
        }
    }
    fn search_display_pattern(&self, forward: bool) -> Option<(&'static str, ByteText)> {
        let mut pattern = self.search_pattern.clone()?;
        let delimiter = if forward { "/" } else { "?" };
        let offset = self.search_offset;
        let suffix = if offset.line {
            format!("{delimiter}+{}", offset.amount)
        } else if offset.end && offset.amount == 0 {
            format!("{delimiter}e")
        } else if offset.amount != 0 {
            let unit = if offset.end { 'e' } else { 's' };
            format!("{delimiter}{unit}{:+}", offset.amount)
        } else {
            String::new()
        };
        pattern.push_text(&suffix.into());
        Some((delimiter, pattern))
    }
    fn echo_search_pattern(&mut self, forward: bool) {
        if self.input_silent {
            return;
        }
        let Some((delimiter, pattern)) = self.search_display_pattern(forward) else {
            return;
        };
        let mut message = ByteText::from(delimiter);
        message.push_text(&pattern);
        let room = usize::from(self.cols.saturating_sub(1));
        let mut bytes = message.to_bytes();
        let truncated = !pattern.has_raw_bytes()
            && crate::native_message::native_file_message_width(&bytes, self.ambiwidth()) > room;
        if truncated {
            bytes.push(b' ');
            let shown = crate::truncate_native_message(&bytes, room, self.ambiwidth());
            let mut echo =
                crate::CommandLineEcho::message_echo(&shown, "", self.cols, self.ambiwidth());
            echo.cursor = None;
            self.command_line_echo = Some(echo);
            return;
        }
        if pattern.has_raw_bytes()
            && let Some(echo) = self.command_line_echo.as_mut()
        {
            echo.repaint_message(&message, self.cols);
            echo.cursor = None;
            return;
        }
        let mut echo = crate::CommandLineEcho::snapshot_text_with_ambiwidth(
            delimiter,
            &pattern,
            self.cols,
            self.ambiwidth(),
        );
        echo.cursor = None;
        self.command_line_echo = Some(echo);
    }
    fn echo_search_count(&mut self, position: Pos, forward: bool, wrapped: bool) -> bool {
        if self.input_silent || self.short_message(b'S') {
            return false;
        }
        let Some(count) = self.search_count(position) else {
            return false;
        };
        let indicator = if wrapped && !self.short_message(b's') {
            format!("W {count}")
        } else {
            count
        };
        let room = usize::from(self.message_footer_columns()).saturating_sub(1);
        let Some(displayed) = self.search_count_display(forward, room) else {
            return false;
        };
        let displayed = displayed.to_bytes();
        let mut message = displayed[..displayed.len().saturating_sub(indicator.len())].to_vec();
        message.extend_from_slice(indicator.as_bytes());
        let mut echo = crate::CommandLineEcho::message_echo(
            &ByteText::from_bytes(&message),
            "",
            self.cols,
            self.ambiwidth(),
        );
        echo.cursor = None;
        self.command_line_echo = Some(echo);
        true
    }
    fn search_count_display(&self, forward: bool, room: usize) -> Option<ByteText> {
        let (delimiter, pattern) = self.search_display_pattern(forward)?;
        let mut message = delimiter.as_bytes().to_vec();
        message.extend(pattern.to_bytes());
        message.resize(
            room.saturating_sub(1)
                .max(message.len() + SEARCH_COUNT_SPACE + 1),
            b' ',
        );
        Some(crate::truncate_native_message(
            &message,
            room,
            self.ambiwidth(),
        ))
    }

    fn search_count(&self, position: Pos) -> Option<String> {
        let regex = self.compile_search_pattern().ok()?;
        let snapshot = self.buffer().snapshot();
        let visual = self.search_visual_range();
        let position = self.buffer().pos_to_byte(position)?;
        let started = std::time::Instant::now();
        let mut positions = SearchPositions {
            buffer: self.buffer(),
            line: None,
        };
        let skip_overlapping = self.cpoptions_contains(b'c');
        let mut start = 0;
        let mut current = 0;
        let mut total = 0;
        while let Some(found) = regex.find(&snapshot, start, visual.clone()).ok()? {
            if started.elapsed() >= SEARCH_COUNT_TIMEOUT {
                return (current > 0).then(|| "[?/??]".into());
            }
            total += 1;
            if found.range.start <= position {
                current = total;
            }
            if total > SEARCH_COUNT_LIMIT {
                break;
            }
            let consumed = positions.at(found.consumed.start).line;
            let capture_end = found.groups[0].as_ref().expect("whole capture").end;
            let single_line = positions.at(found.range.start).line == consumed
                && positions.at(capture_end).line == consumed;
            let Some(next) = self.next_search_match_start(
                &found,
                &snapshot,
                consumed,
                single_line,
                skip_overlapping,
            ) else {
                break;
            };
            start = next;
        }
        let bounded = |value: usize| {
            if value > SEARCH_COUNT_LIMIT {
                format!(">{SEARCH_COUNT_LIMIT}")
            } else {
                value.to_string()
            }
        };
        (current > 0).then(|| format!("[{}/{}]", bounded(current), bounded(total)))
    }
    fn report_search_wrap(&mut self, forward: bool) -> bool {
        if self.short_message(b's') {
            return false;
        }
        let message = self.search_wrap_message(forward);
        if self.short_message(b'T') && !self.continues_completion_acknowledgement() {
            let trimmed = crate::truncate_native_message(
                message.as_bytes(),
                usize::from(self.message_footer_columns().saturating_sub(1)),
                self.ambiwidth(),
            );
            self.report_text_cursor_message_lines(vec![crate::MessageLine::new(
                message.as_bytes().to_vec(),
                trimmed.as_str().to_owned(),
            )]);
        } else {
            self.report_text_cursor_message(message.into());
        }
        true
    }
    fn search_wrap_message(&self, forward: bool) -> &'static str {
        let message = if forward {
            "search hit BOTTOM, continuing at TOP"
        } else {
            "search hit TOP, continuing at BOTTOM"
        };
        if self.file_report_search_overwrites_report() {
            message.get(..usize::from(self.cols)).unwrap_or(message)
        } else {
            message
        }
    }
    pub(super) fn normal_search_position(&self, mut pos: Pos) -> Pos {
        let line = self.buffer().line_content(pos.line).expect("match line");
        pos.byte = pos
            .byte
            .min(line.previous_boundary(line.len_bytes()).unwrap_or(0));
        self.buffer().floor_pos(pos)
    }
    fn commit_search_result(
        &mut self,
        before: Pos,
        result: Result<Pos, String>,
        op: Option<crate::Operator>,
        register: Option<crate::RegisterName>,
    ) {
        self.last_motion_kind = if self.search_offset.line {
            crate::MotionKind::Linewise
        } else if self.search_offset.end {
            crate::MotionKind::Inclusive
        } else {
            crate::MotionKind::Exclusive
        };
        match result {
            Err(error) => {
                self.message = Some(error);
                self.cancel_change();
            }
            Ok(mut next) => {
                self.clear_ex_line_context();
                self.set_pcmark();
                if let Some(op) = op {
                    if let Some(result) = crate::operator_motion::normalize(
                        self.buffer(),
                        before,
                        next,
                        self.last_motion_kind,
                        op,
                    ) {
                        self.last_motion_kind = result.kind;
                        self.operate_range(op, result, register, true);
                    } else {
                        self.cancel_change();
                    }
                } else {
                    if !matches!(self.mode, crate::Mode::Visual { .. }) {
                        let line = self.buffer().line_content(next.line).expect("match line");
                        next.byte = next
                            .byte
                            .min(line.previous_boundary(line.len_bytes()).unwrap_or(0));
                    }
                    self.set_cursor(next);
                }
            }
        }
    }
    fn shift_search_position(&self, mut position: Pos, amount: i128) -> (Pos, i8) {
        let mut remaining = amount.unsigned_abs();
        while remaining > 0 {
            let line = self
                .buffer()
                .line_content(position.line)
                .expect("offset line");
            if amount > 0 {
                for (at, _) in line.graphemes().filter(|(at, _)| *at > position.byte) {
                    remaining -= 1;
                    if remaining == 0 {
                        position.byte = at;
                        return (position, 0);
                    }
                }
                if position.line + 1 >= self.buffer().line_count() {
                    position.byte = line.len_bytes();
                    return (position, 1);
                }
                position.line += 1;
                position.byte = 0;
                remaining -= 1;
            } else {
                let before = line
                    .graphemes()
                    .take_while(|(at, _)| *at < position.byte)
                    .count();
                if remaining <= before as u128 {
                    position.byte = line
                        .graphemes()
                        .nth(before - remaining as usize)
                        .expect("offset character")
                        .0;
                    return (position, 0);
                }
                remaining -= before as u128;
                position.byte = 0;
                if position.line == 0 {
                    return (position, -1);
                }
                position.line -= 1;
                position.byte = self
                    .buffer()
                    .line_content(position.line)
                    .expect("previous line")
                    .graphemes()
                    .last()
                    .map_or(0, |(at, _)| at);
                remaining -= 1;
            }
        }
        (position, 0)
    }
    fn find_search_position(
        &self,
        position: Pos,
        forward: bool,
        count: u32,
    ) -> Result<SearchMatch, SearchFailure> {
        self.find_search_match(position, forward, count, false, &mut || false)
    }
    fn compile_search_pattern(&self) -> Result<rv_regex::Regex, SearchFailure> {
        let pattern = self
            .search_pattern
            .as_ref()
            .ok_or("直前の検索がありません")?;
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        rv_regex::Regex::compile_text(
            pattern,
            rv_regex::CompileOptions {
                ignore_case: enabled("ignorecase"),
                smart_case: enabled("smartcase") && !self.search_no_smartcase,
                magic: self.search_pattern_magic,
                ..Default::default()
            },
        )
        .map_err(SearchFailure::Regex)
    }
    fn next_search_match_start(
        &self,
        found: &rv_regex::Match,
        snapshot: &rv_core::Snapshot,
        consumed: usize,
        single_line: bool,
        skip_overlapping: bool,
    ) -> Option<usize> {
        if single_line {
            if skip_overlapping && !found.range.is_empty() {
                return found.next_start(snapshot);
            }
            return found.next_overlapping_start(snapshot);
        }
        self.buffer().pos_to_byte(Pos {
            line: consumed + 1,
            byte: 0,
        })
    }
    pub(super) fn find_search_match(
        &self,
        mut position: Pos,
        forward: bool,
        count: u32,
        preview: bool,
        cancelled: &mut dyn FnMut() -> bool,
    ) -> Result<SearchMatch, SearchFailure> {
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = self.compile_search_pattern()?;
        let snapshot = self.buffer().snapshot();
        let visual = self.search_visual_range();
        let wrap = enabled("wrapscan");
        let total = self.buffer().line_count();
        let mut outside = 0;
        if !self.search_offset.line && self.search_offset.amount != 0 {
            (position, outside) =
                self.shift_search_position(position, -i128::from(self.search_offset.amount));
        }
        let mut wrapped = false;
        let skip_overlapping_matches = self.cpoptions_contains(b'c');
        let byte = self.buffer().pos_to_byte(position).unwrap_or(0);
        let mut selected = byte..byte;
        let mut selected_end = position;
        for _ in 0..count {
            let line = self
                .buffer()
                .line_content(position.line)
                .expect("search origin line");
            let cluster_end = line
                .next_boundary(line.floor_boundary(position.byte))
                .unwrap_or(line.len_bytes());
            let start_width = if self.search_offset.end {
                cluster_end.saturating_sub(position.byte).max(1)
            } else {
                1
            };
            // Matches are visited in buffer order, and a scan begun at a line
            // start meets exactly the matches a scan from byte 0 meets on that
            // line and after it. A forward rank-0 match lies on the origin
            // line or later, so the first window starts there; without one,
            // the earliest wrap candidate is the first match from the top.
            // Backward windows grow toward the top until one holds a rank-0
            // match, which is then also the closest one before the origin.
            let mut window_line = if outside == 0 && !full_scan_for_test() {
                position.line
            } else {
                0
            };
            let best = loop {
                let mut best: Option<SearchCandidate> = None;
                let wrap_scan = forward
                    && outside == 0
                    && window_line == 0
                    && position.line > 0
                    && !full_scan_for_test();
                let mut start = if window_line == 0 {
                    0
                } else {
                    self.buffer()
                        .pos_to_byte(Pos {
                            line: window_line,
                            byte: 0,
                        })
                        .expect("search window line")
                };
                // A partial backward window and the wrap scan only use
                // matches that start on or before the origin line.
                let limit = (wrap_scan || (!forward && window_line > 0)).then(|| {
                    self.buffer()
                        .pos_to_byte(Pos {
                            line: position.line + 1,
                            byte: 0,
                        })
                        .map_or(snapshot.len_bytes(), |next| next - 1)
                });
                let mut index = 0;
                let mut positions = SearchPositions {
                    buffer: self.buffer(),
                    line: None,
                };
                while !cancelled() {
                    let found = match limit {
                        Some(limit) => regex.find_limited(&snapshot, start, visual.clone(), limit),
                        None => regex.find(&snapshot, start, visual.clone()),
                    };
                    let Some(found) = found.map_err(|e| e.to_string())? else {
                        break;
                    };
                    let consumed = positions.at(found.consumed.start).line;
                    let reported = positions.at(found.range.start);
                    let captured_end = found.groups[0].as_ref().expect("whole capture").end;
                    let mut end_pos = positions.at(captured_end);
                    // Native reports an oversized literal end as a column on the
                    // matched line, even if that column is beyond its physical EOL.
                    end_pos.byte += found.range.end - captured_end;
                    let target = if self.search_offset.end && !preview && !found.range.is_empty() {
                        if captured_end < found.range.end {
                            Pos {
                                line: end_pos.line,
                                byte: end_pos.byte - 1,
                            }
                        } else {
                            let (chunk, offset) = snapshot
                                .chunk_at_byte(captured_end - 1)
                                .expect("match end chunk");
                            let mut at = captured_end - 1 - offset;
                            while !chunk.is_char_boundary(at) {
                                at -= 1;
                            }
                            positions.at(offset + at)
                        }
                    } else {
                        reported
                    };
                    if !forward
                        && outside == 0
                        && consumed > position.line
                        && best.as_ref().is_some_and(|(rank, _, _, _)| rank.0 == 0)
                    {
                        break;
                    }
                    // Past the origin only wrap candidates remain. They matter
                    // only when no window has a rank-0 match, and then the
                    // final window from the top collects them.
                    if !forward && window_line > 0 && consumed > position.line {
                        break;
                    }
                    let mut compared = reported;
                    if forward
                        && compared.byte == positions.length(reported.line)
                        && compared.byte > 0
                    {
                        compared.byte -= 1;
                    }
                    if forward
                        && compared.line == position.line
                        && compared.byte > position.byte
                        && compared.byte < cluster_end
                    {
                        compared.byte = position.byte;
                    }
                    let compare = if self.search_offset.end {
                        (end_pos.line as i128, end_pos.byte as i128 - 1)
                    } else {
                        (compared.line as i128, compared.byte as i128)
                    };
                    let after = compare
                        >= (
                            position.line as i128,
                            position.byte as i128 + start_width as i128,
                        );
                    let before = if self.search_offset.end {
                        compare < (position.line as i128, position.byte as i128)
                    } else {
                        (reported.line, reported.byte) < (position.line, position.byte)
                    };
                    let rank = if outside != 0 {
                        if (forward && outside < 0) || (!forward && outside > 0) {
                            Some((
                                0,
                                if forward { consumed } else { total - consumed },
                                if forward { index } else { usize::MAX - index },
                            ))
                        } else if wrap {
                            Some((
                                1,
                                if forward { consumed } else { total - consumed },
                                if forward { index } else { usize::MAX - index },
                            ))
                        } else {
                            None
                        }
                    } else if forward {
                        if consumed == position.line && after {
                            Some((0, 0, index))
                        } else if consumed > position.line {
                            Some((0, consumed - position.line, index))
                        } else if wrap {
                            Some((1, consumed, index))
                        } else {
                            None
                        }
                    } else if consumed <= position.line && before {
                        Some((0, position.line - consumed, usize::MAX - index))
                    } else if wrap && consumed >= position.line {
                        Some((1, total - consumed, usize::MAX - index))
                    } else {
                        None
                    };
                    if let Some(rank) = rank
                        && best
                            .as_ref()
                            .is_none_or(|(previous, _, _, _)| rank < *previous)
                    {
                        best = Some((
                            rank,
                            target,
                            found.groups[0].clone().expect("whole capture"),
                            end_pos,
                        ));
                    }
                    if forward && best.as_ref().is_some_and(|(rank, _, _, _)| rank.0 == 0) {
                        break;
                    }
                    // The earlier window found no rank-0 match, so the first
                    // candidate from the top has the smallest wrap rank.
                    if wrap_scan && best.is_some() {
                        break;
                    }
                    index += 1;
                    let single_line = reported.line == consumed && end_pos.line == consumed;
                    let Some(next) = self.next_search_match_start(
                        &found,
                        &snapshot,
                        consumed,
                        single_line,
                        skip_overlapping_matches,
                    ) else {
                        break;
                    };
                    start = next;
                }
                if cancelled() {
                    return Err("検索を取り消しました".into());
                }
                if window_line == 0 || best.as_ref().is_some_and(|(rank, _, _, _)| rank.0 == 0) {
                    break best;
                }
                window_line = if forward {
                    // Without wrapscan, nothing before the origin line ranks.
                    if !wrap {
                        break None;
                    }
                    0
                } else {
                    let distance = (position.line - window_line).max(1) * 2;
                    position.line.saturating_sub(distance)
                };
            };
            let (rank, next, range, end) = best.ok_or(SearchFailure::NotFound)?;
            selected = range;
            selected_end = end;
            wrapped |= rank.0 == 1;
            position = next;
            outside = 0;
        }
        let before_offset = position;
        if !preview && self.search_offset.line {
            position.line = (position.line as i128 + i128::from(self.search_offset.amount))
                .clamp(0, (total - 1) as i128) as usize;
            position.byte = 0;
        } else if !preview && self.search_offset.amount != 0 {
            position = self
                .shift_search_position(position, i128::from(self.search_offset.amount))
                .0;
        }
        Ok(SearchMatch {
            target: position,
            wrapped,
            range: selected,
            end: selected_end,
            before_offset,
        })
    }
}

#[cfg(test)]
thread_local! {
    static FULL_SCAN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
/// Tests compare the windowed scan against one scan from the buffer start.
fn full_scan_for_test() -> bool {
    #[cfg(test)]
    {
        FULL_SCAN.with(std::cell::Cell::get)
    }
    #[cfg(not(test))]
    {
        false
    }
}

impl SearchMatch {
    fn wrap_for_count(&self, origin: Pos, forward: bool) -> bool {
        let origin = (origin.line, origin.byte);
        let found = (self.before_offset.line, self.before_offset.byte);
        if forward {
            found < origin
        } else {
            found > origin
        }
    }
}

#[cfg(test)]
mod window_tests {
    use super::FULL_SCAN;
    use crate::{Editor, Event, Key, OptionValue};

    fn run(
        text: &str,
        cursor: (usize, usize),
        wrap: bool,
        cpo_c: bool,
        keys: &str,
        full: bool,
    ) -> String {
        FULL_SCAN.with(|flag| flag.set(full));
        let mut e = Editor::with_text(text.into());
        e.set_option("ws", OptionValue::Bool(wrap)).unwrap();
        if !cpo_c {
            e.set_option("cpo", OptionValue::Str("aABeFs".into()))
                .unwrap();
        }
        e.set_cursor(rv_core::Pos {
            line: cursor.0,
            byte: cursor.1,
        });
        for c in keys.chars() {
            e.handle(Event::Key(match c {
                '\r' => Key::Enter,
                c => Key::Char(c),
            }));
        }
        FULL_SCAN.with(|flag| flag.set(false));
        format!("{:?} {:?}", e.cursor(), e.message())
    }

    #[test]
    fn windowed_search_matches_a_scan_from_the_top() {
        let lines = [
            "",
            "a",
            "ab",
            "b a",
            "ba ab",
            "aab\tb",
            "あa",
            "a\u{301}b",
            "bbb",
            "a b a b",
        ];
        let patterns = [
            "a",
            "ab",
            "\\<a",
            "b$",
            "^a",
            "a\\nb",
            "\\n",
            "a\\zsb",
            "\\(a\\|b\\)\\{2}",
            "x",
            ".",
            "\\_s",
            "b\\_.*a",
            "\\%V",
            "$",
            "^",
            "a\\ze ",
        ];
        let offsets = ["", "/e", "/e-1", "/s+1", "/b-2", "/+1", "/-1", "/e+3"];
        let mut seed = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = |limit: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % limit as u64) as usize
        };
        for _ in 0..3000 {
            let count = 1 + next(12);
            let text: Vec<&str> = (0..count).map(|_| lines[next(lines.len())]).collect();
            let line = next(count);
            let byte = text[line]
                .char_indices()
                .map(|(at, _)| at)
                .nth(next(text[line].chars().count().max(1)))
                .unwrap_or(0);
            let pattern = patterns[next(patterns.len())];
            let offset = offsets[next(offsets.len())];
            let direction = if next(2) == 0 { '/' } else { '?' };
            let repeat = ["", "n", "N", "2n", "3N"][next(5)];
            let prefix = ["", "2", "3"][next(3)];
            let keys = format!(
                "{prefix}{direction}{pattern}{}\r{repeat}",
                offset.replace('/', &direction.to_string())
            );
            let text = text.join("\n");
            let wrap = next(4) > 0;
            let cpo_c = next(3) > 0;
            assert_eq!(
                run(&text, (line, byte), wrap, cpo_c, &keys, false),
                run(&text, (line, byte), wrap, cpo_c, &keys, true),
                "{text:?} {line}:{byte} {keys:?} wrap={wrap} cpo_c={cpo_c}"
            );
        }
    }
}
