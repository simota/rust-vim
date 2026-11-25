use crate::readonly_warning::ReadonlyPreview;
use crate::{BufferId, Editor, Effect, MessageAcknowledgement, QueuedKey, RequestId};
use rv_core::{HistoryChange, IoError};

pub(super) struct HistoryCounts {
    old: isize,
    new: isize,
    backwards: bool,
    ex: bool,
    background: ReadonlyPreview,
}
impl HistoryCounts {
    pub(super) fn new(editor: &Editor, ex: bool) -> Self {
        Self {
            old: -isize::from(editor.buffer().is_empty_buffer()),
            new: 0,
            backwards: true,
            ex,
            background: editor.capture_readonly_background(),
        }
    }
    pub(super) fn prefer_absolute_header(&mut self, editor: &Editor) {
        if let (Some(next), Some(current)) = (
            editor.buffer().undo_header(true),
            editor.buffer().undo_header(false),
        ) && next.sequence != current.sequence
        {
            self.backwards = false;
        }
    }
    pub(super) fn add(&mut self, change: &HistoryChange) {
        self.old = self.old.wrapping_add(change.lines_before as isize);
        self.new = self.new.wrapping_add(change.lines_after as isize);
        if !change.backwards {
            self.backwards = false;
        }
    }
}

pub(super) struct HistoryReport {
    prefix: String,
    text: Option<String>,
    waiting_message: Option<String>,
    timestamp: Option<isize>,
    now: isize,
    request: Option<RequestId>,
    announced: bool,
    buffer: BufferId,
    after: rv_core::ByteText,
    input: Option<QueuedKey>,
    silent: bool,
    readonly: Option<bool>,
    activated: bool,
    continuing: bool,
    extra: Vec<crate::MessageLine>,
    before: Vec<crate::MessageLine>,
    background: ReadonlyPreview,
    range_background: Option<crate::history_output::HistoryBackground>,
}
impl Editor {
    pub(super) fn attach_range_history_report(
        &mut self,
        mut questions: Vec<crate::MessageLine>,
        background: crate::history_output::HistoryBackground,
    ) {
        let report = self.history_report.as_mut().expect("range history report");
        questions.append(&mut report.before);
        report.before = questions;
        report.range_background = Some(background);
    }
    pub(super) fn show_history_counts(&mut self, mut counts: HistoryCounts) {
        if self.input_silent
            || self.global.is_some()
            || (counts.ex && self.ex_silence() != crate::ExSilence::Inherit)
        {
            return;
        }
        if self.buffer().is_empty_buffer() {
            counts.new = counts.new.wrapping_sub(1);
        }
        let delta = counts.old.wrapping_sub(counts.new);
        let (number, word) = match delta {
            -1 => (delta, "more line"),
            value if value < 0 => (value, "more lines"),
            1 => (delta, "line less"),
            value if value > 1 => (value, "fewer lines"),
            _ => (
                counts.new,
                if counts.new == 1 { "change" } else { "changes" },
            ),
        };
        let header = self.buffer().undo_header(counts.backwards);
        let prefix = format!(
            "{} {word}; {} #{}  ",
            number.unsigned_abs(),
            if counts.backwards { "before" } else { "after" },
            header.map_or(0, |header| header.sequence)
        );
        self.prepare_history_report(
            prefix,
            header.map(|header| header.timestamp),
            counts.ex,
            counts.background,
        );
    }
    pub(super) fn report_history_boundary(&mut self, backwards: bool, ex: bool) {
        if self.input_silent || (ex && self.ex_silence() != crate::ExSilence::Inherit) {
            return;
        }
        let text = if backwards {
            "Already at oldest change"
        } else {
            "Already at newest change"
        };
        if self.global.is_some() {
            self.record_global_history_message(text.into());
        } else {
            self.prepare_history_report(text.into(), None, ex, self.capture_readonly_background());
        }
    }
    fn prepare_history_report(
        &mut self,
        prefix: String,
        timestamp: Option<isize>,
        ex: bool,
        mut background: ReadonlyPreview,
    ) {
        let mut before = Vec::new();
        let mut readonly = None;
        let mut range_background = None;
        if let Some(mut previous) = self.history_report.take() {
            before.append(&mut previous.before);
            if let Some(text) = previous.text {
                before.push(text.into());
            }
            before.append(&mut previous.extra);
            if !ex {
                before.pop();
            }
            readonly = previous.readonly;
            range_background = previous.range_background;
            if !before.is_empty() || readonly.is_some() {
                background = previous.background;
            }
        }
        if readonly.is_some() {
            self.message_acknowledgement = None;
            self.readonly_history_lines = None;
        }
        let age = timestamp.map(|timestamp| self.clock.wrapping_sub(timestamp));
        let text = match age {
            None => Some(prefix.clone()),
            Some(age) if age < 100 => Some(format!(
                "{prefix}{age} {} ago",
                if age == 1 { "second" } else { "seconds" }
            )),
            Some(_) => None,
        };
        let request = if text.is_none() {
            self.next_request = self
                .next_request
                .checked_add(1)
                .expect("request ID overflow");
            Some(RequestId(self.next_request))
        } else {
            None
        };
        let waiting_message = self.message.clone();
        if text.is_some() {
            self.message = text.clone();
        }
        self.history_report = Some(HistoryReport {
            prefix,
            text,
            waiting_message,
            timestamp,
            now: self.clock,
            request,
            announced: false,
            buffer: self.windows[self.active_window].buffer,
            after: "".into(),
            input: self.current_input,
            silent: self.input_silent,
            readonly,
            activated: false,
            continuing: false,
            extra: Vec::new(),
            before,
            background,
            range_background,
        });
    }
    /// 古い時刻だけRootへ委ね、bar末尾の所有をformatterの応答まで保持する。
    pub fn take_history_report_effect(&mut self, after: &str) -> Option<Effect> {
        self.take_history_report_effect_text(&after.into())
    }
    pub fn take_history_report_effect_text(&mut self, after: &rv_core::ByteText) -> Option<Effect> {
        let report = self.history_report.as_mut()?;
        let request = report.request?;
        if report.announced {
            return None;
        }
        report.announced = true;
        report.after = after.into();
        Some(Effect::FormatHistoryTimes {
            request,
            now: report.now,
            timestamps: vec![report.timestamp.expect("dated report")],
        })
    }
    pub(super) fn history_report_is_request(&self, request: RequestId) -> bool {
        self.history_report
            .as_ref()
            .is_some_and(|report| report.request == Some(request))
    }
    pub(super) fn history_report_blocks_input(&self) -> bool {
        self.history_report.as_ref().is_some_and(|report| {
            report.request.is_some()
                && (report.readonly.is_some()
                    || !report.after.is_empty()
                    || !report.before.is_empty())
        })
    }
    pub(super) fn history_report_is_pending(&self) -> bool {
        self.history_report
            .as_ref()
            .is_some_and(|report| report.request.is_some())
    }
    pub(super) fn retain_history_message(&self) -> bool {
        self.history_report.as_ref().is_some_and(|report| {
            let owned = report
                .text
                .as_deref()
                .is_none_or(|text| self.message.as_deref() == Some(text));
            report.readonly.is_some()
                || (owned
                    && (report.continuing
                        || self
                            .current_input
                            .is_some_and(|input| input.source != crate::KeySource::Typed)))
        })
    }
    pub(super) fn clear_history_report(&mut self) {
        if self
            .history_report
            .take()
            .is_some_and(|report| report.readonly.is_some())
        {
            self.readonly_message_preview = None;
            self.message_acknowledgement = None;
        }
        self.readonly_history_lines = None;
    }
    pub(super) fn restore_history_report_message(&mut self) {
        if let Some(text) = self
            .history_report
            .as_ref()
            .and_then(|report| report.text.clone())
        {
            self.message = Some(text);
        }
    }
    pub(super) fn attach_readonly_history_report(
        &mut self,
        background: ReadonlyPreview,
        interrupted: bool,
    ) {
        if let Some(report) = self.history_report.as_mut() {
            report.readonly = Some(interrupted);
            self.readonly_message_preview = Some(background);
        }
    }
    pub(super) fn activate_history_report(&mut self) {
        if self.pending_readonly.is_some()
            || !self.normal_frames.is_empty()
            || self.global.is_some()
            || self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_shell.is_some()
        {
            return;
        }
        if self
            .input
            .iter()
            .next()
            .is_some_and(|input| input.source != crate::KeySource::Typed)
        {
            return;
        }
        let stream = self.history_report.as_ref().is_some_and(|report| {
            report.readonly.is_none() && !report.before.is_empty() && report.request.is_none()
        });
        if stream {
            let mut report = self.history_report.take().unwrap();
            let range_background = report.range_background.take();
            let mut lines = report.before;
            if let Some(text) = report.text {
                lines.push(text.into());
            }
            lines.append(&mut report.extra);
            self.show_history_message_lines(report.background, lines);
            if let Some(background) = range_background
                && let Some(output) = self.history_output.as_mut()
            {
                output.use_background(background);
            }
            return;
        }
        let Some(report) = self.history_report.as_mut() else {
            return;
        };
        let Some(interrupted) = report.readonly else {
            return;
        };
        if report.activated || report.request.is_some() {
            return;
        }
        let Some(text) = report.text.as_ref() else {
            return;
        };
        let mut lines = report.before.clone();
        lines.push(text.clone().into());
        lines.append(&mut report.extra);
        if let Some(message) = self.message.as_ref().filter(|message| {
            message.as_str() != text && message.as_str() != crate::READONLY_WARNING
        }) && lines.last().map(crate::MessageLine::text) != Some(message.as_str())
        {
            lines.push(message.clone().into());
        }
        self.readonly_history_lines = Some(lines.into());
        self.message_acknowledgement = Some(if interrupted {
            MessageAcknowledgement::ReadonlyInterrupt
        } else {
            MessageAcknowledgement::ReadonlyHistory
        });
        report.activated = true;
    }
    pub(super) fn finish_history_report_time(
        &mut self,
        request: RequestId,
        result: Result<Vec<String>, IoError>,
    ) -> Vec<Effect> {
        if !self.history_report_is_request(request) {
            return Vec::new();
        }
        let report = self.history_report.as_ref().unwrap();
        if self.windows[self.active_window].buffer != report.buffer {
            self.clear_history_report();
            return Vec::new();
        }
        let mut report = self.history_report.take().unwrap();
        report.request = None;
        let value = result.and_then(|mut times| {
            if times.len() != 1
                || times[0]
                    .bytes()
                    .any(|byte| !byte.is_ascii() || byte.is_ascii_control())
            {
                return Err(IoError("履歴時刻の整形結果が不正です".into()));
            }
            Ok(times.remove(0))
        });
        let failed = value.is_err();
        let text = match value {
            Ok(time) => format!("{}{time}", report.prefix),
            Err(error) => {
                report.after.truncate(0);
                error.0
            }
        };
        if report.readonly.is_none()
            && self.message != report.waiting_message
            && self
                .message
                .as_deref()
                .is_some_and(|message| message != crate::READONLY_WARNING)
        {
            return Vec::new();
        }
        if failed && report.readonly.is_none() {
            self.flush_generated_input();
            if report.before.is_empty() {
                self.message = Some(text);
            } else {
                report.after.truncate(0);
                self.message = Some(text.clone());
                report.text = Some(text);
                self.history_report = Some(report);
                self.activate_history_report();
            }
            return self.drain_input();
        }
        self.message = Some(text.clone());
        report.text = Some(text);
        let after = std::mem::take(&mut report.after);
        if !after.is_empty() {
            self.current_input = report.input;
            self.input_silent = report.silent;
            report.continuing = true;
        }
        self.history_report = Some(report);
        let mut effects = if after.is_empty() {
            Vec::new()
        } else {
            self.execute_ex_text(&after)
        };
        if let Some(report) = self.history_report.as_mut() {
            report.continuing = false;
        }
        effects.extend(self.drain_input());
        self.activate_history_report();
        effects
    }
    pub fn readonly_messages_active(&self) -> bool {
        self.readonly_read_report.is_some()
            || !self.readonly_line_messages().is_empty()
            || matches!(
                self.message_acknowledgement,
                Some(
                    MessageAcknowledgement::ReadonlyInterrupt
                        | MessageAcknowledgement::ReadonlySubstitute
                        | MessageAcknowledgement::ReadonlyHistory
                )
            )
            || (self.message.as_deref() == Some(crate::READONLY_WARNING)
                && self.readonly_warning_command().is_some())
            || self
                .history_report
                .as_ref()
                .is_some_and(|report| report.readonly.is_some())
    }
    pub fn readonly_history_messages(&self) -> Option<&[String]> {
        self.readonly_history_lines
            .as_ref()
            .map(|lines| lines.text())
    }
    pub fn readonly_history_message_lines(&self) -> Option<&[crate::MessageLine]> {
        self.readonly_history_lines
            .as_ref()
            .map(|lines| lines.lines())
    }
    pub fn pending_readonly_history_messages(&self) -> Option<Vec<&str>> {
        let report = self
            .history_report
            .as_ref()
            .filter(|report| report.readonly.is_some() && !report.activated)?;
        let mut lines: Vec<&str> = report
            .before
            .iter()
            .map(crate::MessageLine::display)
            .collect();
        if let Some(text) = report.text.as_deref() {
            lines.push(text);
        }
        lines.extend(report.extra.iter().map(crate::MessageLine::display));
        Some(lines)
    }
    pub fn history_message_keeps_text_cursor(&self) -> bool {
        self.history_report.as_ref().is_some_and(|report| {
            report.readonly.is_none()
                && report
                    .text
                    .as_deref()
                    .is_some_and(|text| self.message.as_deref() == Some(text))
        })
    }
    pub(super) fn capture_readonly_background(&self) -> ReadonlyPreview {
        ReadonlyPreview {
            tabstop: self.tabstop(),
            buffer: rv_core::Buffer::from_snapshot(self.presentation_buffer().snapshot()),
            cursor: self.presentation_cursor(),
            viewport: self.presentation_viewport(),
            highlight: None,
            command: self.readonly_warning_command().map(str::to_owned),
        }
    }
    pub(super) fn show_readonly_history_messages(
        &mut self,
        background: ReadonlyPreview,
        lines: Vec<String>,
    ) {
        self.show_readonly_history_message_lines(
            background,
            lines.into_iter().map(Into::into).collect(),
        );
    }
    pub(super) fn show_readonly_history_message_lines(
        &mut self,
        background: ReadonlyPreview,
        lines: Vec<crate::MessageLine>,
    ) {
        self.readonly_message_preview = Some(background);
        self.readonly_history_lines = Some(lines.into());
        self.message = Some(crate::READONLY_WARNING.into());
        self.message_acknowledgement = Some(MessageAcknowledgement::ReadonlyHistory);
    }
    pub(super) fn append_history_report_messages(&mut self, lines: &[crate::MessageLine]) -> bool {
        if let Some(report) = self.history_report.as_mut() {
            report.extra.extend_from_slice(lines);
            true
        } else {
            false
        }
    }
}
