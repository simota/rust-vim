use crate::{
    BufferId, Editor, Effect, ExSilence, Key, KeySource, OptionValue, QueuedKey,
    input_queue::InputAction,
};
use rv_core::Pos;

pub struct GlobalOptions {
    pub previous_substitute: bool,
    pub invert: bool,
    pub silence: ExSilence,
}

#[derive(Clone, Copy)]
enum GlobalHistoryTail {
    Other,
    FileRead,
    ReadPrint,
    Print,
}
pub(super) struct GlobalFrame {
    buffer: BufferId,
    command: rv_core::ByteText,
    parent: Option<QueuedKey>,
    failed: bool,
    silence: ExSilence,
    step_silence: ExSilence,
    silent_command_echo: Option<crate::CommandLineEcho>,
    beginline: bool,
    original_lines: usize,
    pub(super) warning_command: Option<String>,
    warning_background: Option<crate::readonly_warning::ReadonlyPreview>,
    substitutions: usize,
    substituted_lines: usize,
    preceding_messages: Vec<crate::MessageLine>,
    history_messages: Vec<crate::MessageLine>,
    history_background: Option<crate::readonly_warning::ReadonlyPreview>,
    print_background: Option<crate::readonly_warning::ReadonlyPreview>,
    printed_output: bool,
    history_warning: bool,
    history_interrupted: bool,
    file_read_complete: bool,
    file_read_background: Option<crate::readonly_warning::ReadonlyPreview>,
    file_read_message: Option<crate::MessageLine>,
    file_read_echo: Option<crate::CommandLineEcho>,
    history_tail: GlobalHistoryTail,
    paging_started: bool,
}
impl GlobalFrame {
    pub(super) fn command(&self) -> &rv_core::ByteText {
        &self.command
    }
}
impl Editor {
    /// 未読込globalの情報報告は後続の起動file報告に上書きされる。
    pub fn startup_global_report_visible(&self) -> bool {
        self.startup_global_report
            .as_ref()
            .is_some_and(|report| self.message.as_ref() == Some(report))
    }
    pub fn global_is_active(&self) -> bool {
        self.global.is_some()
    }
    pub fn ex_silence(&self) -> ExSilence {
        self.normal_ex_silence()
            .with_parent(self.ex_suffix_silence)
            .with_parent(
                self.global
                    .as_ref()
                    .map_or(ExSilence::Inherit, |frame| frame.step_silence),
            )
    }
    pub fn execute_global(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: &str,
        previous_substitute: bool,
        invert: bool,
        command: &str,
    ) -> Result<Vec<Effect>, String> {
        self.execute_global_text(lines, pattern, previous_substitute, invert, &command.into())
    }
    pub fn execute_global_text(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: &str,
        previous_substitute: bool,
        invert: bool,
        command: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        self.execute_global_bytes(lines, &pattern.into(), previous_substitute, invert, command)
    }
    pub fn execute_global_bytes(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: &rv_core::ByteText,
        previous_substitute: bool,
        invert: bool,
        command: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        self.execute_global_bytes_with_messages(
            lines,
            pattern,
            previous_substitute,
            invert,
            command,
            Vec::new(),
        )
    }
    pub fn execute_global_bytes_with_messages(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: &rv_core::ByteText,
        previous_substitute: bool,
        invert: bool,
        command: &rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_global_with_options(
            lines,
            pattern,
            command,
            GlobalOptions {
                previous_substitute,
                invert,
                silence: ExSilence::Inherit,
            },
            messages,
        )
    }
    pub fn execute_global_with_options(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: &rv_core::ByteText,
        command: &rv_core::ByteText,
        options: GlobalOptions,
        mut messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        let silence = options.silence.with_parent(self.ex_silence());
        if lines.is_empty() || lines.end > self.buffer().line_count() {
            return Err("globalの行範囲が不正です".into());
        }
        let (pattern, magic) = if !pattern.is_empty() {
            (pattern.clone(), self.magic())
        } else if options.previous_substitute {
            (
                self.substitute_pattern
                    .clone()
                    .ok_or(if silence == ExSilence::Inherit {
                        "直前の置換がありません"
                    } else {
                        "E33: No previous substitute regular expression\nE476: Invalid command"
                    })?,
                self.substitute_pattern_magic,
            )
        } else {
            (
                self.search_pattern
                    .clone()
                    .ok_or(if silence == ExSilence::Inherit {
                        "直前の検索がありません"
                    } else {
                        "E35: No previous regular expression\nE476: Invalid command"
                    })?,
                self.search_pattern_magic,
            )
        };
        self.store_search_pattern(pattern.clone(), magic);
        self.substitute_pattern = Some(pattern.clone());
        self.substitute_pattern_magic = magic;
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = rv_regex::Regex::compile_text(
            &pattern,
            rv_regex::CompileOptions {
                ignore_case: enabled("ignorecase"),
                smart_case: enabled("smartcase"),
                magic,
                ..Default::default()
            },
        )
        .map_err(|error| {
            if silence != ExSilence::Inherit
                && let Some(message) = error.native_message()
            {
                format!("{message}\nE476: Invalid command")
            } else {
                error.to_string()
            }
        })?;
        let snapshot = self.buffer().snapshot();
        let visual = self.search_visual_range();
        let match_row = |row| -> Result<Option<usize>, String> {
            let start = self
                .buffer()
                .pos_to_byte(Pos { line: row, byte: 0 })
                .expect("global row");
            let found = regex
                .find_in_buffer(&snapshot, start, visual.clone())
                .map_err(|error| error.to_string())?;
            Ok(found.and_then(|found| {
                self.buffer()
                    .byte_to_pos(found.consumed.start)
                    .map(|pos| pos.line)
            }))
        };
        let start = command.len() - command.as_str().trim_start_matches([' ', '\t', ':']).len();
        let command = command.slice(start..command.len());
        if self.global.is_some() {
            if (match_row(self.cursor().0)? == Some(self.cursor().0)) != options.invert {
                self.global.as_mut().unwrap().step_silence = silence;
                return Ok(self.execute_global_command(&command));
            }
            return Ok(Vec::new());
        }
        let mut selected = Vec::new();
        let mut next_match = None;
        let mut searched = false;
        let unread = self.startup_argument.as_ref().is_some_and(|(buffer, _)| {
            *buffer == self.windows[self.active_window].buffer
                && self.buffer().version() == 0
                && self.buffer().is_empty_buffer()
        });
        let end = if unread { lines.start } else { lines.end };
        let mut reader = snapshot.line_reader();
        for line in lines.start..end {
            // findは後続行まで探すため、不一致の各行で残り全文を再走査しない。
            let matched = if searched && next_match.is_none_or(|row| row >= line) {
                next_match == Some(line)
            } else {
                // Most lines are decided from their own text, without a
                // search from the line's position in the whole buffer.
                let decided = match (&visual, reader.line(line)) {
                    (None, Some((_, text))) => regex.matches_in_line(&snapshot, text, 0),
                    _ => None,
                };
                match decided {
                    Some(matched) => matched,
                    None => {
                        next_match = match_row(line)?;
                        searched = true;
                        next_match == Some(line)
                    }
                }
            };
            if matched != options.invert {
                selected.push(line);
            }
        }
        if selected.is_empty() {
            if silence == ExSilence::Inherit {
                let mut bytes = if options.invert {
                    b"Pattern found in every line: ".to_vec()
                } else {
                    b"Pattern not found: ".to_vec()
                };
                bytes.extend(pattern.to_bytes());
                let report = crate::format_native_message(&bytes, false);
                if unread {
                    self.startup_global_report = Some(report.text().to_owned());
                }
                messages.push(report);
            }
            if !messages.is_empty() {
                self.report_text_cursor_message_lines(messages);
            }
            return Ok(Vec::new());
        }
        self.set_pcmark();
        let buffer = self.windows[self.active_window].buffer;
        if self.normal_frames.is_empty() {
            self.buffers[buffer].close_undo_group();
        }
        self.buffers[buffer].mark_global_lines(selected);
        let mut print_background = self.capture_readonly_background();
        print_background.command = if messages.is_empty() {
            self.completed_command_line_echo()
                .map(|echo| echo.cells.iter().map(|cell| cell.text.as_str()).collect())
        } else {
            None
        };
        self.global = Some(GlobalFrame {
            buffer,
            command,
            parent: self.current_input,
            failed: false,
            silence,
            step_silence: silence,
            silent_command_echo: (silence != ExSilence::Inherit)
                .then(|| self.completed_command_line_echo().cloned())
                .flatten(),
            beginline: false,
            original_lines: self.buffers[buffer].line_count(),
            warning_command: self
                .completed_command_line_echo()
                .map(|echo| echo.cells.iter().map(|cell| cell.text.as_str()).collect()),
            warning_background: None,
            substitutions: 0,
            substituted_lines: 0,
            preceding_messages: messages,
            history_messages: Vec::new(),
            history_background: None,
            print_background: Some(print_background),
            printed_output: false,
            history_warning: false,
            history_interrupted: false,
            file_read_complete: false,
            file_read_background: None,
            file_read_message: None,
            file_read_echo: None,
            history_tail: GlobalHistoryTail::Other,
            paging_started: false,
        });
        self.input.prepend_action(InputAction::GlobalStep);
        self.input_scheduled = true;
        Ok(vec![Effect::ContinueInput])
    }
    pub(super) fn use_global_print_background(
        &mut self,
        background: crate::history_output::HistoryBackground,
    ) {
        if let Some(frame) = self.global.as_mut()
            && !frame.preceding_messages.is_empty()
            && let Some(preview) = frame.print_background.as_mut()
        {
            background.apply_to_global_preview(preview);
        }
    }
    fn execute_global_command(&mut self, command: &rv_core::ByteText) -> Vec<Effect> {
        if command.starts_with('|') {
            let mut print = rv_core::ByteText::from("print ");
            print.push_text(command);
            self.execute_ex_text(&print)
        } else if command.is_empty() || command.as_str() == "p" || command.as_str() == "print" {
            self.execute_motion(crate::Motion::FirstNonBlank, None);
            if self.ex_silence() == ExSilence::Inherit {
                self.report_current_line(false, false);
            }
            Vec::new()
        } else {
            self.execute_ex_text(command)
        }
    }
    pub(super) fn advance_global(&mut self) -> Vec<Effect> {
        let frame = self.global.as_ref().expect("global completion");
        let row = if !frame.failed && self.windows[self.active_window].buffer == frame.buffer {
            self.buffers[frame.buffer].take_global_line()
        } else {
            None
        };
        if let Some(line) = row {
            let command = frame.command.clone();
            if frame.silence != ExSilence::Inherit {
                self.command_line_echo = frame.silent_command_echo.clone();
            }
            self.global.as_mut().unwrap().step_silence = frame.silence;
            self.set_cursor(Pos { line, byte: 0 });
            self.current_input = Some(QueuedKey {
                key: Key::Enter,
                source: KeySource::Script,
                remap: false,
            });
            self.input.prepend_action(InputAction::GlobalStep);
            self.execute_global_command(&command)
        } else {
            self.finish_global_non_read_messages();
            let frame = self.global.as_mut().unwrap();
            let report = (!frame.failed).then(|| {
                (
                    frame.warning_background.take(),
                    frame.substitutions,
                    frame.substituted_lines,
                )
            });
            let mut history = (
                frame.history_background.take(),
                std::mem::take(&mut frame.history_messages),
                frame.history_warning,
                frame.history_interrupted,
            );
            let line_delta =
                self.buffers[frame.buffer].line_count() as isize - frame.original_lines as isize;
            let file_read_complete = frame.file_read_complete;
            let printed_output = frame.printed_output;
            let paging_started = frame.paging_started;
            let flush_generated = frame.failed && frame.step_silence == ExSilence::Messages;
            let read_report = self
                .readonly_read_report
                .as_ref()
                .is_some_and(|report| report.complete);
            let line_report = (frame.silence == ExSilence::Inherit
                && file_read_complete
                && !report.as_ref().is_some_and(|(_, changes, lines)| {
                    self.substitute_report_message(*changes, *lines, false, false)
                        .is_some()
                }))
            .then(|| self.line_delta_report(line_delta))
            .flatten();
            if history.0.is_none() && line_report.is_some() {
                history.0 = self.global.as_mut().unwrap().file_read_background.take();
                if let Some(message) = self.global.as_mut().unwrap().file_read_message.take() {
                    history.1.push(message);
                }
            }
            self.cancel_global();
            if flush_generated {
                self.flush_generated_input();
            }
            if read_report {
                if let Some(message) = line_report {
                    self.readonly_history_lines
                        .get_or_insert_with(Default::default)
                        .push(message.into());
                }
                self.message_acknowledgement = Some(crate::MessageAcknowledgement::Continue);
                return Vec::new();
            }
            if let Some(message) = line_report {
                history.1.push(message.into());
            }
            if let Some((Some(background), changes, lines)) = report {
                if let Some(message) = self.substitute_report_message(changes, lines, false, false)
                {
                    self.readonly_message_preview = Some(background);
                    self.message = Some(message);
                } else {
                    self.show_readonly_history_messages(background, Vec::new());
                }
                self.message_acknowledgement =
                    Some(crate::MessageAcknowledgement::ReadonlySubstitute);
            }
            if let (Some(background), messages, warning, interrupted) = history {
                if paging_started {
                    if let Some(output) = self.history_output.as_mut() {
                        output.update_read_messages(
                            background.command.as_deref(),
                            &messages,
                            self.cols,
                            true,
                        );
                    }
                } else if !self.append_history_report_messages(&messages) {
                    if warning {
                        self.show_readonly_history_message_lines(background, messages);
                    } else if !file_read_complete && printed_output {
                        self.show_global_prints(background, messages);
                    } else {
                        self.show_history_message_lines(background, messages);
                        if let Some(output) = self.history_output.as_mut() {
                            output.reuse_read_screen = file_read_complete;
                        }
                    }
                }
                if interrupted {
                    self.mark_history_interrupted();
                }
            }
            Vec::new()
        }
    }
    fn finish_global_non_read_messages(&mut self) {
        let frame = self.global.as_ref().expect("global completion");
        if frame.file_read_complete
            || frame.failed
            || frame.warning_background.is_some()
            || frame.history_warning
            || self.windows[self.active_window].buffer != frame.buffer
        {
            return;
        }
        if frame.silence != ExSilence::Inherit {
            if !frame.preceding_messages.is_empty() && self.history_output.is_none() {
                let preceding =
                    std::mem::take(&mut self.global.as_mut().unwrap().preceding_messages);
                self.report_text_cursor_message_lines(preceding);
            } else if self.completed_command_line_echo().is_none() && self.history_output.is_none()
            {
                self.command_line_redraw_generation =
                    self.command_line_redraw_generation.wrapping_add(1);
            }
            return;
        }
        let delta = self.buffer().line_count() as isize - frame.original_lines as isize;
        let report = self
            .substitute_report_message(frame.substitutions, frame.substituted_lines, false, false)
            .or_else(|| self.line_delta_report(delta));
        if let Some(report) = report {
            let line = crate::MessageLine::from(report);
            if frame.history_background.is_some() || !frame.preceding_messages.is_empty() {
                self.record_global_output_line(&line);
            } else {
                self.report_text_cursor_message_lines(vec![line]);
            }
        } else if frame.history_background.is_none()
            && !frame.preceding_messages.is_empty()
            && self.history_output.is_none()
        {
            if delta == 0 {
                let preceding =
                    std::mem::take(&mut self.global.as_mut().unwrap().preceding_messages);
                self.report_text_cursor_message_lines(preceding);
            } else {
                self.clear_message();
                self.clear_completed_command_line_echo();
                self.command_line_redraw_generation =
                    self.command_line_redraw_generation.wrapping_add(1);
            }
        }
    }
    pub(super) fn mark_global_history_interrupted(&mut self) {
        if let Some(frame) = self.global.as_mut() {
            frame.history_interrupted = true;
        }
    }
    pub(super) fn take_global_history_messages(&mut self) -> Vec<crate::MessageLine> {
        self.global.as_mut().map_or_else(Vec::new, |frame| {
            frame.history_tail = GlobalHistoryTail::Other;
            std::mem::take(&mut frame.history_messages)
        })
    }
    pub(super) fn record_global_history_message(&mut self, message: String) {
        let background = self.capture_readonly_background();
        if let Some(frame) = self.global.as_mut() {
            frame.history_tail = GlobalHistoryTail::Other;
            frame.history_messages.push(message.clone().into());
            if frame.history_background.is_none() {
                frame.history_background = Some(background);
            }
            self.message = Some(message);
        }
    }
    pub(super) fn prepare_global_file_read(&mut self) {
        if self.global.as_ref().is_some_and(|frame| {
            frame.history_background.is_none() && frame.file_read_background.is_none()
        }) {
            let mut background = self.capture_readonly_background();
            background.command = None;
            self.global.as_mut().unwrap().file_read_background = Some(background);
        }
    }
    pub(super) fn record_global_file_read_message(
        &mut self,
        name: &rv_core::ByteText,
        mut message: rv_core::ByteText,
        warned: bool,
    ) {
        if self
            .history_output
            .as_ref()
            .is_some_and(|output| !output.screen_changes().is_empty())
        {
            message = self.file_message_text_for_rows(&message, 1);
        }
        let columns = self.cols;
        let ambiwidth = self.ambiwidth();
        if let Some(frame) = self.global.as_mut() {
            let mut opening = rv_core::ByteText::from("\"");
            opening.push_text(name);
            opening.push_text(&"\" ".into());
            let mut echo = if warned {
                crate::CommandLineEcho::message_echo(
                    &opening,
                    crate::READONLY_WARNING,
                    columns,
                    ambiwidth,
                )
            } else if let Some(mut echo) = frame.file_read_echo.take() {
                echo.repaint_message(&opening, columns);
                echo
            } else {
                crate::CommandLineEcho::message_echo(
                    &opening,
                    frame.warning_command.as_deref().unwrap_or(""),
                    columns,
                    ambiwidth,
                )
            };
            echo.repaint_message(&message, columns);
            let line = crate::MessageLine::new(message.to_bytes(), echo.physical_text());
            frame.file_read_echo = Some(echo);
            if frame.history_background.is_some() {
                if matches!(
                    frame.history_tail,
                    GlobalHistoryTail::FileRead
                        | GlobalHistoryTail::ReadPrint
                        | GlobalHistoryTail::Print
                ) {
                    frame.history_messages.pop();
                }
                frame.history_messages.push(line.clone());
                frame.history_tail = GlobalHistoryTail::FileRead;
                self.message = Some(line.text().to_owned());
            } else {
                frame.file_read_message = Some(line);
            }
        }
        self.update_global_read_page(false);
    }
    pub(super) fn global_print_follows_read(&self) -> bool {
        self.global
            .as_ref()
            .is_some_and(|frame| frame.file_read_complete)
    }
    pub fn record_global_output_line(&mut self, message: &crate::MessageLine) -> bool {
        let normal = !self.normal_frames.is_empty();
        let columns = self.cols;
        let ambiwidth = self.ambiwidth();
        let Some(frame) = self.global.as_mut() else {
            return false;
        };
        if !frame.file_read_complete && normal {
            return false;
        }
        if !frame.file_read_complete {
            frame.printed_output = true;
            // A file report can replace the footer before the first print.
            if !frame.preceding_messages.is_empty() {
                let mut preceding = std::mem::take(&mut frame.preceding_messages);
                frame.paging_started |= self
                    .history_output
                    .as_ref()
                    .and_then(|output| output.message_lines())
                    == Some(preceding.as_slice());
                preceding.append(&mut frame.history_messages);
                frame.history_messages = preceding;
            }
        }
        frame.file_read_echo = Some(crate::CommandLineEcho::message_echo(
            &rv_core::ByteText::from(message.display()),
            "",
            columns,
            ambiwidth,
        ));
        if frame.history_background.is_none() {
            frame.history_background = if frame.file_read_complete {
                frame.file_read_background.take()
            } else {
                frame.print_background.take()
            };
            if frame.file_read_complete
                && let Some(message) = frame.file_read_message.take()
            {
                frame.history_messages.push(message);
            }
        }
        frame.history_messages.push(message.clone());
        frame.history_tail = if frame.file_read_complete {
            GlobalHistoryTail::ReadPrint
        } else {
            GlobalHistoryTail::Print
        };
        self.update_global_read_page(true);
        true
    }
    fn update_global_read_page(&mut self, start: bool) {
        let number_width = self.minimum_number_width();
        let ambiwidth = self.ambiwidth();
        let paging = self.message_paging_enabled();
        let Some(frame) = self.global.as_mut() else {
            return;
        };
        let Some(background) = frame.history_background.as_ref() else {
            return;
        };
        if frame.paging_started {
            if let Some(output) = self.history_output.as_mut() {
                output.update_read_messages(
                    background.command.as_deref(),
                    &frame.history_messages,
                    self.cols,
                    false,
                );
            }
        } else if start {
            let output = if frame.file_read_complete || !frame.printed_output {
                crate::history_output::HistoryOutput::for_read_messages(
                    background,
                    &frame.history_messages,
                    self.cols,
                    self.rows,
                    ambiwidth,
                    number_width,
                    paging,
                )
            } else {
                crate::history_output::HistoryOutput::for_global_prints(
                    background,
                    &frame.history_messages,
                    self.cols,
                    self.rows,
                    ambiwidth,
                    number_width,
                    paging,
                )
            };
            if output.lines().len() > usize::from(self.rows.saturating_sub(1)).max(1) {
                self.history_output = Some(output);
                self.global.as_mut().unwrap().paging_started = true;
                self.command_line_echo = None;
                self.message = None;
            }
        }
    }
    pub(super) fn record_global_file_read_complete(&mut self, buffer: BufferId) {
        if let Some(frame) = self.global.as_mut().filter(|frame| frame.buffer == buffer) {
            frame.file_read_complete = true;
        }
    }
    pub(super) fn line_delta_report(&self, delta: isize) -> Option<String> {
        let count = delta.unsigned_abs();
        (count > self.report_threshold()).then(|| match (delta > 0, count) {
            (true, 1) => "1 more line".into(),
            (true, _) => format!("{count} more lines"),
            (false, 1) => "1 line less".into(),
            (false, _) => format!("{count} fewer lines"),
        })
    }
    pub(super) fn record_global_read_background(
        &mut self,
        background: crate::readonly_warning::ReadonlyPreview,
    ) {
        if let Some(frame) = self.global.as_mut()
            && frame.history_background.is_none()
        {
            frame.history_background = Some(background);
        }
    }
    pub(super) fn global_read_report_active(&self) -> bool {
        self.global.is_some()
    }
    pub(super) fn record_global_history_warning(
        &mut self,
        background: crate::readonly_warning::ReadonlyPreview,
    ) {
        if let Some(frame) = self.global.as_mut() {
            frame.history_warning = true;
            if frame.history_background.is_none() {
                frame.history_background = Some(background);
            }
            self.message = Some(crate::READONLY_WARNING.into());
        }
    }
    pub(super) fn record_global_substitute(
        &mut self,
        changes: usize,
        lines: usize,
        background: Option<crate::readonly_warning::ReadonlyPreview>,
    ) {
        if let Some(frame) = self.global.as_mut() {
            frame.substitutions += changes;
            frame.substituted_lines += lines;
            if background.is_some() {
                frame.warning_background = background;
            }
            if frame.warning_background.is_some() {
                self.message = Some(crate::READONLY_WARNING.into());
            }
        }
    }
    pub(super) fn global_beginline(&mut self) {
        if let Some(frame) = self.global.as_mut() {
            frame.beginline = true;
        }
    }
    pub(super) fn fail_global(&mut self) {
        if let Some(frame) = self.global.as_mut() {
            frame.failed = true;
        }
    }
    pub(super) fn show_silent_global_error(&mut self, message: &str) -> bool {
        let Some(frame) = self.global.as_ref().filter(|frame| {
            frame.step_silence == ExSilence::Messages
                && frame.parent.is_some()
                && self.history_output.is_none()
        }) else {
            return false;
        };
        let mut lines = frame.preceding_messages.clone();
        if lines.is_empty()
            && let Some(echo) = &frame.warning_command
        {
            lines.push(echo.clone().into());
        }
        if let Some(details) = self
            .text_cursor_message
            .as_ref()
            .filter(|details| details.text == message)
            .and_then(|details| details.lines.as_ref())
        {
            lines.extend(details.iter().cloned());
        } else {
            lines.extend(message.lines().map(|line| line.to_owned().into()));
        }
        let background = self.global.as_mut().unwrap().print_background.take();
        self.show_message_output_lines(lines);
        if let Some(background) = background {
            self.use_global_error_background(background);
        }
        true
    }
    pub(super) fn cancel_global(&mut self) {
        if let Some(frame) = self.global.take() {
            self.current_input = frame.parent;
            if frame.beginline {
                self.execute_motion(crate::Motion::FirstNonBlank, None);
            }
            self.check_pcmark();
            if let Some(buffer) = self.buffers.get_mut(frame.buffer) {
                buffer.clear_global_lines();
                if self.normal_frames.is_empty() {
                    buffer.close_undo_group();
                }
            }
        }
    }
}
