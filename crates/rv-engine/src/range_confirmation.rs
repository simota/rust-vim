use crate::{BufferId, Editor, Effect, Key, MessageLine, QueuedKey, WindowId};

const PROMPT: &str = "Backwards range given, OK to swap (y/n)?";

enum CompletionReport {
    Read(String),
    Write { text: String, quit: bool },
}

pub(super) struct PendingRangeConfirmation {
    command: rv_core::ByteText,
    input: Option<QueuedKey>,
    buffer: BufferId,
    window: WindowId,
    version: u64,
    questions: Vec<String>,
    completion_report: Option<CompletionReport>,
    message_rows: usize,
    previous_command: Option<rv_core::ByteText>,
    background: crate::history_output::HistoryBackground,
}

impl Editor {
    pub(super) fn range_completion_message_rows(&self) -> usize {
        self.range_confirmation_deferred
            .as_ref()
            .map_or(1, |pending| pending.message_rows)
    }
    pub(super) fn show_deferred_range_report(&mut self) {
        let Some(mut pending) = self.range_confirmation_deferred.take() else {
            return;
        };
        let Some(completion) = pending.completion_report.take() else {
            return;
        };
        let (report, read, redisplay) = match completion {
            CompletionReport::Read(text) => (text, true, false),
            CompletionReport::Write { text, quit } => (text, false, !quit),
        };
        pending.questions.pop();
        pending.questions.push(report.clone());
        if let Some(output) = self.history_output.as_ref() {
            pending.questions.extend(output.raw_lines().iter().cloned());
        } else if let Some(message) = self.message.as_ref().filter(|message| **message != report) {
            pending
                .questions
                .extend(message.split('\n').map(str::to_owned));
        }
        if self.range_questions_span_rows(&pending.questions) {
            self.show_range_question_history(pending.questions, None, pending.background);
            if read && let Some(output) = self.history_output.as_mut() {
                output.reuse_read_screen = true;
            }
        } else if redisplay {
            self.append_range_completion(report.as_bytes());
            self.report_text_cursor_message(report);
        }
    }

    pub(super) fn show_deferred_range_error(&mut self) {
        if let Some(mut pending) = self.range_confirmation_deferred.take() {
            if let Some(CompletionReport::Write { text, quit: true }) =
                pending.completion_report.take()
            {
                pending.questions.push(text);
            }
            if let Some(message) = self.message.as_ref() {
                pending
                    .questions
                    .extend(message.split('\n').map(str::to_owned));
            }
            self.show_range_question_history(pending.questions, None, pending.background);
        }
    }

    pub(super) fn range_completion_message(&self) -> Option<Vec<u8>> {
        self.history_output
            .as_ref()
            .map(|output| {
                output.message_lines().map_or_else(
                    || output.raw_lines().join("\n").into_bytes(),
                    |lines| {
                        lines
                            .iter()
                            .enumerate()
                            .fold(Vec::new(), |mut bytes, (index, line)| {
                                if index > 0 {
                                    bytes.push(b'\n');
                                }
                                bytes.extend_from_slice(line.bytes());
                                bytes
                            })
                    },
                )
            })
            .or_else(|| self.message_bytes().map(<[u8]>::to_vec))
    }
    pub(super) fn append_range_completion(&mut self, bytes: &[u8]) {
        if !bytes.is_empty()
            && let Some(output) = self.range_confirmation_output.as_mut()
        {
            output.push(b'\n');
            output.extend_from_slice(bytes);
        }
    }
    pub(super) fn record_range_read_report(
        &mut self,
        request: crate::RequestId,
        name: &str,
        report: &str,
    ) {
        if self.range_confirmation_io == Some(request) {
            let wrapped = self
                .range_confirmation_deferred
                .as_ref()
                .is_some_and(|pending| {
                    matches!(&pending.completion_report, Some(CompletionReport::Write { text, .. })
                    if self.ambiwidth().width(text).is_multiple_of(usize::from(self.cols).max(1)))
                });
            let carriage = if wrapped { "" } else { "\r" };
            self.append_range_completion(format!("{carriage}\"{name}\" \r\n{report}").as_bytes());
            if let Some(pending) = self.range_confirmation_deferred.as_mut() {
                pending.completion_report = Some(CompletionReport::Read(report.to_owned()));
            }
        }
    }

    pub(super) fn record_range_write_opening(&mut self, request: crate::RequestId, name: &str) {
        if self.range_confirmation_io == Some(request) {
            self.append_range_completion(format!("\r\"{name}\" ").as_bytes());
            if let Some(pending) = self.range_confirmation_deferred.as_mut() {
                pending.questions.push(format!("\"{name}\" "));
            }
        }
    }

    pub(super) fn record_range_write_report(
        &mut self,
        request: crate::RequestId,
        name: &str,
        report: &str,
        quit: bool,
        opened: bool,
    ) {
        if self.range_confirmation_io != Some(request) {
            return;
        }
        if opened {
            self.append_range_completion(report.as_bytes());
        } else {
            self.append_range_completion(format!("\r\"{name}\" \n{report}").as_bytes());
        }
        if let Some(pending) = self.range_confirmation_deferred.as_mut() {
            if opened {
                pending.questions.pop();
            }
            pending.completion_report = Some(CompletionReport::Write {
                text: report.to_owned(),
                quit,
            });
        }
    }

    fn range_questions_span_rows(&self, lines: &[String]) -> bool {
        crate::HistoryOutput::wrap_from(lines, (0, 0), self.cols, self.ambiwidth(), true)
            .0
            .len()
            > 1
    }
    fn show_range_question_history(
        &mut self,
        lines: Vec<String>,
        kept: Option<String>,
        background: crate::history_output::HistoryBackground,
    ) {
        self.show_message_output(lines);
        if let Some(output) = self.history_output.as_mut() {
            output.use_background(background);
        }
        if let Some(message) = kept
            && let Some(output) = self.history_output.as_mut()
        {
            output.keep_message_after_ack(message);
        }
    }
    pub fn range_confirmation_bytes(&self) -> Option<&[u8]> {
        self.range_confirmation_output.as_deref()
    }
    pub fn ex_range_confirmation_is_interactive(&self) -> bool {
        !self.script_ex_active && self.current_input.is_some()
    }
    pub fn ex_range_is_silent(&self) -> bool {
        self.input_silent
    }
    pub fn range_confirmation_lines(&self) -> Option<Vec<String>> {
        let pending = self.pending_range_confirmation.as_ref()?;
        let mut lines = pending.questions.clone();
        lines.push(PROMPT.to_owned());
        lines.resize(
            lines.len() + pending.message_rows.saturating_sub(1),
            String::new(),
        );
        Some(lines)
    }
    pub fn range_confirmation_is_pending(&self) -> bool {
        self.pending_range_confirmation.is_some()
    }
    pub fn begin_range_confirmation(
        &mut self,
        command: rv_core::ByteText,
        mut messages: Vec<MessageLine>,
    ) {
        let questions = messages
            .iter()
            .flat_map(|line| line.display().split('\n').map(str::to_owned))
            .collect();
        if let Some(wrap) = self
            .message
            .as_ref()
            .filter(|message| message.starts_with("search hit "))
        {
            messages.push(wrap.clone().into());
        }
        let bytes = self.range_confirmation_output.get_or_insert_with(|| {
            let mut bytes = Vec::new();
            for line in &messages {
                if !bytes.is_empty() {
                    bytes.push(b'\n');
                }
                bytes.extend_from_slice(line.bytes());
            }
            bytes
        });
        if !bytes.is_empty() {
            bytes.push(b'\n');
        }
        bytes.extend_from_slice(PROMPT.as_bytes());
        self.pending_range_confirmation = Some(PendingRangeConfirmation {
            command,
            input: self.current_input,
            buffer: self.windows[self.active_window].buffer,
            window: self.active_window,
            version: self.buffer().version(),
            questions,
            completion_report: None,
            message_rows: self.command_line_rows.max(1),
            previous_command: self.last_command.clone(),
            background: crate::history_output::HistoryBackground::capture(self),
        });
        self.message = Some(PROMPT.to_owned());
    }
    pub(super) fn answer_range_confirmation(&mut self, key: Key) -> Vec<Effect> {
        let Some(mut pending) = self.pending_range_confirmation.take() else {
            return Vec::new();
        };
        let response = match key {
            Key::Char('\x03') | Key::Escape => Some('n'),
            Key::Char(ch) => Some(ch),
            Key::Enter => Some('\r'),
            Key::Backspace => Some('\x08'),
            _ => None,
        };
        if let Some(ch) = response {
            self.range_confirmation_output
                .as_mut()
                .expect("range output")
                .extend_from_slice(ch.encode_utf8(&mut [0; 4]).as_bytes());
        }
        let answer = match key {
            Key::Char('y') => true,
            Key::Char('n' | '\x03') | Key::Escape => false,
            _ => {
                pending.message_rows = 1;
                let bytes = self
                    .range_confirmation_output
                    .as_mut()
                    .expect("range output");
                bytes.push(b'\n');
                bytes.extend_from_slice(PROMPT.as_bytes());
                pending.questions.push(format!(
                    "{PROMPT}{}",
                    response.map_or_else(String::new, |ch| ch.to_string())
                ));
                self.pending_range_confirmation = Some(pending);
                self.message = Some(PROMPT.to_owned());
                return Vec::new();
            }
        };
        if !answer {
            pending.questions.push(format!("{PROMPT}n"));
            if pending.message_rows > 1 || self.range_questions_span_rows(&pending.questions) {
                self.show_range_question_history(pending.questions, None, pending.background);
            } else {
                self.report_text_cursor_message(format!("{PROMPT}n"));
            }
            return Vec::new();
        }
        if self.active_window != pending.window
            || self.windows[self.active_window].buffer != pending.buffer
            || self.buffer().version() != pending.version
        {
            self.report_text_cursor_message("E16: Invalid range".into());
            return Vec::new();
        }
        self.current_input = pending.input;
        self.message = None;
        let mut recorded = self.range_confirmation_output.take().expect("range output");
        let handler = self.ex_handler.clone().expect("range confirmation handler");
        let mut failed = false;
        pending.questions.push(format!("{PROMPT}y"));
        let repeated = self.range_questions_span_rows(&pending.questions);
        let effects = match handler.resume_range_text(self, &pending.command, Vec::new()) {
            Ok(effects) => effects,
            Err(message) => {
                failed = true;
                self.message = Some(message);
                self.fail_global();
                self.flush_generated_input();
                Vec::new()
            }
        };
        if let Some(nested) = self.range_confirmation_output.take() {
            recorded.push(b'\n');
            recorded.extend(nested);
        }
        self.range_confirmation_output = Some(recorded);
        let deferred = self.pending_ex.as_ref().map(|pending| pending.request);
        if let Some(next) = self.pending_ex.as_mut() {
            next.previous_command = pending.previous_command.clone();
        }
        self.range_confirmation_io = deferred;
        if deferred.is_some() {
            self.range_confirmation_deferred = Some(pending);
            return effects;
        }
        let output = deferred
            .is_none()
            .then(|| self.range_completion_message())
            .flatten();
        if let Some(output) = output
            && !output.is_empty()
            && !self.range_confirmation_is_pending()
        {
            let bytes = self
                .range_confirmation_output
                .as_mut()
                .expect("range output");
            bytes.push(b'\n');
            bytes.extend(output);
        }
        if !repeated
            && self.message.is_none()
            && self.history_output.is_none()
            && !self.command_is_pending()
        {
            self.report_text_cursor_message(format!("{PROMPT}y"));
        }
        if !self.range_confirmation_is_pending()
            && deferred.is_none()
            && (failed || repeated || self.history_output.is_some())
        {
            let kept = self
                .message
                .as_deref()
                .filter(|message| *message == "--No lines in buffer--")
                .map(str::to_owned);
            let display = self
                .history_output
                .as_ref()
                .map(|output| output.raw_lines().to_vec())
                .or_else(|| {
                    self.message.as_ref().map(|message| {
                        let display = self
                            .text_cursor_message
                            .as_ref()
                            .filter(|owned| &owned.text == message)
                            .map_or(message.as_str(), |owned| owned.display.as_str());
                        display.split('\n').map(str::to_owned).collect()
                    })
                })
                .unwrap_or_default();
            if kept.is_none() {
                pending.questions.extend(display);
            }
            self.show_range_question_history(pending.questions, kept, pending.background);
        }
        effects
    }
}
