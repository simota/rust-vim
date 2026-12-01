use super::{ConfigEntry, ConfigSource};
use rv_engine::{Editor, Effect, Event, Key};
use std::{collections::VecDeque, path::PathBuf};

#[derive(PartialEq, Eq)]
enum FileReportKind {
    Read,
    ReadonlyWarning,
    Write,
}

/// Serializes sourced Ex commands and the subsequent argument-file load.
pub struct Startup {
    path: PathBuf,
    source_path: PathBuf,
    entries: VecDeque<ConfigEntry>,
    config: Option<ConfigSource>,
    active_line: Option<usize>,
    messages: Vec<String>,
    reports: Vec<rv_engine::MessageLine>,
    printed_stdout: Vec<u8>,
    stdout_buffer_capacity: Option<usize>,
    stdout_overflowed: bool,
    printed_after_confirmation: bool,
    file: Option<PathBuf>,
    opening_file: bool,
    complete: bool,
    confirmation_seen: bool,
    initial_confirmation_needs_ack: bool,
    initial_confirmation_eof_report: Option<rv_engine::StartupConfirmationReadReport>,
    completed_confirmation_report: Option<rv_engine::StartupConfirmationReadReport>,
    confirmed_readonly_warning: Option<usize>,
    initial_confirmation_interrupted: bool,
    initial_command_line_generation: Option<u64>,
    read_report: Option<rv_engine::ByteText>,
    read_report_prefix: Vec<rv_engine::MessageLine>,
    preread_warning: Vec<rv_engine::ByteText>,
    kept_message: Option<rv_engine::ByteText>,
    file_report_kind: FileReportKind,
    late_file_report: Option<rv_engine::ByteText>,
    quit_write_reports: Vec<rv_engine::ByteText>,
    source_diagnostic_line: Option<usize>,
    missing_read_line: Option<usize>,
    held_input: VecDeque<(Event, bool)>,
}
impl Startup {
    pub fn new(path: PathBuf, entries: Vec<ConfigEntry>, file: Option<PathBuf>) -> Self {
        let absolute = std::path::absolute(&path).unwrap_or_else(|_| path.clone());
        // Vim resolves directories in the script name and keeps the script's final component.
        let source_path = absolute
            .parent()
            .zip(absolute.file_name())
            .and_then(|(parent, name)| std::fs::canonicalize(parent).ok().map(|dir| dir.join(name)))
            .unwrap_or(absolute);
        Self {
            path,
            source_path,
            entries: entries.into(),
            config: None,
            active_line: None,
            messages: Vec::new(),
            reports: Vec::new(),
            printed_stdout: Vec::new(),
            stdout_buffer_capacity: None,
            stdout_overflowed: false,
            printed_after_confirmation: false,
            file,
            opening_file: false,
            complete: false,
            confirmation_seen: false,
            initial_confirmation_needs_ack: false,
            initial_confirmation_eof_report: None,
            completed_confirmation_report: None,
            confirmed_readonly_warning: None,
            initial_confirmation_interrupted: false,
            initial_command_line_generation: None,
            read_report: None,
            read_report_prefix: Vec::new(),
            preread_warning: Vec::new(),
            kept_message: None,
            file_report_kind: FileReportKind::Read,
            late_file_report: None,
            quit_write_reports: Vec::new(),
            source_diagnostic_line: None,
            missing_read_line: None,
            held_input: VecDeque::new(),
        }
    }
    pub(crate) fn from_config(path: PathBuf, config: ConfigSource, file: Option<PathBuf>) -> Self {
        let mut startup = Self::new(path, Vec::new(), file);
        startup.config = Some(config);
        startup
    }

    fn clear_commands(&mut self) {
        self.entries.clear();
        self.config = None;
    }
    pub(crate) fn prepare_initial_confirmation_response(&mut self, newline: bool) {
        self.initial_confirmation_needs_ack = !newline;
        self.initial_confirmation_eof_report = None;
    }
    pub(crate) fn require_initial_confirmation_ack(&mut self) {
        self.initial_confirmation_needs_ack = true;
    }
    pub(crate) fn take_initial_confirmation_ack(
        &mut self,
    ) -> Option<Option<rv_engine::StartupConfirmationReadReport>> {
        std::mem::take(&mut self.initial_confirmation_needs_ack)
            .then(|| self.initial_confirmation_eof_report.take())
    }
    pub(crate) fn initial_read_location(&self) -> Option<(&std::path::Path, usize)> {
        self.active_line.map(|line| (self.path.as_path(), line))
    }
    pub(crate) fn initial_confirmation_location(&self) -> (&std::path::Path, usize) {
        (
            &self.source_path,
            self.active_line.expect("sourced confirmation line"),
        )
    }
    pub(crate) fn interrupt_initial_confirmation(&mut self, editor: &mut Editor) -> Vec<Effect> {
        self.initial_confirmation_interrupted = true;
        self.initial_confirmation_needs_ack = false;
        self.initial_confirmation_eof_report = None;
        editor.cancel_startup_argument();
        self.clear_commands();
        self.active_line = None;
        let mut effects = editor.handle(Event::Interrupt);
        // The caller has already acknowledged the startup interrupt on the terminal.
        editor.clear_message();
        effects.extend(self.poll(editor));
        effects
    }
    pub(crate) fn take_initial_confirmation_report(
        &mut self,
    ) -> Option<rv_engine::StartupConfirmationReadReport> {
        self.initial_confirmation_eof_report.take().or_else(|| {
            self.read_report
                .take()
                .map(rv_engine::StartupConfirmationReadReport::Read)
        })
    }
    pub(crate) fn take_quit_write_reports(&mut self) -> Vec<rv_engine::ByteText> {
        std::mem::take(&mut self.quit_write_reports)
    }
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    pub(crate) fn source_error_header(path: &std::path::Path) -> Vec<u8> {
        let mut header = b"Error detected while processing ".to_vec();
        header.extend_from_slice(path.as_os_str().as_encoded_bytes());
        header.push(b':');
        header
    }
    pub(crate) fn preread_warning(&self) -> &[rv_engine::ByteText] {
        &self.preread_warning
    }
    pub(crate) fn acknowledge_preread_interrupt(&mut self) {
        self.preread_warning.clear();
    }
    fn finish_preread_warning(&mut self, editor: &Editor, overwritten: bool) {
        let mut rows: Vec<_> = self
            .preread_warning
            .drain(..)
            .flat_map(|line| editor.startup_message_rows(&line))
            .collect();
        if overwritten {
            rows.pop();
        }
        self.read_report_prefix
            .extend(rows.into_iter().map(Into::into));
    }
    fn capture_startup_readonly_warning(&mut self, editor: &mut Editor) {
        let Some(kind) = editor.take_startup_readonly_warning() else {
            return;
        };
        let Some(source_line) = self.active_line else {
            return;
        };
        let line = format!("line {source_line:4}:{}", rv_engine::READONLY_WARNING);
        if matches!(kind, rv_engine::StartupReadonlyWarning::BeforeRead) {
            if self.source_diagnostic_line.is_none() {
                self.preread_warning.push(rv_engine::ByteText::from_bytes(
                    &Self::source_error_header(&self.path),
                ));
            }
            self.preread_warning.push(line.into());
            self.source_diagnostic_line = Some(source_line);
            return;
        }
        if let rv_engine::StartupReadonlyWarning::Substitute { confirmed } = kind {
            if self.source_diagnostic_line.is_none() {
                let source = if confirmed {
                    &self.source_path
                } else {
                    &self.path
                };
                self.reports.push(rv_engine::format_native_message(
                    &Self::source_error_header(source),
                    false,
                ));
            }
            if confirmed {
                self.confirmed_readonly_warning = Some(self.reports.len());
            }
            self.reports.push(line.into());
            self.source_diagnostic_line = Some(source_line);
            return;
        }
        let mut warning = if self.source_diagnostic_line.is_some() {
            rv_engine::ByteText::default()
        } else {
            rv_engine::truncate_native_message(
                &Self::source_error_header(&self.path),
                usize::from(editor.dimensions().0.saturating_sub(1)),
                editor.ambiwidth(),
            )
        };
        warning.push_text(&line.into());
        if let rv_engine::StartupReadonlyWarning::Read(mut opening) = kind {
            opening.push_text(&warning);
            let mut rows = editor.startup_message_rows(&opening);
            rows.pop();
            self.read_report_prefix
                .extend(rows.into_iter().map(Into::into));
        } else {
            self.read_report.get_or_insert_default().push_text(&warning);
            self.file_report_kind = FileReportKind::ReadonlyWarning;
        }
        self.source_diagnostic_line = Some(source_line);
    }
    fn capture_write_error(&mut self, editor: &mut Editor) {
        let Some(line) = self.active_line else {
            return;
        };
        let Some(error) = editor.take_startup_write_error() else {
            return;
        };
        if let Some(opening) = error.opening {
            if error.quit {
                self.reports
                    .push(rv_engine::format_native_message(&opening.to_bytes(), false));
            } else {
                self.read_report = Some(opening);
                self.kept_message = None;
                self.file_report_kind = FileReportKind::Read;
            }
        }
        if self.source_diagnostic_line.is_none() {
            self.reports.push(rv_engine::format_native_message(
                &Self::source_error_header(&self.path),
                false,
            ));
        }
        if self.source_diagnostic_line != Some(line) {
            self.reports.push(format!("line {line:4}:").into());
            self.source_diagnostic_line = Some(line);
        }
        self.reports.push(rv_engine::format_native_message(
            &error.diagnostic.to_bytes(),
            false,
        ));
        editor.clear_message();
    }
    fn capture_message(&mut self, editor: &Editor) {
        self.confirmation_seen |= editor.substitution_is_waiting();
        if self.missing_read_line.is_some() && self.active_line == self.missing_read_line {
            return;
        }
        if self.active_line.is_some()
            && (self.read_report.is_some() || self.confirmation_seen)
            && editor.history_message_keeps_text_cursor()
        {
            self.kept_message = editor.message_bytes().map(rv_engine::ByteText::from_bytes);
            self.file_report_kind = FileReportKind::Read;
            return;
        }
        if self.active_line.is_some()
            && (!editor.command_is_pending() || editor.command_needs_response())
            && !editor.substitution_is_waiting()
            && !editor.edit_file_report_visible()
            && !editor.startup_global_report_visible()
            && let Some(message) = editor.message()
            && self.messages.last().is_none_or(|last| last != message)
        {
            self.messages.push(message.into());
        }
    }
    pub(crate) fn take_printed_stdout(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.printed_stdout)
    }
    pub(crate) fn stdout_overflowed(&self) -> bool {
        self.stdout_overflowed
    }
    pub(crate) fn printed_after_confirmation(&self) -> bool {
        self.printed_after_confirmation
    }
    pub(crate) fn take_confirmation_warning(&mut self) -> Option<Vec<rv_engine::MessageLine>> {
        self.confirmed_readonly_warning
            .take()
            .map(|warning| self.reports.drain(..=warning).collect())
    }
    pub(crate) fn take_reports_before_confirmation(&mut self) -> Vec<rv_engine::MessageLine> {
        if self.printed_stdout.is_empty() {
            Vec::new()
        } else {
            std::mem::take(&mut self.reports)
        }
    }
    pub(crate) fn take_reports_between_confirmations(&mut self) -> Vec<rv_engine::MessageLine> {
        if std::mem::take(&mut self.printed_after_confirmation) {
            std::mem::take(&mut self.reports)
        } else {
            Vec::new()
        }
    }
    pub(crate) fn take_completed_confirmation_report(
        &mut self,
    ) -> Option<rv_engine::StartupConfirmationReadReport> {
        self.completed_confirmation_report.take()
    }
    pub(crate) fn overflow_reports_before_quit(&self) -> &[rv_engine::MessageLine] {
        if self.stdout_overflowed {
            &self.reports
        } else {
            &[]
        }
    }
    fn capture_prints(&mut self, editor: &mut Editor) {
        for mut line in editor.take_startup_prints() {
            self.printed_after_confirmation |= self.confirmation_seen;
            let capacity = *self
                .stdout_buffer_capacity
                .get_or_insert_with(stdout_buffer_capacity);
            self.printed_stdout.append(&mut line);
            let flushed = (self.printed_stdout.len() - 1) / capacity * capacity;
            if flushed == 0 {
                self.reports.push(String::new().into());
            } else {
                let pending = self.printed_stdout.split_off(flushed);
                let bytes = std::mem::replace(&mut self.printed_stdout, pending);
                let display = String::from_utf8_lossy(&bytes).into_owned();
                self.reports
                    .push(rv_engine::MessageLine::new(bytes, display));
                self.stdout_overflowed = true;
            }
        }
    }
    pub fn poll(&mut self, editor: &mut Editor) -> Vec<Effect> {
        if self.complete {
            return Vec::new();
        }
        if self.initial_command_line_generation.is_none() {
            self.initial_command_line_generation = Some(editor.command_line_redraw_generation());
            if let Some(path) = self.file.as_ref() {
                editor.arm_startup_argument(path.clone());
            }
        }
        if let Some(path) = editor.take_startup_read_missing() {
            if self.missing_read_line.is_none() && self.source_diagnostic_line.is_none() {
                self.reports.push(
                    format!("Error detected while processing {}:", self.path.display()).into(),
                );
            }
            self.missing_read_line = self.active_line;
            if self.source_diagnostic_line.is_none()
                || self.source_diagnostic_line != self.active_line
            {
                self.reports
                    .push(format!("line {:4}:", self.active_line.unwrap_or(0)).into());
            }
            self.reports
                .push(format!("E484: Can't open file {}", path.display()).into());
        }
        if let Some(report) = editor.take_startup_confirmation_read_report() {
            if self.initial_confirmation_needs_ack {
                self.initial_confirmation_eof_report = Some(report);
            } else {
                self.completed_confirmation_report = Some(report);
            }
        }
        if let Some(report) = editor.take_file_read_report_text() {
            self.finish_preread_warning(editor, !self.opening_file);
            editor.take_script_normal_finished();
            if !self.opening_file {
                if self.initial_confirmation_needs_ack {
                    self.initial_confirmation_eof_report =
                        Some(rv_engine::StartupConfirmationReadReport::Read(report));
                    editor.clear_file_report();
                } else {
                    self.read_report = Some(report);
                }
                self.kept_message = None;
                self.file_report_kind = FileReportKind::Read;
            } else if self.read_report.is_some()
                || self.missing_read_line.is_some()
                || self.source_diagnostic_line.is_some()
                || self.initial_confirmation_interrupted
            {
                self.late_file_report = Some(report);
            } else if self.reports.is_empty()
                && self.initial_command_line_generation
                    != Some(editor.command_line_redraw_generation())
            {
                editor.clear_file_report();
            }
        }
        self.capture_startup_readonly_warning(editor);
        self.capture_prints(editor);
        self.capture_write_error(editor);
        self.capture_message(editor);
        if editor.command_is_pending() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        for _ in 0..64 {
            if let Some(line) = self.active_line.take() {
                for message in self.messages.drain(..) {
                    self.reports
                        .push(format!("{}:{line}: {message}", self.path.display()).into());
                }
            }
            let entry = self.entries.pop_front().or_else(|| {
                self.config
                    .as_mut()?
                    .next_entry(!editor.cpoptions_contains(b'C'))
            });
            match entry {
                Some(ConfigEntry::Diagnostic { line, message }) => {
                    self.reports.push(
                        (if line == 0 {
                            message
                        } else {
                            format!("{}:{line}: {message}", self.path.display())
                        })
                        .into(),
                    );
                }
                Some(ConfigEntry::Command { line, text }) => {
                    self.active_line = Some(line);
                    let next = editor.execute_script_ex_from(&text, &self.source_path, line);
                    let quit = next.contains(&Effect::Quit);
                    effects.extend(next);
                    self.capture_startup_readonly_warning(editor);
                    self.capture_prints(editor);
                    self.capture_write_error(editor);
                    self.capture_message(editor);
                    if quit {
                        editor.disarm_startup_argument();
                        self.complete = true;
                        return effects;
                    }
                    if editor.command_is_pending() {
                        return effects;
                    }
                }
                None => {
                    self.config = None;
                    editor.disarm_startup_argument();
                    if let Some(path) = self.file.take() {
                        let buffer = editor
                            .window(editor.active_window_id())
                            .expect("active window")
                            .buffer_id();
                        let named = editor
                            .buffer_number(buffer)
                            .and_then(|number| editor.buffer_name_by_number(number))
                            .is_some();
                        let meta = if !named && editor.buffer().version() != 0 {
                            match std::fs::metadata(&path) {
                                Ok(meta) => Some(rv_core::FileMeta {
                                    modified: meta.modified().ok(),
                                    len: meta.len(),
                                }),
                                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                                Err(error) => {
                                    self.reports
                                        .push(format!("{}: {error}", path.display()).into());
                                    None
                                }
                            }
                        } else {
                            None
                        };
                        let next = editor.open_startup_file(path, meta);
                        if !next.is_empty() {
                            self.opening_file = true;
                            effects.extend(next);
                            return effects;
                        }
                    }
                    if self.opening_file
                        && !self.reports.is_empty()
                        && self.missing_read_line.is_none()
                        && self.source_diagnostic_line.is_none()
                    {
                        if editor.edit_file_report_visible()
                            && let Some(bytes) = editor.message_bytes()
                        {
                            let display = rv_engine::format_native_message(bytes, false)
                                .display()
                                .to_owned();
                            self.reports
                                .push(rv_engine::MessageLine::new(bytes.to_vec(), display));
                        } else if let Some(message) = editor.message() {
                            self.reports.push(message.to_owned().into());
                        }
                        self.opening_file = false;
                    }
                    editor.record_startup_jump();
                    self.complete = true;
                    self.finish_preread_warning(editor, false);
                    let mut output = std::mem::take(&mut self.read_report_prefix);
                    if let Some(mut report) = self.read_report.take() {
                        if let Some(kept) = self.kept_message.as_ref() {
                            report.push_text(kept);
                        }
                        let bytes = report.to_bytes();
                        let display = rv_engine::format_native_message(&bytes, false)
                            .display()
                            .to_owned();
                        output.push(rv_engine::MessageLine::new(bytes, display));
                        output.append(&mut self.reports);
                        editor.show_startup_message_lines_output(
                            output,
                            self.late_file_report
                                .take()
                                .or_else(|| self.kept_message.take()),
                        );
                    } else if self.missing_read_line.is_some()
                        || self.source_diagnostic_line.is_some()
                        || self.initial_confirmation_interrupted
                        || !self.printed_stdout.is_empty()
                    {
                        output.append(&mut self.reports);
                        editor.show_startup_message_lines_output(
                            output,
                            self.late_file_report.take(),
                        );
                    } else {
                        editor.show_message_lines_output(std::mem::take(&mut self.reports));
                    }
                    if self.stdout_overflowed || self.printed_after_confirmation {
                        editor.scroll_startup_output_to_end();
                    }
                    effects.extend(self.release_input(editor));
                    return effects;
                }
            }
        }
        effects.push(Effect::ContinueInput);
        effects
    }
    fn resolve_missing_argument(&self, editor: &mut Editor, effects: Vec<Effect>) -> Vec<Effect> {
        let mut result = Vec::new();
        for effect in effects {
            let load = match &effect {
                Effect::LoadFile { request, path } => Some((*request, path, Default::default())),
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => Some((*request, path, options.clone())),
                _ => None,
            };
            if let Some((request, path, options)) = load
                && editor.is_startup_argument_load(request)
                && let Some(loaded) = crate::fileio::missing_startup_file(path, options)
            {
                result.extend(editor.handle(Event::FileLoadedConfigured {
                    request,
                    result: Ok(loaded),
                    empty_buffer: true,
                }));
            } else {
                result.push(effect);
            }
        }
        result
    }
    fn release_input(&mut self, editor: &mut Editor) -> Vec<Effect> {
        let mut effects = Vec::new();
        while !editor.command_needs_response()
            || editor
                .history_output()
                .is_some_and(|output| output.starts_on_blank_screen())
        {
            let Some((event, lookahead)) = self.held_input.pop_front() else {
                break;
            };
            effects.extend(editor.handle_with_terminal_lookahead(event, lookahead));
            if effects.contains(&Effect::Quit) {
                break;
            }
        }
        effects
    }
    pub fn handle(&mut self, editor: &mut Editor, event: Event) -> Vec<Effect> {
        self.handle_with_terminal_lookahead(editor, event, false)
    }

    pub(crate) fn handle_with_terminal_lookahead(
        &mut self,
        editor: &mut Editor,
        event: Event,
        lookahead: bool,
    ) -> Vec<Effect> {
        if self.complete
            && event == Event::Interrupt
            && editor
                .history_output()
                .is_some_and(|output| output.starts_on_blank_screen() && !output.more())
        {
            return Vec::new();
        }
        if !self.complete {
            match event {
                Event::Interrupt
                | Event::TerminalKey(Key::Char('\x03'))
                | Event::Key(Key::Char('\x03')) => {
                    editor.cancel_startup_argument();
                    self.clear_commands();
                    if let Some(line) = self.active_line {
                        self.reports.push(
                            format!("{}:{line}: 設定の実行を中断しました", self.path.display())
                                .into(),
                        );
                    }
                }
                // The last file's acknowledgement can open a command line.
                Event::TerminalKey(_) | Event::Key(_) | Event::Paste(_)
                    if !(editor.command_needs_response()
                        || self.opening_file && editor.command_line().is_some()) =>
                {
                    self.held_input.push_back((event, lookahead));
                    return Vec::new();
                }
                _ => {}
            }
        }
        let next = editor.handle_with_terminal_lookahead(event, lookahead);
        let mut effects = self.resolve_missing_argument(editor, next);
        let quit = effects.contains(&Effect::Quit);
        if !self.complete
            && let Some((mut opening, report)) =
                editor.take_startup_write_report(self.file.as_deref(), quit)
        {
            let after_normal = editor.take_script_normal_finished();
            let mut warning_rows = self
                .read_report
                .as_ref()
                .filter(|_| self.file_report_kind == FileReportKind::ReadonlyWarning)
                .map(|warning| editor.startup_message_rows(warning))
                .unwrap_or_default();
            if quit {
                self.quit_write_reports.extend(
                    warning_rows
                        .into_iter()
                        .skip(1)
                        .map(rv_engine::ByteText::from),
                );
                opening.push_text(&report);
                self.quit_write_reports.push(opening);
            } else {
                if after_normal
                    && (self.file_report_kind == FileReportKind::Write
                        || self.file_report_kind == FileReportKind::Read
                            && self.source_diagnostic_line.is_none())
                    && let Some(previous) = self.read_report.as_mut()
                {
                    if let Some(kept) = self.kept_message.as_ref() {
                        previous.push_text(kept);
                    }
                    previous.push_text(&opening);
                } else {
                    warning_rows.pop();
                    let mut prefix: rv_engine::ByteText = warning_rows.concat().into();
                    prefix.push_text(&opening);
                    self.read_report = Some(prefix);
                }
                self.kept_message = Some(report);
                self.file_report_kind = FileReportKind::Write;
                editor.clear_message();
            }
        }
        if quit {
            self.capture_prints(editor);
            editor.disarm_startup_argument();
            self.complete = true;
            return effects;
        }
        effects.extend(self.poll(editor));
        if self.complete {
            effects.extend(self.release_input(editor));
        }
        effects
    }
}

fn stdout_buffer_capacity() -> usize {
    use std::{os::fd::AsFd, os::unix::fs::MetadataExt};

    let max = libc::BUFSIZ as usize;
    std::io::stdout()
        .as_fd()
        .try_clone_to_owned()
        .ok()
        .and_then(|fd| std::fs::File::from(fd).metadata().ok())
        .and_then(|metadata| usize::try_from(metadata.blksize()).ok())
        .filter(|&size| size > 0)
        .map_or(max, |size| max.min(size))
}

#[cfg(test)]
mod confirmation_interrupt_tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn final_file_acknowledgement_delivers_following_command_line_keys() {
        for (prompt, input) in [(':', "set number"), ('/', "row-03")] {
            let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
            editor.handle(Event::Resize { cols: 12, rows: 24 });
            editor
                .set_option("shortmess", rv_engine::OptionValue::Str("filnxToOS".into()))
                .unwrap();
            let mut startup = Startup::new(
                "init.vim".into(),
                Vec::new(),
                Some("long-file-name-for-startup-confirmation".into()),
            );
            let effects = startup.poll(&mut editor);
            let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                panic!("startup must request its final file");
            };
            startup.handle(
                &mut editor,
                Event::FileLoaded {
                    request: *request,
                    result: Ok(rv_core::Loaded {
                        text: "row-01\nrow-02\nrow-03".into(),
                        readonly: false,
                        options: rv_core::FileOptions::default(),
                        recovery: None,
                        roundtrip_warning: false,
                        meta: Some(rv_core::FileMeta {
                            len: 21,
                            modified: None,
                        }),
                    }),
                },
            );
            assert!(editor.history_output().unwrap().opening_file_report());
            startup.handle(&mut editor, Event::Key(Key::Char(prompt)));
            for key in input.chars() {
                startup.handle(&mut editor, Event::Key(Key::Char(key)));
            }
            assert_eq!(editor.command_line(), Some(input));
        }
    }

    #[test]
    fn acknowledged_second_confirmation_interrupt_leaves_no_status_message() {
        for initial in ["", "abc\nnext\nlast\nend"] {
            let mut editor =
                Editor::with_text(initial.into()).with_ex_handler(Rc::new(rv_ex::Executor));
            let mut startup = Startup::new(
                "init.vim".into(),
                crate::config::parse_config(b"s/^/Z/c\ns/^/Q/c\nnormal! iT\n"),
                None,
            );
            startup.poll(&mut editor);
            assert!(editor.substitution_is_waiting());
            startup.handle(&mut editor, Event::Key(Key::Char('y')));
            assert!(editor.substitution_is_waiting());
            let expected = format!("Z{initial}");
            assert_eq!(editor.buffer().text(), expected);
            startup.interrupt_initial_confirmation(&mut editor);
            assert!(startup.is_complete());
            assert!(!editor.substitution_is_waiting());
            assert_eq!(editor.buffer().text(), expected);
            assert_eq!(editor.mode(), rv_engine::Mode::Normal);
            assert!(editor.message().is_none());
        }
    }
}
