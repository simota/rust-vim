use crate::{
    BufferFile, BufferId, Editor, Effect, ExSilence, FileIoOptions, MessageLine, RequestId,
};
use rv_core::{ByteText, FileOptions, IoError, SavedMeta, WriteOptions};
use std::collections::VecDeque;
use std::path::PathBuf;

pub(super) enum SaveFailure {
    Io(IoError),
    Refused(ByteText),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileCommand {
    AppendRange {
        path: Option<PathBuf>,
        force: bool,
        lines: std::ops::Range<usize>,
    },
    WriteRange {
        path: Option<PathBuf>,
        force: bool,
        quit: bool,
        lines: std::ops::Range<usize>,
    },
    Read {
        path: Option<PathBuf>,
        after: usize,
    },
    SwitchBuffer {
        target: BufferId,
        force: bool,
    },
    Argument {
        index: usize,
        force: bool,
    },
    ReplaceArguments {
        paths: Vec<PathBuf>,
        split: bool,
        force: bool,
    },
    SplitArgument {
        index: usize,
    },
    SplitBuffer {
        target: BufferId,
    },
    TabNew {
        position: Option<usize>,
        path: Option<PathBuf>,
    },
    Split {
        direction: crate::SplitDirection,
        size: Option<u16>,
        path: Option<PathBuf>,
    },
    Edit {
        path: Option<PathBuf>,
        force: bool,
    },
    Write {
        path: Option<PathBuf>,
        force: bool,
        quit: bool,
    },
    Quit {
        force: bool,
    },
    QuitWindow {
        window: crate::WindowId,
        force: bool,
    },
    Recover,
}

pub(super) struct StartupWriteReport {
    path: PathBuf,
    details: String,
    quits_after_write: bool,
}
pub struct StartupWriteError {
    pub diagnostic: rv_core::ByteText,
    pub opening: Option<rv_core::ByteText>,
    pub quit: bool,
}

pub(super) enum AfterAutoWrite {
    QuickfixBatch(crate::ExSilence),
    Quit(crate::ExSilence),
    Edit(Option<PathBuf>, crate::FileIoOptions, crate::ExSilence),
    EmptyBuffer(crate::ExSilence),
    ReplaceArguments(Vec<PathBuf>, crate::ExSilence),
    SwitchBuffer {
        target: BufferId,
        force: bool,
        silence: crate::ExSilence,
        argument_index: Option<usize>,
    },
    Shell(std::ffi::OsString, Option<String>, crate::ExSilence),
}

impl AfterAutoWrite {
    fn save_silence(&self) -> crate::ExSilence {
        match self {
            Self::QuickfixBatch(silence)
            | Self::Quit(silence)
            | Self::Edit(_, _, silence)
            | Self::ReplaceArguments(_, silence)
            | Self::EmptyBuffer(silence)
            | Self::SwitchBuffer { silence, .. } => *silence,
            Self::Shell(..) => crate::ExSilence::Inherit,
        }
    }
}

pub(crate) const NO_WRITE_SINCE_LAST_CHANGE: &str =
    "E37: No write since last change (add ! to override)";

struct WriteRequest {
    path: Option<PathBuf>,
    force: bool,
    quit: bool,
    lines: Option<std::ops::Range<usize>>,
    append: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct CommandView {
    window: crate::WindowId,
    buffer: BufferId,
}

impl CommandView {
    fn active(editor: &Editor) -> Self {
        Self {
            window: editor.active_window,
            buffer: editor.windows[editor.active_window].buffer,
        }
    }
}

struct SaveBatch {
    remaining: VecDeque<(u32, BufferId)>,
    force: bool,
    quit: bool,
    overrides: FileIoOptions,
    silence: ExSilence,
    output: Vec<MessageLine>,
    last_error: Option<String>,
}

impl SaveBatch {
    fn record_error(&mut self, error: MessageLine) {
        self.last_error = Some(error.text().to_owned());
        if self.silence != ExSilence::MessagesAndErrors {
            self.output.push(error);
        }
    }
}

pub(super) struct PendingSave {
    initialized: bool,
    range_opened: bool,
    pub(super) end_line: usize,
    written_lines: usize,
    recovery: bool,
    append: bool,
    pub(super) after_auto_write: Option<AfterAutoWrite>,
    pub(super) request: RequestId,
    pub(super) buffer: BufferId,
    batch: Option<SaveBatch>,
    version: u64,
    state_version: u64,
    applied_undo_sequence: usize,
    manual_epoch: u64,
    path: PathBuf,
    // The save checkpoint uses the buffer settings captured before applying write overrides.
    options: FileOptions,
    output_format: rv_core::FileFormat,
    output_endofline: bool,
    fileencoding: std::ffi::OsString,
    command_view: CommandView,
    quit_window: Option<crate::WindowId>,
    associate: bool,
    adopt_name: bool,
    deferred_mark_start: Option<usize>,
    whole: bool,
    /// The text written by a whole-buffer save, reported to the LSP server.
    written: Option<rv_core::Snapshot>,
    force: bool,
    silence: crate::ExSilence,
    prior_output: Option<crate::ex::FileContinuationOutput>,
    command_line_scroll: usize,
}
impl PendingSave {
    pub(super) fn set_output_format(&mut self, format: &FileOptions) {
        self.output_format = format.format;
        self.output_endofline = format.endofline;
    }
}
impl Editor {
    /// Formats a completed sourced write with the original argument's spelling.
    pub fn take_startup_write_report(
        &mut self,
        argument: Option<&std::path::Path>,
        quitting: bool,
    ) -> Option<(rv_core::ByteText, rv_core::ByteText)> {
        let report = self.startup_write_report.take()?;
        if quitting && !report.quits_after_write {
            return None;
        }
        let argument_buffer = argument.and_then(|argument| self.find_named_buffer(argument));
        let path = if argument_buffer.is_some()
            && argument_buffer == self.find_named_buffer(&report.path)
        {
            self.startup_file_report_name
                .as_ref()
                .unwrap_or(&report.path)
        } else {
            &report.path
        };
        Some((
            self.file_report(path, ""),
            self.file_message_text_for_rows(&self.file_report(path, &report.details), 1),
        ))
    }

    pub fn take_startup_write_error(&mut self) -> Option<StartupWriteError> {
        self.startup_write_error.take()
    }
    fn write_refusal(&mut self, message: &'static str, silence: crate::ExSilence) -> String {
        if silence == crate::ExSilence::MessagesAndErrors {
            return message.to_owned();
        }
        if self.script_ex_active {
            self.startup_write_error = Some(StartupWriteError {
                diagnostic: message.into(),
                opening: None,
                quit: false,
            });
        } else {
            self.report_text_cursor_message(message.into());
        }
        message.to_owned()
    }

    pub(super) fn initialize_file_write(&mut self, request: RequestId) {
        if let Some(pending) = self
            .pending_save
            .as_ref()
            .filter(|p| p.request == request && !p.initialized)
        {
            let buffer = pending.buffer;
            let adopt_path = pending.adopt_name.then(|| pending.path.clone());
            let mut associate = pending.associate;
            let force = pending.force;
            let marks = pending
                .deferred_mark_start
                .map(|start| (start, pending.end_line));
            let append = pending.append;
            let opening = (self.range_confirmation_io == Some(request)
                && !pending.range_opened
                && pending.silence == crate::ExSilence::Inherit)
                .then(|| self.file_report_text(&pending.path));
            if let Some(path) = adopt_path {
                associate = self.adopt_file_name(buffer, path);
            }
            if let Some((start, end)) = marks {
                self.set_write_operation_marks(buffer, start, end);
            }
            if !append {
                self.no_eol_lines.remove(&buffer);
            }
            if force && associate {
                self.set_buffer_readonly(buffer, false);
            }
            let range_opened = opening.is_some();
            if let Some(name) = opening {
                self.record_range_write_opening(request, &name);
            }
            let pending = self.pending_save.as_mut().expect("matching save");
            pending.initialized = true;
            pending.associate = associate;
            pending.range_opened |= range_opened;
        }
    }

    fn set_write_operation_marks(&mut self, buffer: BufferId, start: usize, end: usize) {
        self.buffers[buffer].set_operation_marks(
            rv_core::Pos {
                line: start,
                byte: 0,
            },
            rv_core::Pos {
                line: end - 1,
                byte: 0,
            },
        );
    }
    pub(super) fn is_pending_save(&self, request: RequestId) -> bool {
        self.pending_save
            .as_ref()
            .is_some_and(|pending| pending.request == request)
    }
    pub(super) fn cancel_ex_io(&mut self) -> Vec<Effect> {
        if let Some(save) = self.pending_save.as_mut() {
            save.batch = None;
            if save.after_auto_write.take().is_some() {
                save.quit_window = None;
            }
        }
        if self
            .range_confirmation_io
            .is_some_and(|request| self.is_plain_shell_pending(request))
        {
            self.range_confirmation_io = None;
            self.range_confirmation_deferred = None;
        }
        let Some(ex) = self.pending_ex.take() else {
            self.cancel_buffer_delete();
            return Vec::new();
        };
        self.cancel_ex_load(ex.request);
        if self.range_confirmation_io == Some(ex.request) {
            self.range_confirmation_io = None;
            self.range_confirmation_deferred = None;
        }
        if let Some(save) = self
            .pending_save
            .as_mut()
            .filter(|save| save.request == ex.request)
        {
            save.quit_window = None;
            save.prior_output = None;
        }
        if ex.is_expansion() {
            vec![Effect::CancelFilename {
                request: ex.request,
            }]
        } else {
            Vec::new()
        }
    }
    pub fn is_modified(&self) -> bool {
        let id = self.windows[self.active_window].buffer;
        self.buffer_is_modified(id)
    }
    pub(super) fn any_buffer_is_modified(&self) -> bool {
        self.buffers.keys().any(|id| self.buffer_is_modified(id))
    }
    pub(super) fn buffer_text_is_modified(&self, id: crate::BufferId) -> bool {
        (self
            .files
            .get(&id)
            .is_some_and(|file| file.recovery.is_some())
            && self.buffers[id].manual_modified_epoch() == 0)
            || !self.buffers[id]
                .matches_saved_state(self.saved_versions.get(&id).copied().unwrap_or(0))
    }
    pub(super) fn buffer_is_modified(&self, id: crate::BufferId) -> bool {
        let unwritten_empty_file = self.buffers[id].is_empty_buffer()
            && self
                .files
                .get(&id)
                .is_some_and(|file| file.meta.is_none() && file.recovery.is_none());
        self.buffer_text_is_modified(id)
            || (!unwritten_empty_file
                && self
                    .saved_file_options
                    .get(&id)
                    .is_some_and(|saved| !saved.value.matches(self, id)))
    }
    pub(super) fn file_command(&mut self, command: &str) -> Vec<Effect> {
        let command = command.trim();
        if command.is_empty() {
            return Vec::new();
        }
        let command = if matches!(command, "q" | "q!") {
            FileCommand::Quit {
                force: command == "q!",
            }
        } else if command == "recover" {
            FileCommand::Recover
        } else {
            let (name, argument) = command
                .split_once(char::is_whitespace)
                .unwrap_or((command, ""));
            if !matches!(name, "w" | "w!" | "wq" | "wq!") {
                self.message = Some(format!("未対応のコマンドです: {name}"));
                return Vec::new();
            }
            FileCommand::Write {
                path: (!argument.trim().is_empty()).then(|| PathBuf::from(argument.trim())),
                force: name.ends_with('!'),
                quit: name.starts_with("wq"),
            }
        };
        self.execute_file_command(command)
            .unwrap_or_else(|message| {
                self.message = Some(message);
                Vec::new()
            })
    }
    pub fn execute_file_command(&mut self, command: FileCommand) -> Result<Vec<Effect>, String> {
        self.execute_file_command_configured(command, crate::FileIoOptions::default())
    }

    pub(super) fn dispatch_file_command(
        &mut self,
        command: FileCommand,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        match command {
            FileCommand::WriteRange {
                path,
                force,
                quit,
                lines,
            } => self.write_command(path, force, quit, Some(lines), false, silence),
            FileCommand::AppendRange { path, force, lines } => {
                self.write_command(path, force, false, Some(lines), true, silence)
            }
            FileCommand::Read { path, after } => self.read_command(path, after, silence),
            FileCommand::SwitchBuffer { target, force } => {
                self.switch_buffer(target, force, silence.with_parent(self.ex_silence()), None)
            }
            FileCommand::Argument { index, force } => {
                let path = self.argument_list.get(index).ok_or("E16: Invalid range")?;
                let target = self.name_buffer(path.clone());
                self.switch_buffer(
                    target,
                    force,
                    silence.with_parent(self.ex_silence()),
                    Some(index),
                )
            }
            FileCommand::ReplaceArguments {
                paths,
                split,
                force,
            } => {
                if paths.is_empty() {
                    return Err("E471: Argument required".into());
                }
                if self.pending_load.is_some() || self.pending_save.is_some() {
                    return Err("ファイルのI/O完了をお待ちください".into());
                }
                let silence = silence.with_parent(self.ex_silence());
                if split {
                    self.split_file_command(
                        crate::SplitDirection::Horizontal,
                        None,
                        None,
                        silence,
                    )?;
                } else if !force
                    && self.is_modified()
                    && !self.keep_hidden_buffers()
                    && !self.current_buffer_is_shared()
                {
                    if self.autowrite_all()
                        || self.global_option("autowrite") == Some(&crate::OptionValue::Bool(true))
                    {
                        return self
                            .begin_autowrite(AfterAutoWrite::ReplaceArguments(paths, silence));
                    }
                    return Err(self.unsaved_file_change_error());
                }
                let target = self.name_buffer(paths[0].clone());
                self.replace_arguments(paths);
                if force && !split {
                    if target == self.windows[self.active_window].buffer {
                        return self.edit_command(None, true, silence);
                    }
                    let discard = !self.current_buffer_is_shared() && !self.keep_hidden_buffers();
                    return self.enter_buffer_with_departure(
                        target,
                        silence,
                        None,
                        crate::loading::BufferDeparture::Switch {
                            discard_changes: discard,
                        },
                        Some(0),
                    );
                }
                self.switch_buffer(target, false, silence, Some(0))
            }
            FileCommand::SplitArgument { index } => {
                let path = self
                    .argument_list
                    .get(index)
                    .ok_or("E16: Invalid range")?
                    .clone();
                let silence = silence.with_parent(self.ex_silence());
                self.split_file_command(crate::SplitDirection::Horizontal, None, None, silence)?;
                let target = self.name_buffer(path);
                self.switch_buffer(target, false, silence, Some(index))
            }
            FileCommand::SplitBuffer { target } => {
                if !self.buffers.contains_key(target) {
                    return Err("E86: Buffer does not exist".into());
                }
                let silence = silence.with_parent(self.ex_silence());
                self.split_file_command(crate::SplitDirection::Horizontal, None, None, silence)?;
                self.switch_buffer(target, false, silence, None)
            }
            FileCommand::TabNew { position, path } => {
                self.tab_file_command(position, path, silence.with_parent(self.ex_silence()))
            }
            FileCommand::Split {
                direction,
                size,
                path,
            } => self.split_file_command(
                direction,
                size,
                path,
                silence.with_parent(self.ex_silence()),
            ),
            FileCommand::Edit { path, force } => {
                self.edit_command(path, force, silence.with_parent(self.ex_silence()))
            }
            FileCommand::Quit { force } => self.quit_window(self.active_window, force, silence),
            FileCommand::QuitWindow { window, force } => self.quit_window(window, force, silence),
            FileCommand::Recover => self.recover_command(),
            FileCommand::Write { path, force, quit } => {
                self.write_command(path, force, quit, None, false, silence)
            }
        }
    }
    fn quit_window(
        &mut self,
        window: crate::WindowId,
        force: bool,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        let Some(buffer) = self.windows.get(window).map(|pane| pane.buffer) else {
            return Err("E16: Invalid range".into());
        };
        if force
            || !self.buffer_is_modified(buffer)
            || self.window_buffer_is_shared(window)
            || (self.keep_hidden_buffers() && self.windows.len() > 1)
        {
            self.check_quit_hidden_buffers(window)?;
            return Ok(self.finish_window_quit(window, force));
        }
        if !self.autowrite_all() {
            return Err(self.unsaved_file_change_error());
        }
        self.begin_window_autowrite(
            window,
            AfterAutoWrite::Quit(silence.with_parent(self.ex_silence())),
        )
    }

    fn check_quit_hidden_buffers(&mut self, window: crate::WindowId) -> Result<(), String> {
        if self.windows.len() != 1 {
            return Ok(());
        }
        let current = self.windows[window].buffer;
        let changed = self
            .buffers
            .keys()
            .filter(|&id| id != current && self.buffer_is_modified(id))
            .min_by_key(|&id| self.buffer_number(id));
        if let Some(changed) = changed {
            self.enter_buffer(changed, crate::ExSilence::Inherit)?;
            return Err(self.unsaved_file_change_error());
        }
        Ok(())
    }

    pub(super) fn unsaved_file_change_error(&mut self) -> String {
        self.report_text_cursor_message(NO_WRITE_SINCE_LAST_CHANGE.into());
        NO_WRITE_SINCE_LAST_CHANGE.into()
    }

    pub(super) fn autowrite_all(&self) -> bool {
        matches!(
            self.option("autowriteall"),
            Some(crate::OptionValue::Bool(true))
        )
    }

    fn can_autowrite(&self, buffer: BufferId) -> bool {
        self.buffer_names.contains_key(&buffer)
            && self.buffer_options[&buffer]["readonly"] != crate::OptionValue::Bool(true)
    }

    pub(super) fn maybe_autowrite_for_shell(
        &mut self,
        command: &std::ffi::OsStr,
        diagnostic: &Option<String>,
        silence: crate::ExSilence,
    ) -> Option<Vec<Effect>> {
        if self.is_modified()
            && self.can_autowrite(self.windows[self.active_window].buffer)
            && (self.autowrite_all()
                || matches!(
                    self.option("autowrite"),
                    Some(crate::OptionValue::Bool(true))
                ))
        {
            return self
                .begin_autowrite(AfterAutoWrite::Shell(
                    command.to_owned(),
                    diagnostic.clone(),
                    silence,
                ))
                .ok();
        }
        None
    }

    pub(super) fn begin_autowrite(&mut self, after: AfterAutoWrite) -> Result<Vec<Effect>, String> {
        self.begin_window_autowrite(self.active_window, after)
    }

    fn begin_window_autowrite(
        &mut self,
        window: crate::WindowId,
        after: AfterAutoWrite,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_shell.is_some()
        {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        let buffer = self.windows[window].buffer;
        let save = if self.can_autowrite(buffer) {
            self.write_buffer(
                window,
                buffer,
                WriteRequest {
                    path: None,
                    force: false,
                    quit: matches!(after, AfterAutoWrite::Quit(_)),
                    lines: None,
                    append: false,
                },
                after.save_silence(),
            )
        } else {
            Err(self.unsaved_file_change_error())
        };
        let effects = save.inspect_err(|_| {
            if let AfterAutoWrite::Edit(path, ..) = &after {
                self.remember_refused_edit_target(path.as_deref());
            }
        })?;
        self.pending_save
            .as_mut()
            .expect("automatic save")
            .after_auto_write = Some(after);
        Ok(effects)
    }

    fn finish_autowrite(
        &mut self,
        request: RequestId,
        after: AfterAutoWrite,
        window: crate::WindowId,
        succeeded: bool,
        current: bool,
        same_view: bool,
    ) -> Vec<Effect> {
        if !same_view && !matches!(after, AfterAutoWrite::Quit(_)) {
            if succeeded && after.save_silence() != ExSilence::MessagesAndErrors {
                self.report_text_cursor_message(
                    "ウィンドウが変わったため、自動保存後のコマンドを中止しました".into(),
                );
            }
            return self.finish_ex_io(request, false, Vec::new());
        }
        let shell = matches!(after, AfterAutoWrite::Shell(..));
        let save_error = (!succeeded).then(|| self.message.clone()).flatten();
        let modified = self
            .windows
            .get(window)
            .is_none_or(|pane| self.buffer_is_modified(pane.buffer));
        let forced_switch = matches!(after, AfterAutoWrite::SwitchBuffer { force: true, .. });
        if !current || (!shell && !forced_switch && (!succeeded || modified)) {
            if current && let AfterAutoWrite::Edit(path, ..) = &after {
                self.remember_refused_edit_target(path.as_deref());
            }
            if current && after.save_silence() == crate::ExSilence::MessagesAndErrors {
                self.clear_message();
                let output = self.take_file_transition_output(request, false);
                if let Some(report) = &output {
                    self.report_text_cursor_message_lines(report.lines.clone());
                }
                let resume = same_view && !matches!(after, AfterAutoWrite::QuickfixBatch(_));
                return self.finish_ex_io_with_output(request, resume, Vec::new(), output);
            }
            if let Some(detail) = save_error.filter(|_| current) {
                let refusal = NO_WRITE_SINCE_LAST_CHANGE;
                let output = matches!(
                    after,
                    AfterAutoWrite::Quit(..) | AfterAutoWrite::EmptyBuffer(_)
                )
                .then(|| self.take_file_transition_output(request, false))
                .flatten();
                if let Some(mut report) = output {
                    report
                        .lines
                        .extend([detail.into(), refusal.to_owned().into()]);
                    self.report_text_cursor_message_lines(report.lines.clone());
                    self.show_message_output_lines(report.lines);
                    self.use_ex_line_edit_background(report.background);
                } else {
                    self.show_message_output(vec![detail.clone(), refusal.into()]);
                    self.message = Some(format!("{detail}\n{refusal}"));
                }
            } else {
                self.report_text_cursor_message(NO_WRITE_SINCE_LAST_CHANGE.into());
            }
            return self.finish_ex_io(request, false, Vec::new());
        }
        let result = match after {
            AfterAutoWrite::QuickfixBatch(_) => Ok(Vec::new()),
            AfterAutoWrite::Quit(_) => self
                .check_quit_hidden_buffers(window)
                .map(|()| self.finish_window_quit(window, false)),
            AfterAutoWrite::Edit(path, options, silence) => {
                let result = self.execute_file_command_configured_with_silence(
                    FileCommand::Edit { path, force: false },
                    options,
                    silence,
                );
                if result.as_ref().is_ok_and(Vec::is_empty)
                    && self.has_edit_command_after_load(request)
                {
                    self.set_cursor(Default::default());
                }
                result
            }
            AfterAutoWrite::SwitchBuffer {
                target,
                silence,
                argument_index,
                ..
            } => self
                .enter_buffer_at(target, silence, None, argument_index)
                .map(|effects| {
                    self.configure_file_effects(effects, crate::FileIoOptions::default())
                }),
            AfterAutoWrite::ReplaceArguments(paths, silence) => self
                .execute_file_command_configured_with_silence(
                    FileCommand::ReplaceArguments {
                        paths,
                        split: false,
                        force: false,
                    },
                    FileIoOptions::default(),
                    silence,
                ),
            AfterAutoWrite::EmptyBuffer(silence) => {
                let report = self.message.clone();
                self.execute_empty_file_with_silence(false, silence)
                    .inspect(|_| self.message = report)
            }
            AfterAutoWrite::Shell(command, diagnostic, silence) => {
                self.start_shell(&command, diagnostic, save_error, silence)
            }
        };
        match result {
            Ok(effects) => {
                if let Some(load) = effects.iter().find_map(|effect| match effect {
                    Effect::LoadFile { request, .. }
                    | Effect::LoadFileConfigured { request, .. } => Some(*request),
                    _ => None,
                }) {
                    self.transfer_ex_after_autowrite(request, load);
                    effects
                } else {
                    let output = self.take_file_transition_output(request, true);
                    if let Some(report) = &output {
                        self.report_text_cursor_message_lines(report.lines.clone());
                    }
                    self.finish_ex_io_with_output(request, same_view, effects, output)
                }
            }
            Err(message) => {
                self.report_text_cursor_message(message);
                self.finish_ex_io(request, false, Vec::new())
            }
        }
    }

    fn write_command(
        &mut self,
        path: Option<PathBuf>,
        force: bool,
        quit: bool,
        lines: Option<std::ops::Range<usize>>,
        append: bool,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.write_buffer(
            self.active_window,
            self.windows[self.active_window].buffer,
            WriteRequest {
                path,
                force,
                quit,
                lines,
                append,
            },
            silence,
        )
    }

    fn write_buffer(
        &mut self,
        window: crate::WindowId,
        buffer: BufferId,
        write: WriteRequest,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_save.is_some() {
            return Err("保存が完了するまでお待ちください".into());
        }
        let WriteRequest {
            path,
            force,
            quit,
            lines,
            append,
        } = write;
        let readonly = self.buffer_options[&buffer]["readonly"] == crate::OptionValue::Bool(true);
        let current_id = self.windows[window].buffer;
        if self.script_ex_active
            && buffer == current_id
            && self.startup_buffer_name(buffer).is_some()
            && self.buffers[buffer].is_empty_buffer()
        {
            if !force
                && readonly
                && path
                    .as_ref()
                    .is_none_or(|path| self.find_named_buffer(path) == Some(current_id))
            {
                return Err(self
                    .write_refusal("E45: 'readonly' option is set (add ! to override)", silence));
            }
            if append
                && self.cpoptions_contains(b'A')
                && let Some(path) = path
                && self.find_named_buffer(&path) != Some(current_id)
            {
                let alternate = self.name_buffer(path);
                self.windows[window].alternate = Some(alternate);
            }
            return Err(self.write_refusal("E749: empty buffer", silence));
        }
        let count = self.buffers[buffer].line_count();
        let mut lines = lines.unwrap_or(0..count);
        let whole = lines == (0..count);
        if lines.is_empty() || lines.end > count {
            return Err("行番号が範囲外です".into());
        }
        let file = self.files.get(&buffer);
        let implicit_name = path.is_none();
        let path = path.or_else(|| self.buffer_names.get(&buffer).cloned());
        let Some(path) = path else {
            return Err(self.write_refusal("E32: No file name", silence));
        };
        let same_name = implicit_name || self.find_named_buffer(&path) == Some(buffer);
        let path = match file {
            Some(file) if same_name => file.path.clone(),
            _ => path,
        };
        let same_path = file.is_some() && same_name;
        if same_path && file.is_some_and(|file| file.recovery.is_some()) {
            return Err("未完了の保存を先に :recover で復元してください".into());
        }
        let unnamed =
            !self.buffer_names.contains_key(&buffer) && self.startup_buffer_name(buffer).is_none();
        let defer_marks = unnamed || (same_name && file.is_none());
        let adopt_name = unnamed
            && whole
            && self.cpoptions_contains(b'F')
            && (!append || self.cpoptions_contains(b'P'));
        if same_name && !force && readonly {
            return Err(
                self.write_refusal("E45: 'readonly' option is set (add ! to override)", silence)
            );
        }
        if !whole && !append && !force && same_name {
            return Err(self.write_refusal("E140: Use ! to write partial buffer", silence));
        }
        let format = self.file_options_for(buffer);
        let mut options = WriteOptions {
            append,
            binary: self.binary_for(buffer),
            format: format.clone(),
            expected: file
                .filter(|_| same_path)
                .and_then(|file| file.meta.clone()),
            force,
            roundtrip_warning: !append
                && same_path
                && file.is_some_and(|file| file.roundtrip_warning),
        };
        if options.roundtrip_warning && !options.force {
            return Err("文字コードの往復変換が一致しません。上書きには :w! が必要です".into());
        }
        if options.binary {
            options.format.format = rv_core::FileFormat::Unix;
        }
        if whole && !append {
            self.run_buffer_script_hook(crate::ScriptEvent::BufWrite, window, buffer)?;
            lines.end = self.buffers[buffer].line_count();
        }
        let snapshot = self.buffers[buffer]
            .snapshot()
            .select_lines(lines.clone())
            .ok_or("行番号が範囲外です")?;
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        if !defer_marks {
            self.set_write_operation_marks(buffer, lines.start, lines.end);
        }
        options.format.endofline = self.write_endofline(buffer, lines.end, options.binary);
        if snapshot.is_empty_buffer() {
            options.format.endofline = false;
        }
        if !same_name && self.cpoptions_contains(b'A') {
            let alternate = self.name_buffer(path.clone());
            self.windows[window].alternate = Some(alternate);
        }
        self.pending_save = Some(PendingSave {
            initialized: false,
            range_opened: false,
            recovery: false,
            append,
            after_auto_write: None,
            written_lines: if snapshot.is_empty_buffer() {
                0
            } else {
                lines.len()
            },
            end_line: lines.end,
            request,
            buffer,
            batch: None,
            state_version: self.buffers[buffer].state_version(),
            applied_undo_sequence: self.buffers[buffer].applied_undo_sequence(),
            manual_epoch: self.buffers[buffer].manual_modified_epoch(),
            written: Some(snapshot.clone()),
            version: snapshot.version(),
            path: path.clone(),
            fileencoding: self.fileencoding_name(buffer).to_owned(),
            options: format,
            output_format: options.format.format,
            output_endofline: options.format.endofline,
            command_view: CommandView::active(self),
            quit_window: quit.then_some(window),
            associate: same_name,
            adopt_name,
            deferred_mark_start: defer_marks.then_some(lines.start),
            whole: whole && !append,
            force,
            silence,
            prior_output: None,
            command_line_scroll: 0,
        });
        self.message = (silence == crate::ExSilence::Inherit).then(|| "保存中".into());
        Ok(vec![Effect::SaveFile {
            request,
            path,
            snapshot,
            options,
        }])
    }

    pub fn write_all(
        &mut self,
        force: bool,
        quit: bool,
        overrides: FileIoOptions,
        silence: ExSilence,
        output: Vec<MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_save.is_some() {
            return Err("保存が完了するまでお待ちください".into());
        }
        let mut remaining: Vec<_> = self
            .buffer_numbers
            .iter()
            .filter(|&(&buffer, _)| self.buffer_is_modified(buffer))
            .map(|(&buffer, &number)| (number, buffer))
            .collect();
        remaining.sort_unstable_by_key(|&(number, _)| number);
        let mut batch = SaveBatch {
            remaining: remaining.into(),
            force,
            quit,
            overrides,
            silence,
            output,
            last_error: None,
        };
        if let Some((_, effects)) = self.next_batch_save(&mut batch) {
            self.pending_save.as_mut().unwrap().batch = Some(batch);
            return Ok(effects);
        }
        self.complete_save_batch(batch)
    }

    fn next_batch_save(&mut self, batch: &mut SaveBatch) -> Option<(RequestId, Vec<Effect>)> {
        while let Some((number, buffer)) = batch.remaining.pop_front() {
            if !self.buffer_is_modified(buffer) {
                continue;
            }
            let Some(path) = self.buffer_names.get(&buffer).cloned() else {
                batch.record_error(format!("E141: No file name for buffer {number}").into());
                continue;
            };
            let write = WriteRequest {
                path: None,
                force: batch.force,
                quit: false,
                lines: None,
                append: false,
            };
            match self.write_buffer(
                self.active_window,
                buffer,
                write,
                ExSilence::MessagesAndErrors,
            ) {
                Ok(effects) => {
                    let effects = self.configure_file_effects(effects, batch.overrides.clone());
                    let pending = self.pending_save.as_mut().expect("batch save request");
                    pending.silence = batch.silence;
                    return Some((pending.request, effects));
                }
                Err(error) => batch.record_error(self.batch_write_diagnostic(&path, &error.into())),
            }
        }
        None
    }

    fn batch_write_diagnostic(&self, path: &std::path::Path, error: &ByteText) -> MessageLine {
        let mut diagnostic = self.file_report(path, "");
        diagnostic.push_text(error);
        self.file_message_line(&diagnostic)
    }

    fn complete_save_batch(&mut self, mut batch: SaveBatch) -> Result<Vec<Effect>, String> {
        let mut effects = Vec::new();
        if batch.quit && batch.last_error.is_none() {
            match self.quit_all(false) {
                Ok(quit) => effects = quit,
                Err(error) => batch.record_error(error.into()),
            }
        }
        if batch.output.len() > 1 && !self.script_ex_active {
            self.show_message_output_lines(batch.output.clone());
        }
        self.report_text_cursor_message_lines(batch.output);
        if let Some(error) = batch.last_error
            && batch.silence != ExSilence::MessagesAndErrors
        {
            return Err(self.message.clone().unwrap_or(error));
        }
        Ok(effects)
    }

    fn recover_command(&mut self) -> Result<Vec<Effect>, String> {
        if self.pending_save.is_some() {
            return Err("保存または復元が完了するまでお待ちください".into());
        }
        if self.file_state().is_none_or(|file| file.recovery.is_none())
            && let Some(effects) = self.recover_edit_journal()?
        {
            return Ok(effects);
        }
        let Some(file) = self.file_state() else {
            return Err("復元するファイルがありません".into());
        };
        let Some(recovery) = file.recovery.clone() else {
            return Err("復元するバックアップがありません".into());
        };
        let path = file.path.clone();
        let options = file.options.clone();
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.pending_save = Some(PendingSave {
            initialized: false,
            range_opened: false,
            end_line: self.buffer().line_count(),
            written_lines: self.buffer().line_count(),
            request,
            buffer: self.windows[self.active_window].buffer,
            batch: None,
            written: None,
            version: 0,
            state_version: 0,
            applied_undo_sequence: 0,
            manual_epoch: self.buffer().manual_modified_epoch(),
            path: path.clone(),
            fileencoding: self
                .fileencoding_name(self.windows[self.active_window].buffer)
                .to_owned(),
            output_format: options.format,
            output_endofline: options.endofline,
            options,
            command_view: CommandView::active(self),
            quit_window: None,
            associate: true,
            adopt_name: false,
            deferred_mark_start: None,
            recovery: true,
            append: false,
            after_auto_write: None,
            whole: true,
            force: false,
            silence: crate::ExSilence::Inherit,
            prior_output: None,
            command_line_scroll: 0,
        });
        self.message = Some("元ファイルを復元中".into());
        Ok(vec![Effect::RecoverFile {
            request,
            path,
            recovery,
            version: 0,
        }])
    }
    pub fn retain_write_messages(&mut self, request: RequestId, messages: Vec<crate::MessageLine>) {
        if messages.is_empty()
            || self
                .pending_save
                .as_ref()
                .is_none_or(|save| save.request != request)
        {
            return;
        }
        let background = crate::history_output::HistoryBackground::capture(self);
        self.pending_save.as_mut().unwrap().prior_output =
            Some(crate::ex::FileContinuationOutput {
                lines: messages,
                background,
                retain_previous_message: true,
                scroll: Some(0),
            });
    }

    pub(super) fn mark_wrapped_write(&mut self, scroll: usize) {
        if let Some(save) = self.pending_save.as_mut() {
            save.command_line_scroll = scroll;
        }
    }

    pub(super) fn inherit_save_output_background(
        &mut self,
        background: crate::history_output::HistoryBackground,
    ) {
        if let Some(output) = self
            .pending_save
            .as_mut()
            .and_then(|save| save.prior_output.as_mut())
        {
            output.background = background;
        }
    }

    pub(super) fn finish_save(
        &mut self,
        request: RequestId,
        result: Result<SavedMeta, SaveFailure>,
    ) -> Vec<Effect> {
        if self
            .pending_save
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        if let Ok(saved) = &result
            && self.pending_save.as_ref().is_some_and(|pending| {
                saved.version == pending.version
                    && !pending.initialized
                    && pending.deferred_mark_start.is_some()
            })
        {
            self.initialize_file_write(request);
        }
        let mut pending = self.pending_save.take().expect("matching save request");
        let mut batch = pending.batch.take();
        let quit = pending.quit_window.is_some();
        let window = pending.quit_window.unwrap_or(pending.command_view.window);
        let same_view = pending.command_view == CommandView::active(self);
        let current = self
            .windows
            .get(window)
            .is_some_and(|pane| pane.buffer == pending.buffer)
            && self.buffers[pending.buffer].version() == pending.version;
        let mut succeeded = false;
        match result {
            Ok(saved) if saved.version == pending.version => {
                if pending.silence == crate::ExSilence::Inherit {
                    pending.prior_output = None;
                }
                succeeded = true;
                let wrapped_report = pending.command_line_scroll > 0
                    && !quit
                    && !pending.range_opened
                    && pending.prior_output.is_none()
                    && pending.after_auto_write.is_none();
                if pending.force && pending.associate {
                    self.set_buffer_readonly(pending.buffer, false);
                }
                let report = if pending.recovery || pending.silence != crate::ExSilence::Inherit {
                    None
                } else {
                    let mut flags = String::new();
                    if let Some(report) = saved.report {
                        match report.conversion {
                            rv_core::WriteConversion::Unchanged => {}
                            rv_core::WriteConversion::Converted => flags.push_str("[converted]"),
                            rv_core::WriteConversion::NotConverted => {
                                flags.push_str("[NOT converted]")
                            }
                        }
                    }
                    let bytes = saved.report.map_or(saved.meta.len, |report| report.bytes);
                    if saved.new_file {
                        flags.push_str(self.new_file_report_flag());
                    }
                    flags.push_str(&self.file_report_flags(
                        pending.output_format,
                        !pending.output_endofline && pending.written_lines > 0,
                        false,
                    ));
                    let mut details = self.file_report_details(flags, pending.written_lines, bytes);
                    if !self.short_message(b'W') {
                        details.push_str(match (pending.append, self.short_message(b'w')) {
                            (true, true) => " [a]",
                            (true, false) => " appended",
                            (false, true) => " [w]",
                            (false, false) => " written",
                        });
                    }
                    let rows = if wrapped_report {
                        pending.command_line_scroll + 1
                    } else {
                        self.range_completion_message_rows()
                    };
                    let report = self.file_message_text_for_rows(
                        &self.file_report(&pending.path, &details),
                        rows,
                    );
                    if self.script_ex_active {
                        self.startup_write_report = Some(StartupWriteReport {
                            path: pending.path.clone(),
                            details,
                            quits_after_write: quit,
                        });
                    }
                    Some(report)
                };
                if batch.is_none()
                    && let Some(report) = report.as_ref()
                {
                    self.record_range_write_report(
                        request,
                        &self.file_report_text(&pending.path),
                        report,
                        quit,
                        pending.range_opened,
                    );
                }
                if pending.associate {
                    if pending.whole {
                        if pending.recovery {
                            self.buffers[pending.buffer].mark_saved_state_after(
                                pending.applied_undo_sequence,
                                pending.state_version,
                                pending.manual_epoch,
                            );
                        } else {
                            self.buffers[pending.buffer].record_undo_save_after(
                                pending.applied_undo_sequence,
                                pending.state_version,
                                pending.manual_epoch,
                            );
                        }
                        self.saved_versions
                            .insert(pending.buffer, pending.state_version);
                        if let Some(written) = pending.written.clone() {
                            self.note_lsp_save(pending.buffer, written);
                        }
                        if self
                            .saved_file_options
                            .get(&pending.buffer)
                            .is_none_or(|saved| saved.manual_epoch <= pending.manual_epoch)
                        {
                            self.saved_file_options.insert(
                                pending.buffer,
                                crate::loading::SavedFileOptions {
                                    value: crate::loading::FileOptionState {
                                        encoding_name: pending.fileencoding,
                                        format: pending.options.format,
                                        endofline: pending.options.endofline,
                                    },
                                    manual_epoch: 0,
                                },
                            );
                        }
                    }
                    let current_options = self.file_options_for(pending.buffer);
                    let mut committed_options = pending.options;
                    committed_options.encoding = current_options.encoding;
                    committed_options.format = current_options.format;
                    committed_options.endofline = current_options.endofline;
                    self.files.insert(
                        pending.buffer,
                        BufferFile {
                            path: pending.path,
                            recovery: None,
                            options: committed_options,
                            meta: Some(saved.meta),
                            roundtrip_warning: (pending.recovery || pending.append)
                                && self
                                    .files
                                    .get(&pending.buffer)
                                    .is_some_and(|file| file.roundtrip_warning),
                        },
                    );
                    self.unloaded_file_options.remove(&pending.buffer);
                    if pending.whole
                        && !pending.append
                        && self.buffers[pending.buffer].version() == pending.version
                    {
                        self.reset_journal(pending.buffer);
                    }
                }
                if let Some(batch) = batch.as_mut() {
                    if let Some(report) = &report {
                        batch.output.push(self.file_message_line(report));
                    }
                } else if let Some(report) = &report {
                    if wrapped_report || self.file_message_needs_confirmation(report) {
                        self.show_message_output_lines(vec![self.file_message_line(report)]);
                    } else {
                        self.report_file_message(report);
                    }
                } else if pending.recovery {
                    self.message = Some("元ファイルを復元しました".into());
                } else {
                    self.clear_message();
                }
                if quit && pending.after_auto_write.is_none() && current {
                    if pending.force
                        || !self.buffer_is_modified(pending.buffer)
                        || self.window_buffer_is_shared(window)
                    {
                        if let Err(error) = self.check_quit_hidden_buffers(window) {
                            if pending.silence != crate::ExSilence::MessagesAndErrors {
                                self.report_text_cursor_message(error);
                            }
                            return self.finish_ex_io(request, false, Vec::new());
                        }
                        let effects = self.finish_window_quit(window, false);
                        return self.finish_ex_io(request, same_view, effects);
                    }
                    if pending.silence != crate::ExSilence::MessagesAndErrors {
                        let name = self
                            .buffer_names
                            .get(&pending.buffer)
                            .map(|path| self.file_report_name(path))
                            .unwrap_or_else(|| "[No Name]".into());
                        let refusal = "E37: No write since last change";
                        let buffer =
                            format!("E162: No write since last change for buffer \"{name}\"");
                        if !self.script_ex_active
                            && self.range_confirmation_io != Some(request)
                            && let Some(report) = report
                        {
                            self.show_message_lines_output(vec![
                                self.file_message_line(&report),
                                refusal.to_owned().into(),
                                buffer.into(),
                            ]);
                        } else if pending.silence == crate::ExSilence::Messages
                            && !self.script_ex_active
                        {
                            let mut lines = pending
                                .prior_output
                                .take()
                                .map_or_else(Vec::new, |output| output.lines);
                            lines.extend([refusal.to_owned().into(), buffer.into()]);
                            self.show_message_output_lines(lines);
                        } else {
                            self.message = Some(format!("{refusal}\n{buffer}"));
                        }
                        return self.finish_ex_io(request, false, Vec::new());
                    }
                }
            }
            result if batch.is_some() => {
                let error = match result {
                    Ok(_) => "保存結果のバージョンが一致しません".into(),
                    Err(SaveFailure::Io(error)) => error.0.into(),
                    Err(SaveFailure::Refused(diagnostic)) => diagnostic,
                };
                let diagnostic = self.batch_write_diagnostic(&pending.path, &error);
                batch.as_mut().unwrap().record_error(diagnostic);
            }
            Ok(_) => self.message = Some("保存結果のバージョンが一致しません".into()),
            Err(_) if pending.silence == crate::ExSilence::MessagesAndErrors => {
                self.clear_message();
                succeeded = true;
            }
            Err(SaveFailure::Refused(diagnostic)) if diagnostic.as_str().starts_with("E17: ") => {
                let line = self.file_message_line(&diagnostic);
                if self.script_ex_active && !pending.recovery {
                    self.startup_write_error = Some(StartupWriteError {
                        diagnostic,
                        opening: None,
                        quit,
                    });
                    self.report_text_cursor_message_lines(vec![line]);
                } else if self.range_confirmation_io == Some(request) {
                    // The deferred question owns the confirmation screen and its line wrapping.
                    self.report_text_cursor_message_lines(vec![line]);
                } else if let Some(mut prior) = pending.prior_output.take() {
                    prior.lines.push(line);
                    self.show_message_output_lines(prior.lines);
                    let metrics = prior.background.text_metrics(self);
                    if let Some(output) = self.history_output.as_mut() {
                        output.use_pre_read_background(prior.background, metrics);
                        output.command_line_scroll = pending.command_line_scroll;
                    }
                } else if pending.command_line_scroll > 0
                    || crate::native_message::native_file_message_width(
                        &diagnostic.to_bytes(),
                        self.ambiwidth(),
                    ) >= usize::from(self.message_footer_columns())
                {
                    self.show_message_output_lines(vec![line]);
                    if let Some(output) = self.history_output.as_mut() {
                        output.command_line_scroll = pending.command_line_scroll;
                    }
                } else {
                    self.report_text_cursor_message_lines(vec![line]);
                    self.show_silent_normal_error();
                }
            }
            Err(failure) => {
                let error = match failure {
                    SaveFailure::Io(error) => error,
                    SaveFailure::Refused(diagnostic) => IoError(diagnostic.as_str().into()),
                };
                let directory = error.0.starts_with("E502: ");
                let opening_error = [
                    "E212: Can't open file for writing",
                    "E166: Can't open linked file for writing",
                ]
                .into_iter()
                .find(|diagnostic| error.0.starts_with('"') && error.0.ends_with(diagnostic));
                let initialized_failure = pending.initialized
                    && (directory || opening_error.is_some() && pending.after_auto_write.is_none());
                let write_message = (pending.append || initialized_failure)
                    .then(|| {
                        let name = self.file_report(&pending.path, "");
                        let diagnostic = if let Some(details) = opening_error {
                            self.file_report(&pending.path, details)
                        } else if directory || error.0.starts_with("E505: ") {
                            let (prefix, details) = if directory {
                                ("E502: ", "is a directory")
                            } else {
                                ("E505: ", "is read-only (add ! to override)")
                            };
                            let mut diagnostic = rv_core::ByteText::from(prefix);
                            diagnostic.push_text(&name);
                            diagnostic.push_text(&details.into());
                            diagnostic
                        } else {
                            return None;
                        };
                        Some((name, diagnostic))
                    })
                    .flatten();
                if self.script_ex_active && !pending.recovery {
                    let mut diagnostic: rv_core::ByteText = error.0.as_str().into();
                    let mut opening = None;
                    if let Some((name, report)) = &write_message {
                        diagnostic = report.clone();
                        if !directory || pending.silence == crate::ExSilence::Inherit {
                            opening = Some(name.clone());
                        }
                    } else if pending.initialized
                        && let Some(details) = opening_error
                    {
                        let name = self.file_report(&pending.path, "");
                        diagnostic = name.clone();
                        diagnostic.push_text(&details.into());
                        opening = Some(name);
                    }
                    self.startup_write_error = Some(StartupWriteError {
                        diagnostic,
                        opening,
                        quit,
                    });
                }
                if pending.silence == crate::ExSilence::Messages {
                    let diagnostic = write_message.map_or_else(
                        || crate::MessageLine::from(error.0),
                        |(_, diagnostic)| self.file_message_line(&diagnostic),
                    );
                    if let Some(mut prior) = pending.prior_output.take() {
                        prior.lines.push(diagnostic);
                        self.show_message_output_lines(prior.lines);
                        let metrics = prior.background.text_metrics(self);
                        if let Some(output) = self.history_output.as_mut() {
                            output.use_pre_read_background(prior.background, metrics);
                            output.command_line_scroll = pending.command_line_scroll;
                        }
                    } else if pending.command_line_scroll > 0
                        || (directory || opening_error.is_some())
                            && crate::native_message::native_file_message_width(
                                diagnostic.bytes(),
                                self.ambiwidth(),
                            ) >= usize::from(self.message_footer_columns())
                    {
                        self.show_message_output_lines(vec![diagnostic]);
                        if let Some(output) = self.history_output.as_mut() {
                            output.command_line_scroll = pending.command_line_scroll;
                        }
                    } else {
                        self.report_text_cursor_message_lines(vec![diagnostic]);
                        self.show_silent_normal_error();
                    }
                } else if (directory || opening_error.is_some())
                    && self.range_confirmation_io == Some(request)
                    && let Some((_, diagnostic)) = &write_message
                {
                    if pending.range_opened && !quit {
                        self.overwrite_range_write_question();
                    }
                    self.report_text_cursor_message_lines(vec![self.file_message_line(diagnostic)]);
                } else if !self.script_ex_active
                    && self.range_confirmation_io != Some(request)
                    && let Some((opening, diagnostic)) = write_message
                {
                    let messages = [
                        self.file_message_line(&opening),
                        self.file_message_line(&diagnostic),
                    ];
                    if (directory || opening_error.is_some())
                        && quit
                        && let Some(mut prior) = pending.prior_output.take()
                    {
                        prior.lines.extend(messages);
                        self.show_message_lines_output(prior.lines);
                        let metrics = prior.background.text_metrics(self);
                        if let Some(output) = self.history_output.as_mut() {
                            output.use_pre_read_background(prior.background, metrics);
                        }
                    } else {
                        self.show_message_lines_output(messages.into());
                    }
                } else {
                    self.message = Some(error.0);
                }
            }
        }
        if let Some(mut batch) = batch {
            if let Some((next, effects)) = self.next_batch_save(&mut batch) {
                let next_save = self.pending_save.as_mut().expect("batch save request");
                next_save.command_view = pending.command_view;
                next_save.batch = Some(batch);
                self.transfer_ex_after_autowrite(request, next);
                return effects;
            }
            return match self.complete_save_batch(batch) {
                Ok(effects) => self.finish_ex_io(request, same_view, effects),
                Err(_) => self.finish_ex_io(request, false, Vec::new()),
            };
        }
        if let Some(after) = pending.after_auto_write {
            return self.finish_autowrite(request, after, window, succeeded, current, same_view);
        }
        if succeeded && let Some(mut prior) = pending.prior_output {
            prior.scroll = Some(if pending.silence == crate::ExSilence::Inherit {
                0
            } else {
                pending.command_line_scroll
            });
            self.report_text_cursor_message_lines(prior.lines.clone());
            return self.finish_ex_io_with_output(request, same_view, Vec::new(), Some(prior));
        }
        self.finish_ex_io(request, succeeded && same_view, Vec::new())
    }
}
