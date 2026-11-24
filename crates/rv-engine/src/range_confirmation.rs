use crate::{BufferId, Editor, Effect, Key, MessageLine, QueuedKey, WindowId};

const PROMPT: &str = "Backwards range given, OK to swap (y/n)?";

enum CompletionReport {
    Read(rv_core::ByteText),
    Write { text: rv_core::ByteText, quit: bool },
}

pub(super) struct PendingRangeConfirmation {
    command: rv_core::ByteText,
    input: Option<QueuedKey>,
    buffer: BufferId,
    window: WindowId,
    version: u64,
    questions: Vec<MessageLine>,
    completion_report: Option<CompletionReport>,
    file_echo: Option<crate::CommandLineEcho>,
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
        let line = pending.file_echo.as_ref().map_or_else(
            || self.file_message_line(&report),
            |echo| MessageLine::new(report.to_bytes(), echo.physical_text()),
        );
        pending.questions.push(line);
        if self.history_output.is_some()
            || self
                .message_bytes()
                .is_some_and(|message| message != report.to_bytes())
        {
            pending.questions.extend(self.range_message_lines());
        }
        if self.range_questions_span_rows(&pending.questions) {
            self.show_range_question_history(pending.questions, None, pending.background);
            if read && let Some(output) = self.history_output.as_mut() {
                output.reuse_read_screen = true;
            }
        } else if redisplay {
            self.append_range_completion(
                crate::format_native_message(&report.to_bytes(), false).bytes(),
            );
            if let Some(echo) = pending.file_echo {
                self.report_file_message_echo(&report, echo);
            } else {
                self.report_file_message(&report);
            }
        }
    }

    pub(super) fn show_deferred_range_error(&mut self) {
        if let Some(mut pending) = self.range_confirmation_deferred.take() {
            if let Some(CompletionReport::Write { text, quit: true }) =
                pending.completion_report.take()
            {
                pending.questions.push(self.file_message_line(&text));
            }
            pending.questions.extend(self.range_current_message_lines());
            self.show_range_question_history(pending.questions, None, pending.background);
        }
    }

    pub(super) fn overwrite_range_write_question(&mut self) {
        if let Some(pending) = self.range_confirmation_deferred.as_mut()
            && let Some(question) = pending.questions.len().checked_sub(2)
            && pending.questions[question].text().starts_with(PROMPT)
        {
            pending.questions.remove(question);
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
    pub(super) fn range_file_report_echo(
        &self,
        text: &rv_core::ByteText,
    ) -> Option<crate::CommandLineEcho> {
        let pending = self.range_confirmation_deferred.as_ref()?;
        let report = match pending.completion_report.as_ref()? {
            CompletionReport::Read(text) | CompletionReport::Write { text, .. } => text,
        };
        (report == text)
            .then(|| pending.file_echo.clone())
            .flatten()
    }
    fn update_range_file_echo(
        &mut self,
        name: &rv_core::ByteText,
        report: Option<&rv_core::ByteText>,
        opened: bool,
    ) -> Option<crate::CommandLineEcho> {
        let columns = self.cols;
        let ambiwidth = self.ambiwidth();
        let pending = self.range_confirmation_deferred.as_mut()?;
        let mut opening = rv_core::ByteText::from("\"");
        opening.push_text(name);
        opening.push_text(&"\" ".into());
        let mut echo = if let Some(mut echo) = pending.file_echo.take() {
            if !opened {
                echo.repaint_message(&opening, columns);
            }
            echo
        } else {
            crate::CommandLineEcho::message_echo(
                &opening,
                pending.questions.last().map_or("", |line| line.display()),
                columns,
                ambiwidth,
            )
        };
        if let Some(report) = report {
            echo.repaint_message(report, columns);
        }
        echo.cursor = None;
        pending.file_echo = Some(echo.clone());
        Some(echo)
    }
    pub(super) fn record_range_read_report(
        &mut self,
        request: crate::RequestId,
        name: &rv_core::ByteText,
        report: &rv_core::ByteText,
    ) {
        if self.range_confirmation_io == Some(request) {
            let wrapped = self.range_confirmation_deferred.as_ref().is_some_and(|pending| {
                matches!(&pending.completion_report, Some(CompletionReport::Write {text,..}) if crate::native_message::native_file_message_width(&text.to_bytes(),self.ambiwidth()).is_multiple_of(usize::from(self.cols).max(1)))
            });
            let mut bytes = if wrapped { Vec::new() } else { vec![b'\r'] };
            bytes.push(b'"');
            bytes.extend(crate::format_native_message(&name.to_bytes(), false).bytes());
            bytes.extend_from_slice(b"\" \r\n");
            bytes.extend(crate::format_native_message(&report.to_bytes(), false).bytes());
            self.append_range_completion(&bytes);
            self.update_range_file_echo(name, Some(report), false);
            if let Some(pending) = self.range_confirmation_deferred.as_mut() {
                pending.completion_report = Some(CompletionReport::Read(report.clone()));
            }
        }
    }
    pub(super) fn record_range_write_opening(
        &mut self,
        request: crate::RequestId,
        name: &rv_core::ByteText,
    ) {
        if self.range_confirmation_io == Some(request) {
            let mut text = rv_core::ByteText::from("\"");
            text.push_text(name);
            text.push_text(&"\" ".into());
            let mut bytes = vec![b'\r'];
            bytes.extend(crate::format_native_message(&text.to_bytes(), false).bytes());
            self.append_range_completion(&bytes);
            let line = self.update_range_file_echo(name, None, false).map_or_else(
                || self.file_message_line(&text),
                |echo| MessageLine::new(text.to_bytes(), echo.physical_text()),
            );
            if let Some(pending) = self.range_confirmation_deferred.as_mut() {
                pending.questions.push(line);
            }
        }
    }
    pub(super) fn record_range_write_report(
        &mut self,
        request: crate::RequestId,
        name: &rv_core::ByteText,
        report: &rv_core::ByteText,
        quit: bool,
        opened: bool,
    ) {
        if self.range_confirmation_io != Some(request) {
            return;
        }
        let mut bytes = Vec::new();
        if !opened {
            bytes.extend_from_slice(b"\r\"");
            bytes.extend(crate::format_native_message(&name.to_bytes(), false).bytes());
            bytes.extend_from_slice(b"\" \n");
        }
        bytes.extend(crate::format_native_message(&report.to_bytes(), false).bytes());
        self.append_range_completion(&bytes);
        self.update_range_file_echo(name, Some(report), opened);
        if let Some(pending) = self.range_confirmation_deferred.as_mut() {
            if opened {
                pending.questions.pop();
            }
            pending.completion_report = Some(CompletionReport::Write {
                text: report.clone(),
                quit,
            });
        }
    }
    fn range_message_lines(&self) -> Vec<MessageLine> {
        if let Some(output) = self.history_output.as_ref() {
            return output
                .message_lines()
                .map(<[_]>::to_vec)
                .unwrap_or_else(|| output.raw_lines().iter().cloned().map(Into::into).collect());
        }
        self.range_current_message_lines()
    }
    fn range_current_message_lines(&self) -> Vec<MessageLine> {
        if self.text_cursor_message_visible()
            && let Some(lines) = self
                .text_cursor_message
                .as_ref()
                .and_then(|message| message.lines.as_ref())
        {
            return lines.clone();
        }
        self.message
            .as_ref()
            .map(|message| {
                message
                    .split('\n')
                    .map(|line| line.to_owned().into())
                    .collect()
            })
            .unwrap_or_default()
    }
    fn range_questions_span_rows(&self, lines: &[MessageLine]) -> bool {
        let lines: Vec<_> = lines
            .iter()
            .flat_map(|line| line.display().split('\n').map(str::to_owned))
            .collect();
        crate::HistoryOutput::wrap_from(&lines, (0, 0), self.cols, self.ambiwidth(), true)
            .0
            .len()
            > 1
    }
    fn show_range_question_history(
        &mut self,
        lines: Vec<MessageLine>,
        kept: Option<String>,
        background: crate::history_output::HistoryBackground,
    ) {
        self.show_message_output_lines(lines);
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
        self.ex_is_interactive()
    }
    pub fn ex_range_is_silent(&self) -> bool {
        self.input_silent
    }
    pub fn range_confirmation_lines(&self) -> Option<Vec<String>> {
        let pending = self.pending_range_confirmation.as_ref()?;
        let mut lines: Vec<String> = pending
            .questions
            .iter()
            .flat_map(|line| line.display().split('\n').map(str::to_owned))
            .collect();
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
        let questions = messages.clone();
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
            file_echo: None,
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
                pending.questions.push(
                    format!(
                        "{PROMPT}{}",
                        response.map_or_else(String::new, |ch| ch.to_string())
                    )
                    .into(),
                );
                self.pending_range_confirmation = Some(pending);
                self.message = Some(PROMPT.to_owned());
                return Vec::new();
            }
        };
        if !answer {
            pending.questions.push(format!("{PROMPT}n").into());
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
        pending.questions.push(format!("{PROMPT}y").into());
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
        if !failed && self.history_report.is_some() {
            self.attach_range_history_report(pending.questions, pending.background);
            return effects;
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
            let display = self.range_message_lines();
            if kept.is_none() {
                pending.questions.extend(display);
            }
            self.show_range_question_history(pending.questions, kept, pending.background);
        }
        effects
    }
}
