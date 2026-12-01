use std::rc::Rc;

use crate::{Editor, Effect, QueuedKey, RequestId};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilenameExpansionOptions {
    pub fileignorecase: bool,
    pub wildignorecase: bool,
    pub wildignore: std::ffi::OsString,
    pub suffixes: std::ffi::OsString,
    pub filename_characters: crate::FilenameCharacters,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FilenameModifierOptions {
    pub identifiers: crate::IdentifierCharacters,
    pub filename_characters: crate::FilenameCharacters,
    pub shell: std::path::PathBuf,
    pub command_flag: std::ffi::OsString,
    pub shell_xquote: std::ffi::OsString,
    pub shell_xescape: std::ffi::OsString,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedFilename {
    pub value: std::path::PathBuf,
    pub absolute: std::path::PathBuf,
}

impl From<std::path::PathBuf> for ResolvedFilename {
    fn from(path: std::path::PathBuf) -> Self {
        Self {
            value: path.clone(),
            absolute: path,
        }
    }
}
impl From<&str> for ResolvedFilename {
    fn from(path: &str) -> Self {
        std::path::PathBuf::from(path).into()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameDiagnostic {
    pub message: String,
    pub display: Option<String>,
}
impl From<String> for FilenameDiagnostic {
    fn from(message: String) -> Self {
        Self {
            message,
            display: None,
        }
    }
}
impl From<&str> for FilenameDiagnostic {
    fn from(message: &str) -> Self {
        message.to_owned().into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExWarningPolicy {
    Continue,
    Stop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageAcknowledgement {
    ReadonlyInterrupt,
    ReadonlySubstitute,
    ReadonlyHistory,
    Continue,
    Quit,
}

#[derive(Clone)]
struct PendingWarning {
    message: String,
    policy: ExWarningPolicy,
}

struct PendingOption {
    name: &'static str,
    messages: Vec<crate::MessageLine>,
    silence: crate::ExSilence,
    after: rv_core::ByteText,
}

pub(super) struct PendingEx {
    pub request: RequestId,
    pub command: rv_core::ByteText,
    load_command: Option<rv_core::ByteText>,
    load_command_silence: crate::ExSilence,
    suffix_silence: crate::ExSilence,
    file_transition_output: Option<FileContinuationOutput>,
    pub(super) read_after_output: bool,
    input: Option<QueuedKey>,
    pub(super) filename: bool,
    filename_command_scroll: usize,
    option: Option<PendingOption>,
    filename_source: Option<std::path::PathBuf>,
    filename_messages: Vec<crate::MessageLine>,
    filename_warning: Option<String>,
    suppress_filename_error: bool,
    resolved: Vec<std::path::PathBuf>,
    warning: Option<PendingWarning>,
    pub(super) previous_command: Option<rv_core::ByteText>,
}

pub(super) struct FileContinuationOutput {
    pub(super) lines: Vec<crate::MessageLine>,
    pub(super) background: crate::history_output::HistoryBackground,
    pub(super) retain_previous_message: bool,
    pub(super) scroll: Option<usize>,
}

impl PendingEx {
    pub(super) fn is_expansion(&self) -> bool {
        self.filename || self.option.is_some()
    }
}

/// 実装の所有者は実行ファイル。engineからrv-exへは依存しない。
pub trait ExHandler {
    /// Applies file-origin option arguments without dispatching Ex commands.
    fn apply_modeline(
        &self,
        _editor: &mut Editor,
        _arguments: &rv_core::ByteText,
    ) -> Result<(), crate::MessageLine> {
        Ok(())
    }
    fn command_line_special_key(&self, _code: i32, _modifiers: u8) -> Option<rv_core::ByteText> {
        None
    }
    fn complete_command_line(
        &self,
        _editor: &Editor,
        _command: &str,
    ) -> crate::CommandLineCompletion {
        crate::CommandLineCompletion::Unavailable
    }
    fn completion_filename_expression(
        &self,
        _editor: &Editor,
        _pattern: &rv_core::ByteText,
    ) -> Option<crate::FilenameCompletionExpression> {
        None
    }
    fn accepts_quoted_tab(&self, _command: &str) -> bool {
        true
    }
    fn complete_command_line_text(
        &self,
        editor: &Editor,
        command: &rv_core::ByteText,
    ) -> crate::CommandLineCompletion {
        if command.has_raw_bytes() {
            return crate::CommandLineCompletion::Unavailable;
        }
        self.complete_command_line(editor, command.as_str())
    }
    fn list_command_line_text(
        &self,
        editor: &Editor,
        command: &rv_core::ByteText,
    ) -> crate::CommandLineCompletion {
        self.complete_command_line_text(editor, command)
    }
    fn complete_interactive_command_line(
        &self,
        editor: &Editor,
        command: &rv_core::ByteText,
        list: bool,
    ) -> crate::CommandLineCompletion {
        if list {
            self.list_command_line_text(editor, command)
        } else {
            self.complete_command_line_text(editor, command)
        }
    }
    fn execute(&self, editor: &mut Editor, command: &str) -> Result<Vec<Effect>, String>;
    fn execute_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        if command.has_raw_bytes() {
            // #TODO(agent): UNVERIFIED rv-ex arguments and continuations need byte provenance.
            return Err("原バイトを含むExコマンドの実行は未対応です".into());
        }
        self.execute(editor, command.as_str())
    }

    fn execute_text_with_messages(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
        _messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_text(editor, command)
    }

    fn resume_range_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        if command.has_raw_bytes() {
            return self.execute_text(editor, command);
        }
        self.resume_range(editor, command.as_str(), messages)
    }
    fn resume_range(
        &self,
        editor: &mut Editor,
        command: &str,
        _messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute(editor, command)
    }
    fn resume_option_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        if command.has_raw_bytes() {
            return Err("原バイトを含むオプション継続には未対応です".into());
        }
        self.resume_option(editor, command.as_str(), messages)
    }
    fn skip_filename_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        if command.has_raw_bytes() {
            return Err("原バイトを含むファイル名継続には未対応です".into());
        }
        self.skip_filename(editor, command.as_str())
    }
    fn resume_filenames_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
        paths: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        if command.has_raw_bytes() {
            return Err("原バイトを含むファイル名継続には未対応です".into());
        }
        self.resume_filenames(editor, command.as_str(), paths)
    }
    fn resume_filenames_warned_text(
        &self,
        editor: &mut Editor,
        command: &rv_core::ByteText,
        paths: Vec<std::path::PathBuf>,
    ) -> Result<(Vec<Effect>, ExWarningPolicy), String> {
        if command.has_raw_bytes() {
            return Err("原バイトを含むファイル名継続には未対応です".into());
        }
        self.resume_filenames_warned(editor, command.as_str(), paths)
    }
    fn resume_option(
        &self,
        _editor: &mut Editor,
        _command: &str,
        _messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        Err("オプション展開後の継続には未対応です".into())
    }
    fn resume_filenames_warned(
        &self,
        _editor: &mut Editor,
        _command: &str,
        _paths: Vec<std::path::PathBuf>,
    ) -> Result<(Vec<Effect>, ExWarningPolicy), String> {
        Err("警告付きのファイル名解決には未対応です".into())
    }
    fn resume_filenames(
        &self,
        editor: &mut Editor,
        command: &str,
        mut paths: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        self.resume_filename(editor, command, paths.pop().expect("resolved filename"))
    }
    fn skip_filename(&self, _editor: &mut Editor, _command: &str) -> Result<Vec<Effect>, String> {
        Err("ファイル名展開を省略した後の継続には未対応です".into())
    }
    fn resume_filename(
        &self,
        _editor: &mut Editor,
        _command: &str,
        _path: std::path::PathBuf,
    ) -> Result<Vec<Effect>, String> {
        Err("ファイル名解決後の継続には未対応です".into())
    }
}

impl Editor {
    /// Apply a modifier while running a synchronous Ex operation.
    pub fn with_ex_silence<T>(
        &mut self,
        silence: crate::ExSilence,
        execute: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let silence = silence.with_parent(self.ex_suffix_silence);
        let previous = std::mem::replace(&mut self.ex_suffix_silence, silence);
        let result = execute(self);
        self.ex_suffix_silence = previous;
        result
    }

    /// A sourced command must finish before its caller submits the next line.
    pub fn command_is_pending(&self) -> bool {
        self.pending_filename_completion.is_some()
            || self.pending_readonly.is_some()
            || self.pending_shell.is_some()
            || self.pending_load.is_some()
            || self.quickfix.read_pending()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
            || self.pending_ex.is_some()
            || self.history_report_is_pending()
            || self.pending_history_output.is_some()
            || self.pending_history_continuation.is_some()
            || self.pending_substitute.is_some()
            || !self.normal_frames.is_empty()
            || self.global.is_some()
            || !self.input.is_empty()
            || self.pending_mapping.is_some()
            || self.command_line.is_some()
            || self.command_needs_response()
    }

    pub fn command_needs_response(&self) -> bool {
        self.message_acknowledgement.is_some()
            || self.history_output.is_some()
            || self.substitution_is_waiting()
            || self.range_confirmation_is_pending()
    }

    /// The startup controller sources one configuration file. Vim assigns it ID 1.
    pub fn active_startup_script_id(&self) -> Option<u32> {
        self.script_ex_active.then_some(1)
    }

    pub fn active_startup_source(&self) -> Option<(&std::path::Path, usize)> {
        self.startup_source
            .as_ref()
            .map(|(path, line)| (path.as_path(), *line))
    }

    pub fn ex_is_interactive(&self) -> bool {
        !self.script_ex_active && self.current_input.is_some()
    }

    pub fn execute_script_ex(&mut self, command: &str) -> Vec<Effect> {
        self.execute_script_ex_with_source(command, None)
    }

    pub fn execute_script_ex_from(
        &mut self,
        command: &str,
        path: &std::path::Path,
        line: usize,
    ) -> Vec<Effect> {
        self.execute_script_ex_with_source(command, Some((path.to_path_buf(), line)))
    }

    fn execute_script_ex_with_source(
        &mut self,
        command: &str,
        source: Option<(std::path::PathBuf, usize)>,
    ) -> Vec<Effect> {
        self.current_input = Some(QueuedKey {
            key: crate::Key::Enter,
            source: crate::KeySource::Script,
            remap: false,
        });
        self.input_silent = false;
        self.script_ex_active = true;
        self.startup_source = source;
        let effects = self.execute_ex(command);
        if !self.command_is_pending() {
            self.clear_script_ex_context();
        }
        effects
    }

    pub(super) fn clear_script_ex_context(&mut self) {
        self.script_ex_active = false;
        self.startup_source = None;
    }

    pub fn message_acknowledgement(&self) -> Option<MessageAcknowledgement> {
        self.message_acknowledgement
    }

    fn continue_ex_warning(&mut self, warning: Option<PendingWarning>, effects: &mut Vec<Effect>) {
        let Some(warning) = warning else {
            return;
        };
        if let Some(next) = self.pending_ex.as_mut() {
            if next.warning.is_none() {
                next.warning = Some(warning);
            }
            return;
        }
        if effects.contains(&Effect::Quit) {
            if warning.policy == ExWarningPolicy::Continue {
                return;
            }
            effects.retain(|effect| *effect != Effect::Quit);
            self.message_acknowledgement = Some(MessageAcknowledgement::Quit);
        } else {
            self.message_acknowledgement = Some(MessageAcknowledgement::Continue);
        }
        if self.message.is_none() {
            self.message = Some(warning.message);
        }
    }

    pub fn report_ex_diagnostic(&mut self, message: String, policy: ExWarningPolicy) {
        let previous = self
            .pending_ex
            .as_ref()
            .and_then(|pending| pending.previous_command.clone());
        self.fail_global();
        if self.report_ex_warning(message, policy) {
            self.last_command = previous;
            self.preserve_ex_command_register();
        }
    }
    fn report_ex_warning(&mut self, warning: String, policy: ExWarningPolicy) -> bool {
        self.flush_generated_input();
        let mut stopped_tail = false;
        if let Some(pending) = self.pending_ex.as_mut() {
            if policy == ExWarningPolicy::Stop {
                stopped_tail = !pending.command.is_empty();
                pending.command.truncate(0);
            }
            pending.warning = Some(PendingWarning {
                message: warning.clone(),
                policy,
            });
        }
        self.message = Some(warning);
        stopped_tail
    }
    pub fn with_ex_handler(mut self, handler: Rc<dyn ExHandler>) -> Self {
        self.ex_handler = Some(handler);
        self
    }

    /// Keep the previous colon register when execution stops before a trailing command.
    pub fn preserve_ex_command_register(&mut self) {
        self.preserve_ex_command_register = true;
    }

    pub fn execute_ex(&mut self, command: &str) -> Vec<Effect> {
        self.execute_ex_text(&command.into())
    }
    pub fn execute_ex_text(&mut self, command: &rv_core::ByteText) -> Vec<Effect> {
        self.with_journal_effects(|editor| {
            editor.with_script_events(|editor| {
                editor.execute_ex_text_inner(command, false, Vec::new())
            })
        })
    }
    pub(super) fn execute_ex_text_retaining_output(
        &mut self,
        command: &rv_core::ByteText,
    ) -> Vec<Effect> {
        self.execute_ex_text_inner(command, true, Vec::new())
    }
    pub(super) fn execute_ex_text_with_message(
        &mut self,
        command: &rv_core::ByteText,
        message: crate::MessageLine,
    ) -> Vec<Effect> {
        self.execute_ex_text_inner(command, false, vec![message])
    }
    pub(super) fn execute_ex_text_retaining_messages(
        &mut self,
        command: &rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
    ) -> Vec<Effect> {
        self.execute_ex_text_inner(command, true, messages)
    }
    fn execute_ex_text_inner(
        &mut self,
        command: &rv_core::ByteText,
        retain_output: bool,
        preceding_messages: Vec<crate::MessageLine>,
    ) -> Vec<Effect> {
        self.sync_undo_time();
        self.preserve_ex_command_register = false;
        let redraw = self.screen_redraw_generation;
        if self.pending_ex.is_some()
            || self.pending_shell.is_some()
            || self.range_confirmation_is_pending()
        {
            self.message = Some("前のExコマンドのI/O完了をお待ちください".into());
            return Vec::new();
        }
        if self.global.is_none() && self.normal_frames.is_empty() {
            self.range_confirmation_output = None;
            self.range_confirmation_io = None;
            self.range_confirmation_deferred = None;
        }
        if !retain_output
            && !matches!(
                self.message_acknowledgement,
                Some(
                    MessageAcknowledgement::ReadonlySubstitute
                        | MessageAcknowledgement::ReadonlyHistory
                )
            )
            && !self.retain_history_message()
        {
            self.clear_history_report();
            self.message = None;
            self.text_cursor_message = None;
        }
        let mut kept_file_report =
            (retain_output && preceding_messages.is_empty() && self.edit_file_report_visible())
                .then(|| {
                    crate::MessageLine::new(
                        self.message_bytes().unwrap().to_vec(),
                        self.presentation_message().unwrap().to_owned(),
                    )
                });
        let mut effects = if let Some(handler) = self.ex_handler.clone() {
            // take()では、再入したExから同じハンドラーを呼べなくなる。
            let result = if preceding_messages.is_empty() {
                handler.execute_text(self, command)
            } else {
                handler.execute_text_with_messages(self, command, preceding_messages)
            };
            match result {
                Ok(effects) => effects,
                Err(message) => {
                    self.mark_shell_ack_command_failed();
                    self.fail_global();
                    if self.startup_write_error.is_some() {
                        kept_file_report = None;
                        self.report_message(message);
                    } else if let Some(report) = kept_file_report.take() {
                        let mut lines = self
                            .text_cursor_message
                            .as_ref()
                            .filter(|previous| previous.text == message)
                            .and_then(|previous| previous.lines.clone())
                            .unwrap_or_else(|| vec![message.into()]);
                        lines.insert(0, report);
                        self.report_text_cursor_message_lines(lines);
                    } else if !self.show_error_after_completion_input(&message)
                        && !self.show_silent_global_error(&message)
                    {
                        self.message = Some(message);
                        self.show_silent_normal_error();
                    }
                    self.flush_generated_input();
                    Vec::new()
                }
            }
        } else {
            let effects = if command.has_raw_bytes() {
                self.message = Some("原バイトを含むExコマンドの実行は未対応です".into());
                Vec::new()
            } else {
                self.file_command(command.as_str())
            };
            if effects.is_empty() && self.message.is_some() {
                self.flush_generated_input();
            }
            effects
        };
        if self.pending_ex.is_none()
            && self.pending_load.is_none()
            && self.pending_save.is_none()
            && self.pending_shell.is_none()
            && self.history_output.is_none()
            && self.global.is_none()
            && self.normal_frames.is_empty()
            && !(self.startup_source.is_some() && self.substitution_is_waiting())
            && !self.edit_file_report_visible()
            && let Some(message) = self.message.as_ref()
            && let Some(report) = kept_file_report
        {
            let mut lines = self
                .text_cursor_message
                .as_ref()
                .filter(|previous| previous.text == *message)
                .map(|previous| {
                    previous.lines.clone().unwrap_or_else(|| {
                        vec![crate::MessageLine::new(
                            previous.bytes.clone(),
                            previous.display.clone(),
                        )]
                    })
                })
                .unwrap_or_else(|| message.lines().map(|line| line.to_owned().into()).collect());
            lines.insert(0, report);
            self.report_text_cursor_message_lines(lines);
        }
        self.activate_text_cursor_lines();
        if self.screen_redraw_generation != redraw
            || effects
                .iter()
                .any(|effect| matches!(effect, Effect::RunShell { .. }))
        {
            self.finish_redrawn_completion_diagnostic();
        }
        if self.command_line.is_none() && self.message.is_some() {
            self.command_line_echo = None;
        }
        effects.splice(0..0, self.clipboard_write_effects());
        self.activate_history_report();
        effects
    }

    pub fn defer_ex_after_save(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
    ) -> Result<(), String> {
        if self.pending_ex.is_some() || !self.is_pending_save(request) {
            return Err("Exの継続を保存要求へ結び付けられません".into());
        }
        self.pending_ex = Some(PendingEx {
            request,
            command,
            load_command: None,
            load_command_silence: crate::ExSilence::Inherit,
            suffix_silence: self.ex_suffix_silence,
            file_transition_output: None,
            read_after_output: false,
            input: self.current_input,
            filename: false,
            filename_command_scroll: 0,
            option: None,
            filename_source: None,
            filename_messages: Vec::new(),
            filename_warning: None,
            suppress_filename_error: false,
            resolved: Vec::new(),
            warning: None,
            previous_command: self.last_command.clone(),
        });
        Ok(())
    }

    pub fn defer_edit_after_autowrite(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
        after_load: Option<rv_core::ByteText>,
    ) -> Result<(), String> {
        self.defer_ex_after_save(request, command)?;
        self.pending_ex
            .as_mut()
            .expect("deferred save")
            .load_command = after_load;
        Ok(())
    }

    pub(super) fn transfer_ex_after_autowrite(&mut self, saved: RequestId, load: RequestId) {
        if let Some(pending) = self
            .pending_ex
            .as_mut()
            .filter(|pending| pending.request == saved)
        {
            pending.request = load;
        }
    }

    pub fn defer_ex_after_load(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
    ) -> Result<(), String> {
        if self.pending_ex.is_some() || !self.is_pending_load(request) {
            return Err("Exの継続を読込要求へ結び付けられません".into());
        }
        self.defer_ex_after_request(request, command)
    }

    /// Run `command` once `request` finishes (see `finish_ex_io()`).
    pub(super) fn defer_ex_after_request(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
    ) -> Result<(), String> {
        if self.pending_ex.is_some() {
            return Err("Exの継続を要求へ結び付けられません".into());
        }
        self.pending_ex = Some(PendingEx {
            request,
            command,
            load_command: None,
            load_command_silence: crate::ExSilence::Inherit,
            suffix_silence: self.ex_suffix_silence,
            file_transition_output: None,
            read_after_output: false,
            input: self.current_input,
            filename: false,
            filename_command_scroll: 0,
            option: None,
            filename_source: None,
            filename_messages: Vec::new(),
            filename_warning: None,
            suppress_filename_error: false,
            resolved: Vec::new(),
            warning: None,
            previous_command: self.last_command.clone(),
        });
        Ok(())
    }

    pub fn defer_read_after_ex_output(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
        messages: &[crate::MessageLine],
    ) -> Result<(), String> {
        self.defer_ex_after_load(request, command)?;
        if self.retain_silent_read_messages(messages) {
            return Ok(());
        }
        let pending = self.pending_ex.as_mut().expect("deferred read");
        pending.read_after_output = self
            .history_output
            .as_ref()
            .is_some_and(|output| !output.more() && output.has_ex_output_prefix(messages));
        Ok(())
    }

    pub fn defer_edit_command_after_load(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
        after: rv_core::ByteText,
    ) -> Result<(), String> {
        self.defer_ex_after_load(request, after)?;
        self.pending_ex
            .as_mut()
            .expect("deferred load")
            .load_command = Some(command);
        Ok(())
    }

    pub fn resolve_ex_filename(
        &mut self,
        path: std::path::PathBuf,
        command: rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        self.resolve_ex_filename_with_history(path, command, Vec::new())
    }

    pub fn resolve_ex_filename_with_history(
        &mut self,
        path: std::path::PathBuf,
        command: rv_core::ByteText,
        resolved: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_ex.is_some()
            || self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.ex_handler.is_none()
        {
            return Err("ファイル名解決を開始できません".into());
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_ex = Some(PendingEx {
            request,
            command,
            load_command: None,
            load_command_silence: crate::ExSilence::Inherit,
            suffix_silence: self.ex_suffix_silence,
            file_transition_output: None,
            read_after_output: false,
            input: self.current_input,
            filename: true,
            filename_command_scroll: 0,
            option: None,
            filename_source: Some(path.clone()),
            filename_messages: Vec::new(),
            filename_warning: None,
            suppress_filename_error: false,
            resolved,
            warning: None,
            previous_command: self.last_command.clone(),
        });
        Ok(vec![Effect::ResolveFilename { request, path }])
    }

    pub fn expand_ex_option(
        &mut self,
        name: &'static str,
        value: std::ffi::OsString,
        command: rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.expand_ex_option_with_silence(
            name,
            value,
            command,
            messages,
            crate::ExSilence::Inherit,
            rv_core::ByteText::default(),
        )
    }

    pub fn expand_ex_option_with_silence(
        &mut self,
        name: &'static str,
        value: std::ffi::OsString,
        command: rv_core::ByteText,
        messages: Vec<crate::MessageLine>,
        silence: crate::ExSilence,
        after: rv_core::ByteText,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.resolve_ex_filename(std::path::PathBuf::from(value), command)?;
        let Effect::ResolveFilename { request, path } = effects.pop().expect("option request")
        else {
            unreachable!()
        };
        let pending = self.pending_ex.as_mut().expect("option request");
        pending.filename = false;
        pending.option = Some(PendingOption {
            name,
            messages,
            silence,
            after,
        });
        Ok(vec![Effect::ExpandOption {
            identifiers: Box::new(self.identifier_characters()),
            request,
            value: path.into_os_string(),
        }])
    }

    pub(super) fn finish_option_expansion(
        &mut self,
        request: RequestId,
        result: Result<std::ffi::OsString, rv_core::IoError>,
    ) -> Vec<Effect> {
        if self
            .pending_ex
            .as_ref()
            .is_none_or(|pending| pending.request != request || pending.option.is_none())
        {
            return Vec::new();
        }
        let pending = self.pending_ex.take().expect("matching option request");
        self.message = None;
        self.text_cursor_message = None;
        self.current_input = pending.input;
        let PendingOption {
            name,
            messages,
            silence,
            after,
        } = pending.option.expect("option continuation");
        if silence != crate::ExSilence::Inherit && !messages.is_empty() {
            self.report_text_cursor_message_lines(messages.clone());
        }
        let handler = self.ex_handler.clone().expect("option handler");
        let applied = result
            .map_err(|error| error.0)
            .and_then(|value| self.set_option(name, crate::OptionValue::Str(value)));
        let result = match applied {
            Ok(()) => handler.resume_option_text(self, &pending.command, messages),
            Err(_) if silence == crate::ExSilence::MessagesAndErrors => {
                handler.execute_text_with_messages(self, &after, messages)
            }
            Err(error) => Err(error),
        };
        let mut effects = match result {
            Ok(effects) => effects,
            Err(message) => {
                self.fail_global();
                self.message = Some(message);
                self.flush_generated_input();
                Vec::new()
            }
        };
        self.activate_text_cursor_lines();
        if let Some(next) = self.pending_ex.as_mut() {
            next.previous_command = pending.previous_command;
        }
        self.continue_ex_warning(pending.warning, &mut effects);
        effects.splice(0..0, self.clipboard_write_effects());
        if effects.contains(&Effect::Quit) {
            self.cancel_normal();
            self.cancel_global();
            self.input.clear();
        } else {
            effects.extend(self.drain_input());
        }
        effects
    }

    pub fn match_ex_filename(
        &mut self,
        path: std::path::PathBuf,
        command: rv_core::ByteText,
        resolved: Vec<std::path::PathBuf>,
        candidates: Vec<std::path::PathBuf>,
        same_file: bool,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.resolve_ex_filename_with_history(path, command, resolved)?;
        let Effect::ResolveFilename { request, path } = effects.pop().expect("filename request")
        else {
            unreachable!("filename request")
        };
        Ok(vec![Effect::MatchFilename {
            request,
            path,
            candidates,
            ignore_case: self.fileignorecase(),
            same_file,
        }])
    }

    pub fn modify_ex_filename(
        &mut self,
        path: std::path::PathBuf,
        modifiers: String,
        command: rv_core::ByteText,
        resolved: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.resolve_ex_filename_with_history(path, command, resolved)?;
        let Effect::ResolveFilename { request, path } = effects.pop().expect("filename request")
        else {
            unreachable!("filename request")
        };
        Ok(vec![Effect::ModifyFilename {
            request,
            path,
            modifiers,
            options: Box::new(FilenameModifierOptions {
                identifiers: self.identifier_characters(),
                filename_characters: self.filename_characters(),
                shell: self.shell(),
                command_flag: self.shell_command_flag(),
                shell_xquote: self.shell_xquote(),
                shell_xescape: self.shell_xescape(),
            }),
        }])
    }

    pub fn expand_ex_filename_environment(
        &mut self,
        path: std::path::PathBuf,
        command: rv_core::ByteText,
        resolved: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.resolve_ex_filename_with_history(path, command, resolved)?;
        let Effect::ResolveFilename { request, path } = effects.pop().expect("filename request")
        else {
            unreachable!("filename request")
        };
        self.pending_ex.as_mut().unwrap().filename_source = None;
        Ok(vec![Effect::ExpandFilenameEnvironment {
            request,
            path,
            identifiers: Box::new(self.identifier_characters()),
        }])
    }

    pub fn expand_ex_filename(
        &mut self,
        pattern: std::path::PathBuf,
        command: rv_core::ByteText,
        resolved: Vec<std::path::PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.resolve_ex_filename_with_history(pattern, command, resolved)?;
        let Effect::ResolveFilename { request, path } = effects.pop().expect("filename request")
        else {
            unreachable!("filename request")
        };
        let string_option = |name| {
            let Some(crate::OptionValue::Str(value)) = self.option(name) else {
                unreachable!("filename expansion string option");
            };
            value.clone()
        };
        Ok(vec![Effect::ExpandFilename {
            identifiers: Box::new(self.identifier_characters()),
            matching: Box::new(FilenameExpansionOptions {
                fileignorecase: self.fileignorecase(),
                wildignorecase: matches!(
                    self.option("wildignorecase"),
                    Some(crate::OptionValue::Bool(true))
                ),
                wildignore: string_option("wildignore"),
                suffixes: string_option("suffixes"),
                filename_characters: self.filename_characters(),
            }),
            shell_xquote: self.shell_xquote(),
            shell_xescape: self.shell_xescape(),
            command_flag: self.shell_command_flag(),
            shell: self.shell(),
            request,
            pattern: path,
        }])
    }

    pub(super) fn finish_filename(
        &mut self,
        request: RequestId,
        result: Result<ResolvedFilename, rv_core::IoError>,
    ) -> Vec<Effect> {
        self.finish_filename_result(request, result.map(Some))
    }

    pub(super) fn finish_filename_result(
        &mut self,
        request: RequestId,
        result: Result<Option<ResolvedFilename>, rv_core::IoError>,
    ) -> Vec<Effect> {
        self.finish_filename_completion(request, result, None)
    }

    pub(super) fn finish_filename_warning(
        &mut self,
        request: RequestId,
        path: ResolvedFilename,
        warning: rv_core::IoError,
    ) -> Vec<Effect> {
        self.finish_filename_completion(request, Ok(Some(path)), Some(warning.0))
    }

    pub fn retain_filename_messages(&mut self, messages: Vec<crate::MessageLine>) {
        if let Some(pending) = self.pending_ex.as_mut().filter(|ex| ex.filename) {
            pending.filename_messages = messages;
        }
    }

    pub fn retain_pending_edit_filename_silence(&mut self, silence: crate::ExSilence) {
        if let Some(pending) = self.pending_ex.as_mut().filter(|ex| ex.filename) {
            pending.suppress_filename_error = silence == crate::ExSilence::MessagesAndErrors;
            pending.load_command_silence = silence;
        }
    }

    pub(super) fn silent_edit_is_pending(&self) -> bool {
        self.pending_ex
            .as_ref()
            .is_some_and(|pending| pending.load_command_silence != crate::ExSilence::Inherit)
    }

    pub(super) fn mark_wrapped_file_requests(&mut self, scroll: usize) {
        if scroll == 0 {
            return;
        }
        if let Some(pending) = self
            .pending_ex
            .as_mut()
            .filter(|pending| pending.filename && pending.option.is_none())
        {
            pending.filename_command_scroll = scroll;
        }
        self.mark_wrapped_file_read(scroll);
        self.mark_wrapped_write(scroll);
    }

    pub fn retain_file_transition_messages(
        &mut self,
        request: RequestId,
        silence: crate::ExSilence,
        messages: Vec<crate::MessageLine>,
    ) {
        let output =
            (self.has_edit_command_after_load(request) || !messages.is_empty()).then(|| {
                FileContinuationOutput {
                    lines: messages,
                    background: crate::history_output::HistoryBackground::capture(self),
                    retain_previous_message: true,
                    scroll: None,
                }
            });
        if let Some(pending) = self.pending_ex.as_mut().filter(|ex| ex.request == request) {
            pending.file_transition_output = output;
            pending.load_command_silence = silence;
        }
    }

    pub(super) fn has_edit_command_after_load(&self, request: RequestId) -> bool {
        self.pending_ex
            .as_ref()
            .is_some_and(|pending| pending.request == request && pending.load_command.is_some())
    }

    pub(super) fn take_file_transition_output(
        &mut self,
        request: RequestId,
        loaded: bool,
    ) -> Option<FileContinuationOutput> {
        self.pending_ex
            .as_mut()
            .filter(|pending| pending.request == request && !pending.filename)
            .and_then(|pending| {
                if !loaded {
                    pending.load_command = None;
                }
                pending.file_transition_output.take()
            })
    }

    pub fn take_resumed_filename_messages(&mut self) -> Vec<crate::MessageLine> {
        let output = self.take_ex_output_messages();
        if !output.is_empty() || !self.text_cursor_message_visible() {
            return output;
        }
        self.text_cursor_message
            .as_mut()
            .and_then(|message| message.lines.take())
            .unwrap_or_default()
    }

    fn finish_filename_completion(
        &mut self,
        request: RequestId,
        result: Result<Option<ResolvedFilename>, rv_core::IoError>,
        warning: Option<String>,
    ) -> Vec<Effect> {
        if self
            .pending_ex
            .as_ref()
            .is_none_or(|p| p.request != request || !p.filename || p.option.is_some())
        {
            return Vec::new();
        }
        let range_completion = self.range_confirmation_io == Some(request);
        let mut pending = self.pending_ex.take().expect("matching filename request");
        let warning = pending.filename_warning.take().or(warning);
        self.current_input = pending.input;
        self.message = None;
        self.report_text_cursor_message_lines(std::mem::take(&mut pending.filename_messages));
        let handler = self.ex_handler.clone().expect("filename handler");
        let previous_command = pending.previous_command.clone();
        let prior_silence = std::mem::replace(&mut self.ex_suffix_silence, pending.suffix_silence);
        let result = result
            .or_else(|error| {
                if pending.suppress_filename_error {
                    Ok(None)
                } else {
                    Err(error)
                }
            })
            .map_err(|error| error.0)
            .and_then(|path| {
                let Some(path) = path else {
                    return handler.skip_filename_text(self, &pending.command);
                };
                if let Some(id) = pending
                    .filename_source
                    .as_ref()
                    .and_then(|source| self.find_named_buffer(source))
                {
                    self.buffer_full_names.insert(id, path.absolute);
                    if !path.value.as_os_str().is_empty() {
                        self.buffer_aliases.insert(path.value.clone(), id);
                    }
                }
                pending.resolved.push(path.value);
                if let Some(warning) = warning {
                    let (effects, policy) = handler.resume_filenames_warned_text(
                        self,
                        &pending.command,
                        pending.resolved,
                    )?;
                    if let Some(next) = self.pending_ex.as_mut().filter(|next| next.filename) {
                        next.filename_warning = Some(warning);
                    } else if self.report_ex_warning(warning, policy) {
                        self.last_command = previous_command.clone();
                    }
                    Ok(effects)
                } else {
                    handler.resume_filenames_text(self, &pending.command, pending.resolved)
                }
            });
        self.ex_suffix_silence = prior_silence;
        if self.preserve_ex_command_register {
            self.last_command = previous_command.clone();
        }
        if let Some(task) = self.pending_readonly.as_mut() {
            task.previous_command = previous_command.clone();
        }
        if let Some(pending) = self.pending_ex.as_mut() {
            pending.previous_command = previous_command;
        }
        let mut effects = match result {
            Ok(effects) => {
                self.mark_wrapped_file_requests(pending.filename_command_scroll);
                effects
            }
            Err(message) => {
                self.fail_global();
                self.report_text_cursor_message(message);
                self.flush_generated_input();
                Vec::new()
            }
        };
        if range_completion {
            self.range_confirmation_io = self.pending_ex.as_ref().map(|next| next.request);
            if self.range_confirmation_io.is_none() {
                if let Some(message) = self.range_completion_message() {
                    self.append_range_completion(&message);
                }
                self.show_deferred_range_error();
            }
        }
        self.continue_ex_warning(pending.warning, &mut effects);
        effects.splice(0..0, self.clipboard_write_effects());
        if effects.contains(&Effect::Quit) {
            self.cancel_normal();
            self.cancel_global();
            self.input.clear();
        } else {
            effects.extend(self.drain_input());
        }
        effects
    }

    pub(super) fn keep_load_command_after_modeline_error(&mut self, request: RequestId) -> bool {
        if let Some(pending) = &mut self.pending_ex
            && pending.request == request
            && pending.load_command.is_some()
        {
            pending.command = rv_core::ByteText::default();
            true
        } else {
            false
        }
    }

    pub(super) fn finish_ex_io(
        &mut self,
        request: RequestId,
        succeeded: bool,
        effects: Vec<Effect>,
    ) -> Vec<Effect> {
        self.finish_ex_io_with_output(request, succeeded, effects, None)
    }

    pub(super) fn execute_ex_after_file_output(
        &mut self,
        command: &rv_core::ByteText,
        report: FileContinuationOutput,
        retain: bool,
    ) -> Vec<Effect> {
        let background = report.background;
        let metrics = background.text_metrics(self);
        let effects = self.execute_ex_text_inner(
            command,
            retain || report.retain_previous_message,
            report.lines,
        );
        if let Some(output) = self.history_output.as_mut() {
            output.use_pre_read_background(background, metrics);
            output.command_line_scroll = report.scroll.unwrap_or(self.wrapped_file_read_scroll);
        } else if self.global.is_some() {
            self.use_global_print_background(background);
        } else if self.pending_save.is_some() {
            self.inherit_save_output_background(background);
        } else {
            self.inherit_read_output_background(background);
        }
        effects
    }

    /// Execute +cmd after switching to a file already in memory.
    pub fn execute_loaded_edit_command(
        &mut self,
        command: &rv_core::ByteText,
        after: rv_core::ByteText,
        silence: crate::ExSilence,
        messages: Vec<crate::MessageLine>,
    ) -> Vec<Effect> {
        self.set_cursor(Default::default());
        let mut effects = self.run_edit_command(command, after, silence, messages, None);
        if effects.contains(&Effect::Quit) {
            self.cancel_normal();
            self.cancel_global();
            self.input.clear();
        } else {
            effects.extend(self.drain_input());
        }
        effects
    }

    fn run_edit_command(
        &mut self,
        command: &rv_core::ByteText,
        after: rv_core::ByteText,
        silence: crate::ExSilence,
        messages: Vec<crate::MessageLine>,
        output: Option<FileContinuationOutput>,
    ) -> Vec<Effect> {
        self.input
            .prepend_action(crate::input_queue::InputAction::ExContinuation {
                command: after,
                input: self.current_input,
                output: output.map(Box::new),
            });
        self.with_ex_silence(silence, |editor| {
            editor.execute_ex_text_retaining_messages(command, messages)
        })
    }

    pub(super) fn finish_ex_io_with_output(
        &mut self,
        request: RequestId,
        succeeded: bool,
        mut effects: Vec<Effect>,
        output: Option<FileContinuationOutput>,
    ) -> Vec<Effect> {
        if self
            .pending_ex
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return effects;
        }
        let pending = self.pending_ex.take().expect("matching Ex I/O");
        let range_completion = self.range_confirmation_io == Some(request);
        if range_completion {
            self.range_confirmation_io = None;
            if !succeeded && let Some(message) = self.range_completion_message() {
                self.append_range_completion(&message);
            }
            if !succeeded {
                self.show_deferred_range_error();
            }
        }
        if !succeeded {
            if !pending.command.is_empty() {
                self.last_command = pending.previous_command.clone();
            }
            self.fail_global();
        }
        if !succeeded || pending.warning.is_some() {
            self.flush_generated_input();
        }
        if succeeded && pending.warning.is_some() {
            self.message = pending
                .warning
                .as_ref()
                .map(|warning| warning.message.clone());
        }
        if succeeded
            && !effects.contains(&Effect::Quit)
            && let Some(command) = &pending.load_command
        {
            self.current_input = pending.input;
            effects.extend(self.run_edit_command(
                command,
                pending.command,
                pending.load_command_silence,
                Vec::new(),
                output,
            ));
        } else if succeeded && !effects.contains(&Effect::Quit) && !pending.command.is_empty() {
            self.current_input = pending.input;
            let range_output = range_completion
                .then(|| self.range_confirmation_output.take())
                .flatten();
            let range_context = range_completion
                .then(|| self.range_confirmation_deferred.take())
                .flatten();
            let start = pending.command.len()
                - pending
                    .command
                    .as_str()
                    .trim_start_matches([' ', '\t', ':'])
                    .len();
            let command = pending.command.slice(start..pending.command.len());
            let retain = !range_completion && self.file_message_echo().is_some();
            let previous = std::mem::replace(&mut self.ex_suffix_silence, pending.suffix_silence);
            effects.extend(if let Some(report) = output {
                self.execute_ex_after_file_output(&command, report, retain)
            } else if retain {
                self.execute_ex_text_retaining_output(&command)
            } else {
                self.execute_ex_text(&command)
            });
            self.ex_suffix_silence = previous;
            let range_shell = range_completion
                .then(|| {
                    effects.iter().find_map(|effect| match effect {
                        Effect::RunShell {
                            request, command, ..
                        } => Some((*request, command.clone())),
                        _ => None,
                    })
                })
                .flatten();
            if range_completion && self.range_confirmation_deferred.is_none() {
                self.range_confirmation_deferred = range_context;
            }
            if let Some(mut output) = range_output {
                if let Some(nested) = self.range_confirmation_output.take() {
                    output.push(b'\n');
                    output.extend(nested);
                } else if self.pending_ex.is_none()
                    && range_shell.is_none()
                    && let Some(message) = self.range_completion_message()
                    && !message.is_empty()
                {
                    output.push(b'\n');
                    output.extend(message);
                }
                self.range_confirmation_output = Some(output);
            }
            if range_completion {
                self.range_confirmation_io = self
                    .pending_ex
                    .as_ref()
                    .map(|next| next.request)
                    .or_else(|| range_shell.as_ref().map(|(request, _)| *request));
                if let Some((_, command)) = range_shell {
                    use std::os::unix::ffi::OsStrExt;
                    let mut echo = b":!".to_vec();
                    echo.extend_from_slice(command.as_bytes());
                    echo.push(b'\r');
                    self.append_range_completion(&echo);
                    self.range_confirmation_deferred = None;
                }
            }
            if let Some(next) = self.pending_ex.as_mut() {
                next.previous_command = pending.previous_command;
            }
        }
        if range_completion && self.range_confirmation_io.is_none() {
            if succeeded && !self.range_confirmation_is_pending() {
                self.show_deferred_range_report();
            }
            self.range_confirmation_deferred = None;
        }
        self.continue_ex_warning(pending.warning, &mut effects);
        effects.splice(0..0, self.clipboard_write_effects());
        if effects.contains(&Effect::Quit) {
            self.cancel_normal();
            self.cancel_global();
            self.input.clear();
        } else {
            effects.extend(self.drain_input());
        }
        effects
    }
}
