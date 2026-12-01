use crate::{BufferId, Editor, Effect, Event, ExSilence, Key, Mode, RequestId, WindowId};
use rv_core::{
    Buffer, ByteText, Edit, FileMeta, FileOptions, IoError, Loaded, MarkPolicy, Pos, Transaction,
    UndoSave,
};
use std::path::PathBuf;

mod startup_put;
mod startup_read;
mod startup_substitute;

pub(super) const READ_WITHOUT_FILENAME: &str = "E32: No file name";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StartupConfirmationReadReport {
    Read(ByteText),
    Existing(ByteText),
    New(ByteText),
}

pub enum StartupReadonlyWarning {
    Insert,
    Substitute { confirmed: bool },
    Read(ByteText),
    BeforeRead,
}

pub(super) struct FileOptionState {
    pub(super) encoding_name: std::ffi::OsString,
    pub(super) format: rv_core::FileFormat,
    pub(super) endofline: bool,
}

impl FileOptionState {
    pub(super) fn matches(&self, editor: &Editor, buffer: BufferId) -> bool {
        let options = editor.file_options_for(buffer);
        self.encoding_name == editor.fileencoding_name(buffer)
            && self.format == options.format
            && self.endofline == options.endofline
    }
}

pub(super) struct SavedFileOptions {
    pub(super) value: FileOptionState,
    pub(super) manual_epoch: u64,
}
pub struct BufferFile {
    pub recovery: Option<rv_core::RecoveryInfo>,
    pub path: PathBuf,
    pub options: FileOptions,
    pub meta: Option<FileMeta>,
    pub roundtrip_warning: bool,
}
/// A read report whose visibility depends on the editor's physical rows.
pub struct DeferredReadReport {
    pub inserted: std::ops::Range<usize>,
    pub viewport: (usize, usize),
    pub command_scroll: usize,
    buffer: BufferId,
    version: u64,
    message: ByteText,
    echo: Option<crate::CommandLineEcho>,
}

#[derive(Clone, Copy)]
pub(super) enum BufferDeparture {
    Switch { discard_changes: bool },
    Delete { force: bool },
}

struct LoadRevision {
    version: u64,
    modified_epoch: u64,
    file_options: FileOptionState,
}

impl LoadRevision {
    fn capture(editor: &Editor, buffer: BufferId) -> Self {
        let source = &editor.buffers[buffer];
        Self {
            version: source.version(),
            modified_epoch: source.manual_modified_epoch(),
            file_options: editor.file_option_state(buffer),
        }
    }

    fn matches(&self, editor: &Editor, buffer: BufferId) -> bool {
        editor.buffers.get(buffer).is_some_and(|current| {
            current.version() == self.version
                && current.manual_modified_epoch() == self.modified_epoch
                && self.file_options.matches(editor, buffer)
        })
    }
}

pub(super) struct PendingLoad {
    pub(super) stat_reload: bool,
    source_revision: LoadRevision,
    other_destination: Option<(BufferId, LoadRevision)>,
    request: RequestId,
    buffer: BufferId,
    window: WindowId,
    path: PathBuf,
    edit: bool,
    edit_from_first_line: bool,
    departure: BufferDeparture,
    split_file: bool,
    record_departure: bool,
    buffer_switch: Option<BufferId>,
    pub(super) argument_index: Option<usize>,
    jump_position: Option<crate::jumplist::JumpDestination>,
    edit_scroll: usize,
    edit_echo: Option<crate::CommandLineEcho>,
    edit_command_end: Option<(usize, String)>,
    startup: bool,
    after: Option<usize>,
    read_edit: bool,
    read_current_file: bool,
    read_warning: bool,
    silence: ExSilence,
    read_prior_output: Option<crate::ex::FileContinuationOutput>,
    interactive_read: bool,
    read_command_background: Option<String>,
    read_output_background: Option<crate::history_output::HistoryBackground>,
    binary_override: Option<bool>,
    effective_binary: bool,
    startup_substitute: Option<startup_substitute::StartupSubstitute>,
    startup_put: Option<startup_put::StartupPut>,
    startup_insert: Option<StartupInsert>,
    startup_read: Option<Box<startup_read::StartupRead>>,
    read_undo: Option<rv_core::PreparedLineUndo>,
    startup_read_done: Option<startup_read::StartupReadDone>,
}
impl PendingLoad {
    fn is_at_active_view(&self, editor: &Editor) -> bool {
        editor.active_window == self.window
            && editor.windows[editor.active_window].buffer == self.buffer
    }

    fn destination_is_current(&self, editor: &Editor) -> bool {
        if self.after.is_some() {
            return true;
        }
        let destination = self
            .buffer_switch
            .or_else(|| editor.find_named_buffer(&self.path))
            .filter(|&id| id != self.buffer);
        match (&self.other_destination, destination) {
            (None, None) => true,
            (Some((id, revision)), Some(target)) => {
                *id == target && revision.matches(editor, target)
            }
            _ => false,
        }
    }

    fn is_startup_argument(&self) -> bool {
        self.startup_put.is_some()
            || self.startup_insert.is_some()
            || self.startup_read.is_some()
            || self.startup_substitute.is_some()
    }
}
struct StartupInsert {
    line: ByteText,
    append_at: Option<usize>,
    cursor: Pos,
    policy: MarkPolicy,
    record: Vec<Key>,
    open_line: bool,
    mark_change: bool,
}
impl Editor {
    pub fn startup_edit_snapshot(&self) -> Option<&rv_core::Snapshot> {
        let (buffer, _, snapshot) = self.startup_edit_snapshot.as_ref()?;
        (*buffer == self.windows[self.active_window].buffer).then_some(snapshot)
    }

    pub fn startup_edit_request(&self) -> Option<RequestId> {
        let (buffer, request, _) = self.startup_edit_snapshot.as_ref()?;
        (*buffer == self.windows[self.active_window].buffer).then_some(*request)
    }

    /// 設定内の最初の行操作に起動argumentの読込を接続する。
    pub fn arm_startup_argument(&mut self, path: PathBuf) {
        let buffer = self.windows[self.active_window].buffer;
        if self.buffers[buffer].version() == 0
            && self.buffers[buffer].is_empty_buffer()
            && !self.buffer_names.contains_key(&buffer)
        {
            self.startup_argument = Some((buffer, path));
        }
    }

    pub fn is_startup_argument_load(&self, request: RequestId) -> bool {
        self.pending_load
            .as_ref()
            .is_some_and(|load| load.request == request && load.is_startup_argument())
    }
    pub(super) fn startup_buffer_name(&self, buffer: BufferId) -> Option<&std::path::Path> {
        self.startup_argument
            .as_ref()
            .filter(|(id, _)| *id == buffer)
            .map(|(_, path)| path.as_path())
            .or_else(|| {
                self.pending_load
                    .as_ref()
                    .filter(|load| load.buffer == buffer && load.is_startup_argument())
                    .map(|load| load.path.as_path())
            })
    }
    pub fn disarm_startup_argument(&mut self) {
        self.startup_argument = None;
    }
    pub fn startup_read_name(&self, request: RequestId) -> Option<String> {
        self.startup_read_name_text(request)
            .map(|name| String::from_utf8_lossy(&name.to_bytes()).into_owned())
    }
    pub fn startup_read_name_text(&self, request: RequestId) -> Option<ByteText> {
        self.pending_load
            .as_ref()
            .filter(|load| load.request == request)
            .filter(|load| {
                !load
                    .startup_substitute
                    .as_ref()
                    .is_some_and(startup_substitute::StartupSubstitute::silent_confirmation)
            })
            .map(|load| self.file_report_text(&load.path))
    }
    pub fn startup_edit_read_name(&self, request: RequestId) -> Option<String> {
        self.startup_edit_read_name_text(request)
            .map(|name| String::from_utf8_lossy(&name.to_bytes()).into_owned())
    }
    pub fn startup_edit_read_name_text(&self, request: RequestId) -> Option<ByteText> {
        self.pending_load
            .as_ref()
            .filter(|load| load.request == request && load.edit && load.after.is_none())
            .map(|load| self.file_report_text(&load.path))
    }

    pub fn startup_edit_read_prefix(&self, request: RequestId) -> Option<ByteText> {
        let load = self.pending_load.as_ref().filter(|load| {
            load.request == request && load.edit && load.silence == ExSilence::Inherit
        })?;
        Some(self.file_message_text_for_rows(&self.file_report(&load.path, ""), 1))
    }
    /// Cancel only the initial read owned by this request; its result may arrive later.
    pub fn cancel_startup_file_read(&mut self, request: RequestId) -> bool {
        if self
            .pending_load
            .as_ref()
            .is_none_or(|load| load.request != request)
        {
            return false;
        }
        let pending = self.pending_load.take().expect("matching startup read");
        if pending.after.is_none() {
            self.buffer_names
                .entry(pending.buffer)
                .or_insert(pending.path);
        }
        self.disarm_startup_argument();
        self.startup_load_effects.clear();
        true
    }
    pub fn cancel_startup_argument(&mut self) {
        self.disarm_startup_argument();
        if self
            .pending_load
            .as_ref()
            .is_some_and(|load| load.is_startup_argument() || load.read_undo.is_some())
        {
            self.pending_load = None;
        }
        self.startup_load_effects.clear();
    }
    pub(super) fn take_startup_load_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.startup_load_effects)
    }
    pub(super) fn defer_startup_insert(
        &mut self,
        key: (Key, bool, Option<&ByteText>),
        prepared: &rv_core::PreparedNativeEdit,
        policy: MarkPolicy,
        mark_change: bool,
    ) -> bool {
        let Some((buffer, _)) = self.startup_argument.as_ref() else {
            return false;
        };
        if *buffer != self.windows[self.active_window].buffer
            || !self.buffer().is_empty_buffer()
            || self.buffer().version() != 0
            || self.buffer_names.contains_key(buffer)
        {
            self.disarm_startup_argument();
            return false;
        }
        let (_, path) = self.startup_argument.take().expect("armed argument");
        let append_at = match policy {
            MarkPolicy::Linewise { at, .. } => Some(at),
            _ => None,
        };
        let open_line = matches!(policy, MarkPolicy::Linewise { .. });
        let cursor = if open_line {
            Pos {
                line: append_at.expect("open line"),
                byte: 0,
            }
        } else {
            prepared.cursor_after
        };
        let mut record = Vec::new();
        if self.insert_recording.is_some() {
            crate::insert::record_insert_keys(&mut record, key.0, key.1, key.2);
        }
        self.startup_load_effects = self.start_load(path, false, None);
        let pending = self.pending_load.as_mut().expect("startup load");
        pending.startup = true;
        pending.startup_insert = Some(StartupInsert {
            line: prepared.edit.text.clone(),
            append_at,
            cursor,
            policy: if matches!(policy, MarkPolicy::Text) {
                prepared.mark_policy
            } else {
                policy
            },
            record,
            open_line,
            mark_change,
        });
        true
    }
    fn finish_startup_insert(
        &mut self,
        pending: PendingLoad,
        insert: StartupInsert,
        loaded: Loaded,
        report: Option<ByteText>,
    ) -> Vec<Effect> {
        let target = pending.buffer;
        let modelines = self.file_modelines(&loaded.text);
        let first_end = loaded
            .text
            .split_ranges('\n')
            .next()
            .expect("first line")
            .end;
        // 読込前の空bufferを最初の変更と同じundo履歴へ残す。
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![Edit {
                    range: 0..0,
                    text: loaded.text.clone(),
                }],
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_before: Pos::default(),
                cursor_after: Pos::default(),
            })
        });
        let edit = if let Some(at) = insert.append_at {
            let byte = if at == 0 { 0 } else { first_end };
            Edit {
                range: byte..byte,
                text: "\n".into(),
            }
        } else {
            Edit {
                range: 0..first_end,
                text: insert.line,
            }
        };
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![edit],
                mark_policy: insert.policy,
                undo_save: UndoSave::Continue,
                cursor_before: Pos::default(),
                cursor_after: insert.cursor,
            })
        });
        self.set_buffer_binary(
            target,
            pending.effective_binary,
            pending.binary_override.is_some(),
        );
        self.set_buffer_readonly(target, loaded.readonly);
        self.record_startup_readonly_warning(target, StartupReadonlyWarning::Insert);
        self.record_read_eol(
            target,
            (!loaded.is_empty_file() && !loaded.options.endofline)
                .then_some(loaded.text.split_count('\n')),
        );
        self.buffer_names.insert(target, pending.path.clone());
        self.files.insert(
            target,
            BufferFile {
                path: pending.path,
                options: loaded.options,
                meta: loaded.meta,
                recovery: loaded.recovery.clone(),
                roundtrip_warning: loaded.roundtrip_warning,
            },
        );
        self.unloaded_file_options.remove(&target);
        self.sync_file_option_values(target);
        self.record_saved_file_options(target);
        self.initialize_recovery_modified(target);
        self.set_cursor(insert.cursor);
        if insert.open_line {
            self.insert_start = self
                .buffer()
                .native_position(insert.cursor)
                .expect("open line");
            self.buffers[target].set_change_mark(insert.cursor);
        } else {
            self.insert_undo_saved = true;
            if insert.mark_change {
                self.buffers[target].set_change_mark(Pos::default());
            }
        }
        if let Some(record) = self.insert_recording.as_mut() {
            record.extend(insert.record);
        }
        self.message = if loaded.recovery.is_some() {
            Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
        } else {
            loaded
                .roundtrip_warning
                .then(|| "文字コードの往復変換が一致しません。上書きには :w! が必要です".into())
        };
        self.apply_file_modelines(modelines);
        if self.message.is_none()
            && let Some(report) = report
        {
            self.show_file_read_report(report);
        }
        self.drain_input()
    }
    fn record_startup_readonly_warning(
        &mut self,
        target: BufferId,
        warning: StartupReadonlyWarning,
    ) -> bool {
        if self.script_ex_active && self.readonly() && self.readonly_warned.insert(target) {
            self.startup_readonly_warning = Some(warning);
            return true;
        }
        false
    }
    pub fn take_startup_readonly_warning(&mut self) -> Option<StartupReadonlyWarning> {
        self.startup_readonly_warning.take()
    }
    pub fn take_file_read_report(&mut self) -> Option<String> {
        self.take_file_read_report_text()
            .map(|report| String::from_utf8_lossy(&report.to_bytes()).into_owned())
    }
    pub fn take_file_read_report_text(&mut self) -> Option<ByteText> {
        self.file_read_report.take()
    }
    pub fn take_deferred_read_report(&mut self) -> Option<DeferredReadReport> {
        if self.command_needs_response() || self.command_line.is_some() {
            self.deferred_read_report = None;
            return None;
        }
        if self.command_is_pending() {
            return None;
        }
        self.deferred_read_report.take().filter(|report| {
            self.message.is_none()
                && self.windows[self.active_window].buffer == report.buffer
                && (report.command_scroll > 0 || self.buffer().version() == report.version)
        })
    }

    pub fn show_deferred_read_report(&mut self, report: DeferredReadReport) {
        self.show_file_read_report_with_echo(report.message, report.echo, report.command_scroll);
    }

    pub fn clear_file_report(&mut self) {
        if self.edit_file_report_visible() {
            self.message = None;
        }
        self.edit_file_report = None;
    }
    pub fn handle_startup_confirmation_line_end(&mut self, key: Key) -> Vec<Effect> {
        let report = self
            .edit_file_report
            .clone()
            .filter(|_| self.edit_file_report_visible());
        let buffer = self.windows[self.active_window].buffer;
        let version = self.buffer().version();
        let effects = self.handle(Event::Key(key));
        if let Some(report) = report
            && self.message.is_none()
            && self.mode == Mode::Normal
            && self.windows[self.active_window].buffer == buffer
            && self.buffer().version() == version
            && self.edit_file_report.as_ref() == Some(&report)
            && !self.command_is_pending()
        {
            self.message = Some(report);
        }
        effects
    }
    fn show_file_read_report(&mut self, report: impl Into<ByteText>) {
        self.show_file_read_report_with_echo(report.into(), None, 0);
    }
    fn show_file_read_report_with_echo(
        &mut self,
        report: ByteText,
        echo: Option<crate::CommandLineEcho>,
        command_scroll: usize,
    ) {
        if command_scroll != 0 && echo.is_none() {
            self.file_read_report = Some(self.show_wrapped_file_report(&report, command_scroll));
            self.edit_file_report = self.message.clone();
            return;
        }
        let report = self.file_message_text_for_rows(&report, 1);
        self.file_read_report = Some(report.clone());
        if self.file_message_needs_confirmation(&report) {
            self.show_message_output_lines(vec![self.file_message_line(&report)]);
        } else if let Some(mut echo) = echo {
            echo.repaint_message(&report, self.cols);
            self.report_file_message_echo(&report, echo);
        } else {
            self.report_file_message(&report);
        }
        self.edit_file_report = self.message.clone();
    }
    fn show_wrapped_file_report(&mut self, report: &ByteText, command_scroll: usize) -> ByteText {
        let width = self.message_footer_columns();
        let truncate_start = self.short_message(b't');
        let truncate_middle = truncate_start && self.short_message(b'T');
        let mut display = self.file_message_text_for_rows(report, command_scroll + 1);
        if truncate_middle {
            display = match width {
                2 | 3 => ByteText::from("..."),
                _ => crate::native_message::truncate_native_message(
                    &display.to_bytes(),
                    usize::from(width.saturating_sub(1)),
                    self.ambiwidth(),
                ),
            };
        }
        if crate::native_message::native_file_message_width(&display.to_bytes(), self.ambiwidth())
            >= usize::from(width)
        {
            let displayed = if truncate_middle {
                crate::native_message::truncate_native_file_message(
                    &display.to_bytes(),
                    usize::from(self.cols),
                    self.ambiwidth(),
                )
            } else {
                display.clone()
            };
            self.show_message_output_lines(vec![self.file_message_line(&displayed)]);
            if let Some(output) = self.history_output.as_mut() {
                // A scrolled file report restores the ruler before redrawing the body.
                output.retain_file_report_on_ack = truncate_start;
            }
        } else {
            self.report_file_message(&display);
        }
        display
    }
    pub fn retained_file_report_output(&self) -> Option<&crate::HistoryOutput> {
        self.retained_file_report_output
            .as_ref()
            .map(|(output, _)| output)
    }
    pub fn retained_file_report_search_rows(&self) -> Option<usize> {
        let (output, display) = self.retained_file_report_output.as_ref()?;
        (*display == crate::history_output::FileReportDisplay::ConfirmedSearch)
            .then(|| output.file_report_search_rows(self.cols, self.rows))
    }
    pub fn retained_file_report_input_tail(&self) -> Option<(usize, u16)> {
        let (_, display) = self.retained_file_report_output.as_ref()?;
        match *display {
            crate::history_output::FileReportDisplay::AfterDirectInput { rows, column } => {
                Some((rows, column))
            }
            _ => None,
        }
    }
    pub fn retains_file_report_prompt(&self) -> bool {
        self.retained_file_report_output
            .as_ref()
            .is_some_and(|(_, display)| {
                *display == crate::history_output::FileReportDisplay::AfterDirectOutput
            })
    }
    fn read_command_echo(&self, pending: &PendingLoad) -> Option<crate::CommandLineEcho> {
        if pending.read_warning {
            return Some(self.readonly_read_echo(&pending.path));
        }
        let background = pending.read_command_background.as_deref()?;
        if !pending.interactive_read
            || self.wrapped_file_read_scroll != 0
            || self.range_confirmation_io == Some(pending.request)
        {
            return None;
        }
        Some(crate::CommandLineEcho::message_echo(
            &self.file_report(&pending.path, ""),
            background,
            self.cols,
            self.ambiwidth(),
        ))
    }

    fn readonly_read_echo(&self, path: &std::path::Path) -> crate::CommandLineEcho {
        crate::CommandLineEcho::message_echo(
            &self.file_report(path, ""),
            crate::READONLY_WARNING,
            self.cols,
            self.ambiwidth(),
        )
    }
    fn readonly_read_report_line(
        &self,
        path: &std::path::Path,
        report: &ByteText,
    ) -> crate::MessageLine {
        let mut echo = self.readonly_read_echo(path);
        echo.repaint_message(report, self.cols);
        crate::MessageLine::new(report.to_bytes(), echo.physical_text())
    }
    /// Rootが取得したHOMEを、表示するfile名の短縮に使う。
    pub fn set_home_directory(&mut self, home: Option<PathBuf>) {
        self.home_directory = home;
    }
    /// Rootが取得した実HOME。照会表示で環境変数の表記と両方を照合する。
    pub fn set_resolved_home_directory(&mut self, home: Option<PathBuf>) {
        self.resolved_home_directory = home;
    }
    pub fn option_home_directories(&self) -> [Option<&std::path::Path>; 2] {
        [
            self.resolved_home_directory.as_deref(),
            self.home_directory.as_deref(),
        ]
    }
    /// 起動引数の元表記を、buffer名とは別に成功報告へ渡す。
    pub fn set_startup_file_report_name(&mut self, name: Option<PathBuf>) {
        self.startup_file_report_name = name;
    }
    pub fn startup_read_argument_name(&self) -> Option<&std::path::Path> {
        self.startup_file_report_name
            .as_deref()
            .filter(|_| self.has_unloaded_startup_argument())
    }
    fn has_unloaded_startup_argument(&self) -> bool {
        self.startup_argument.as_ref().is_some_and(|(buffer, _)| {
            *buffer == self.windows[self.active_window].buffer
                && self.buffer().version() == 0
                && self.buffer().is_empty_buffer()
        })
    }
    pub fn mark_current_file_read(&mut self, request: RequestId) {
        if let Some(load) = self
            .pending_load
            .as_mut()
            .filter(|load| load.request == request && load.read_undo.is_some())
        {
            load.read_current_file = true;
        } else {
            self.mark_current_file_read_after_warning(request);
        }
    }
    /// editまたは初期openの成功情報が現在のmessageを所有しているか。
    pub fn edit_file_report_visible(&self) -> bool {
        self.edit_file_report
            .as_ref()
            .is_some_and(|report| self.message.as_ref() == Some(report))
    }
    pub fn pending_interactive_edit_report(&self) -> Option<RequestId> {
        let load = self.pending_load.as_ref()?;
        (load.edit
            && !load.startup
            && load.after.is_none()
            && load.interactive_read
            && load.edit_scroll == 0
            && load.silence == ExSilence::Inherit
            && !self.short_message(b'F'))
        .then_some(load.request)
    }

    pub fn edit_file_report_parts(&self, request: RequestId) -> Option<(&str, &str)> {
        let [report] = self.ex_scrollback.lines.as_slice() else {
            return None;
        };
        let progress = self.ex_scrollback.file_read_report.as_ref()?;
        (progress.request == request
            && self.edit_file_report_visible()
            && self.history_output.is_none())
        .then_some((&progress.name, report))
    }
    pub fn opening_file_report_name(&self) -> Option<&str> {
        let progress = self.ex_scrollback.file_read_report.as_ref()?;
        if progress.startup && self.command_line().is_none() {
            self.edit_file_report_parts(progress.request)
                .map(|(name, _)| name.trim_end_matches(' '))
        } else {
            None
        }
    }
    pub(super) fn file_message_text_for_rows(&self, message: &ByteText, rows: usize) -> ByteText {
        if !self.short_message(b't') {
            return message.clone();
        }
        crate::native_message::truncate_native_file_message(
            &message.to_bytes(),
            usize::from(self.cols)
                .saturating_mul(rows)
                .saturating_sub(usize::from(
                    self.cols.saturating_sub(self.message_footer_columns()),
                ))
                .saturating_sub(1),
            self.ambiwidth(),
        )
    }
    pub(super) fn file_message_needs_confirmation(&self, report: &ByteText) -> bool {
        !self.short_message(b't')
            && crate::native_message::native_file_message_width(
                &report.to_bytes(),
                self.ambiwidth(),
            ) >= usize::from(self.message_footer_columns())
    }
    pub fn message(&self) -> Option<&str> {
        self.message.as_deref()
    }
    pub fn file_state(&self) -> Option<&BufferFile> {
        self.files.get(&self.windows[self.active_window].buffer)
    }
    pub fn file_options(&self) -> FileOptions {
        self.file_options_for(self.windows[self.active_window].buffer)
    }
    pub(super) fn file_options_for(&self, buffer: BufferId) -> FileOptions {
        self.files
            .get(&buffer)
            .map(|file| file.options.clone())
            .or_else(|| self.unloaded_file_options.get(&buffer).cloned())
            .unwrap_or_else(|| {
                use std::os::unix::ffi::OsStrExt;
                let values = &self.buffer_options[&buffer];
                let crate::OptionValue::Str(encoding) = &values["fileencoding"] else {
                    unreachable!("encoding type")
                };
                let crate::OptionValue::Str(format) = &values["fileformat"] else {
                    unreachable!("format type")
                };
                FileOptions {
                    endofline: matches!(values["endofline"], crate::OptionValue::Bool(true)),
                    encoding: if encoding.is_empty() {
                        rv_core::Encoding::Utf8
                    } else {
                        rv_core::Encoding::from_name(&rv_core::ByteText::from_bytes(
                            encoding.as_bytes(),
                        ))
                    },
                    format: match format.as_bytes() {
                        b"" => rv_core::FileFormat::Empty,
                        b"dos" => rv_core::FileFormat::Dos,
                        b"mac" => rv_core::FileFormat::Mac,
                        _ => rv_core::FileFormat::Unix,
                    },
                    ..Default::default()
                }
            })
    }
    pub(super) fn fileencoding_name(&self, buffer: BufferId) -> &std::ffi::OsStr {
        let crate::OptionValue::Str(name) = &self.buffer_options[&buffer]["fileencoding"] else {
            unreachable!("encoding type")
        };
        name
    }
    fn file_option_state(&self, buffer: BufferId) -> FileOptionState {
        let options = self.file_options_for(buffer);
        FileOptionState {
            encoding_name: self.fileencoding_name(buffer).to_owned(),
            format: options.format,
            endofline: options.endofline,
        }
    }
    pub(super) fn record_saved_file_options(&mut self, buffer: BufferId) {
        self.saved_file_options.insert(
            buffer,
            SavedFileOptions {
                value: self.file_option_state(buffer),
                manual_epoch: 0,
            },
        );
    }
    pub(super) fn set_buffer_modified(&mut self, buffer: BufferId, modified: bool) {
        let saved = self.saved_versions.get(&buffer).copied().unwrap_or(0);
        self.buffers[buffer].set_modified(modified, saved);
        if !modified {
            self.saved_file_options.insert(
                buffer,
                SavedFileOptions {
                    value: self.file_option_state(buffer),
                    manual_epoch: self.buffers[buffer].manual_modified_epoch(),
                },
            );
        }
    }
    pub(super) fn initialize_recovery_modified(&mut self, buffer: BufferId) {
        if self
            .files
            .get(&buffer)
            .is_some_and(|file| file.recovery.is_some())
        {
            self.buffers[buffer].mark_history_modified();
        }
    }
    pub(super) fn sync_file_option_values(&mut self, buffer: BufferId) {
        use std::os::unix::ffi::OsStringExt;
        let options = self.file_options_for(buffer);
        let values = self
            .buffer_options
            .get_mut(&buffer)
            .expect("buffer options");
        values.insert(
            "fileencoding",
            crate::OptionValue::Str(std::ffi::OsString::from_vec(options.encoding.name_bytes())),
        );
        values.insert(
            "fileformat",
            crate::OptionValue::Str(options.format.name().into()),
        );
        values.insert("endofline", crate::OptionValue::Bool(options.endofline));
    }
    pub(super) fn set_file_options_for(&mut self, buffer: BufferId, options: FileOptions) {
        if let Some(file) = self.files.get_mut(&buffer) {
            file.options = options;
        } else {
            self.unloaded_file_options.insert(buffer, options);
        }
    }
    pub(super) fn configure_file_read(
        &mut self,
        request: RequestId,
        mut options: crate::FileIoOptions,
    ) -> crate::FileIoOptions {
        let encoding_buffer = self
            .pending_load
            .as_ref()
            .filter(|pending| pending.request == request)
            .and_then(|pending| {
                if pending.after.is_some() || !pending.edit {
                    Some(pending.buffer)
                } else {
                    self.find_named_buffer(&pending.path)
                        .filter(|buffer| self.files.contains_key(buffer))
                }
            });
        self.configure_file_encodings(&mut options, encoding_buffer);
        self.configure_file_formats(&mut options, encoding_buffer);
        let default_binary = self
            .pending_load
            .as_ref()
            .filter(|p| p.request == request)
            .map(|p| {
                if p.after.is_some() || !p.edit {
                    self.binary_for(p.buffer)
                } else if let Some(target) = self
                    .find_named_buffer(&p.path)
                    .filter(|target| self.files.contains_key(target))
                {
                    self.binary_for(target)
                } else {
                    matches!(
                        self.global_option("binary"),
                        Some(crate::OptionValue::Bool(true))
                    )
                }
            })
            .unwrap_or(false);
        if options.encoding.is_none() {
            use std::os::unix::ffi::OsStrExt;
            if let Some(crate::OptionValue::Str(name)) = self.global_option("fileencoding") {
                let encoding =
                    rv_core::Encoding::from_name(&rv_core::ByteText::from_bytes(name.as_bytes()));
                options.missing_encoding =
                    (encoding != rv_core::Encoding::Internal).then_some(encoding);
            }
        }
        options.default_binary = default_binary;
        options.keep_bom = !options.read_edit
            && self.pending_load.as_ref().is_some_and(|pending| {
                pending.request == request
                    && pending.after.is_some()
                    && self.file_options_for(pending.buffer).bom
            });
        if let Some(pending) = self
            .pending_load
            .as_mut()
            .filter(|pending| pending.request == request)
        {
            pending.read_edit = options.read_edit;
            pending.binary_override = options.binary;
            pending.effective_binary = options.is_binary();
        }
        options
    }
    pub(super) fn initialize_file_read(&mut self, request: RequestId, format: rv_core::FileFormat) {
        if let Some((buffer, read_edit, binary)) = self
            .pending_load
            .as_ref()
            .filter(|pending| {
                pending.request == request
                    && pending.after.is_some()
                    && pending.is_at_active_view(self)
                    && pending.source_revision.matches(self, pending.buffer)
            })
            .map(|pending| (pending.buffer, pending.read_edit, pending.binary_override))
        {
            if read_edit {
                let mut options = self.file_options_for(buffer);
                options.format = format;
                self.set_file_options_for(buffer, options);
                self.buffer_options
                    .get_mut(&buffer)
                    .expect("buffer options")
                    .insert("fileformat", crate::OptionValue::Str(format.name().into()));
                // This request's own pre-open change is part of the expected state at completion.
                let revision = &mut self
                    .pending_load
                    .as_mut()
                    .expect("matching read")
                    .source_revision;
                revision.file_options.format = format;
            }
            if let Some(binary) = binary {
                self.set_buffer_binary(buffer, binary, true);
            }
        }
    }
    pub(super) fn is_pending_load(&self, request: RequestId) -> bool {
        self.pending_load
            .as_ref()
            .is_some_and(|pending| pending.request == request)
    }
    pub(super) fn cancel_ex_load(&mut self, request: RequestId) {
        if self.is_pending_load(request) {
            self.pending_load = None;
        }
    }

    pub(super) fn cancel_buffer_delete(&mut self) {
        if self
            .pending_load
            .as_ref()
            .is_some_and(|load| matches!(load.departure, BufferDeparture::Delete { .. }))
        {
            self.pending_load = None;
        }
    }
    pub(super) fn split_file_command(
        &mut self,
        direction: crate::SplitDirection,
        size: Option<u16>,
        path: Option<PathBuf>,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        let window = self.split_window(direction, size)?;
        Ok(path.map_or_else(Vec::new, |path| {
            self.open_in_new_window(window, path, silence, true)
        }))
    }

    pub(super) fn tab_file_command(
        &mut self,
        position: Option<usize>,
        path: Option<PathBuf>,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        let window = self.create_tab(position, path.is_none())?;
        Ok(path.map_or_else(Vec::new, |path| {
            self.open_in_new_window(window, path, silence, false)
        }))
    }

    fn open_in_new_window(
        &mut self,
        window: WindowId,
        path: PathBuf,
        silence: ExSilence,
        record_departure: bool,
    ) -> Vec<Effect> {
        let original = self.windows[window].buffer;
        if let Some(target) = self.find_named_buffer(&path) {
            if target == original {
                return Vec::new();
            }
            if self.files.contains_key(&target) {
                let buffer = &self.buffers[target];
                let line = if self.windows.values().any(|window| window.buffer == target) {
                    0
                } else {
                    buffer.mark('"').unwrap_or_default().line
                };
                let position = Pos {
                    line: line.min(buffer.line_count() - 1),
                    byte: 0,
                };
                let cursor = crate::motion::destination(buffer, position, '^', None, 1)
                    .expect("split target line")
                    .0;
                if record_departure {
                    self.record_window_jump(window);
                }
                self.ensure_window_options(window, target);
                self.windows[window].buffer = target;
                self.note_buffer_used(target);
                self.windows[window].alternate = Some(original);
                self.windows[window].topline = 0;
                self.windows[window].top_screen_row = 0;
                self.set_cursor(cursor);
                return Vec::new();
            }
        }
        let effects = self.start_load(path, true, None);
        let pending = self.pending_load.as_mut().expect("split load");
        pending.split_file = true;
        pending.record_departure = record_departure;
        pending.silence = silence;
        if silence != ExSilence::Inherit {
            self.clear_message();
        }
        effects
    }

    pub(super) fn switch_buffer(
        &mut self,
        target: BufferId,
        force: bool,
        silence: ExSilence,
        argument_index: Option<usize>,
    ) -> Result<Vec<Effect>, String> {
        let window = self.active_window;
        let original = self.windows[window].buffer;
        if target == original {
            if let Some(index) = argument_index {
                self.windows[window].argument_index = index;
            }
            return Ok(Vec::new());
        }
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        let shared = self.current_buffer_is_shared();
        let hidden = self.keep_hidden_buffers();
        let modified = self.is_modified();
        if modified && !shared && !hidden {
            let autowrite = self.autowrite_all()
                || self.global_option("autowrite") == Some(&crate::OptionValue::Bool(true));
            if autowrite {
                let result = self.begin_autowrite(crate::saving::AfterAutoWrite::SwitchBuffer {
                    target,
                    force,
                    silence,
                    argument_index,
                });
                if result.is_ok() || !force {
                    return result;
                }
            }
            if !force {
                return Err(self.unsaved_file_change_error());
            }
        }
        self.enter_buffer_at(target, silence, None, argument_index)
    }

    pub(super) fn keep_hidden_buffers(&self) -> bool {
        self.global_option("hidden") == Some(&crate::OptionValue::Bool(true))
    }

    pub(super) fn enter_buffer(
        &mut self,
        target: BufferId,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.enter_buffer_at(target, silence, None, None)
    }

    pub(super) fn enter_buffer_at(
        &mut self,
        target: BufferId,
        silence: ExSilence,
        jump_position: Option<crate::jumplist::JumpDestination>,
        argument_index: Option<usize>,
    ) -> Result<Vec<Effect>, String> {
        self.enter_buffer_with_departure(
            target,
            silence,
            jump_position,
            BufferDeparture::Switch {
                discard_changes: false,
            },
            argument_index,
        )
    }

    /// `enter_buffer()` that unloads the departing buffer even when it has
    /// changes (`:cc!` without 'hidden').
    pub(super) fn enter_buffer_discarding(
        &mut self,
        target: BufferId,
        silence: ExSilence,
        discard: bool,
    ) -> Result<Vec<Effect>, String> {
        self.enter_buffer_with_departure(
            target,
            silence,
            None,
            BufferDeparture::Switch {
                discard_changes: discard,
            },
            None,
        )
    }

    pub(super) fn enter_buffer_with_departure(
        &mut self,
        target: BufferId,
        silence: ExSilence,
        jump_position: Option<crate::jumplist::JumpDestination>,
        departure: BufferDeparture,
        argument_index: Option<usize>,
    ) -> Result<Vec<Effect>, String> {
        let window = self.active_window;
        let original = self.windows[window].buffer;
        let number = self
            .buffer_number(target)
            .ok_or("E86: Buffer does not exist")?;
        let path = self.buffer_name_by_number(number);
        if let Some(path) = path.filter(|_| !self.files.contains_key(&target)) {
            let effects = self.start_load(path.to_path_buf(), true, None);
            let pending = self.pending_load.as_mut().expect("buffer load");
            pending.buffer_switch = Some(target);
            pending.argument_index = argument_index;
            pending.jump_position = jump_position;
            pending.departure = departure;
            pending.silence = silence;
            if silence != ExSilence::Inherit {
                self.clear_message();
            }
            return Ok(effects);
        }

        if jump_position.is_none() {
            self.record_window_jump(window);
        }
        self.remember_buffer_position(window, original);
        let cursor = jump_position.map_or_else(
            || {
                self.buffer_switch_position(window, target)
                    .unwrap_or_default()
            },
            |jump| jump.resolve(&self.buffers[target]),
        );
        self.ensure_window_options(window, target);
        let pane = &mut self.windows[window];
        pane.buffer = target;
        if let Some(index) = argument_index {
            pane.argument_index = index;
        }
        pane.alternate = Some(original);
        pane.ex_line_context = None;
        pane.context_marks = [Some(Pos::default()), None];
        pane.topline = 0;
        pane.top_screen_row = 0;
        self.note_buffer_used(target);
        self.set_cursor(cursor);
        self.finish_buffer_departure(original, departure);
        Ok(Vec::new())
    }

    fn finish_buffer_departure(&mut self, original: BufferId, departure: BufferDeparture) {
        match departure {
            BufferDeparture::Delete { .. } => self.finish_buffer_delete(original),
            BufferDeparture::Switch { discard_changes } => {
                if !self.keep_hidden_buffers()
                    && !self
                        .windows
                        .values()
                        .any(|window| window.buffer == original)
                    && (discard_changes || !self.buffer_is_modified(original))
                {
                    self.unload_buffer(original);
                }
            }
        }
    }

    fn remember_buffer_position(&mut self, window: WindowId, buffer: BufferId) {
        let cursor = self.windows[window].cursor;
        self.windows[window].buffer_positions.insert(buffer, cursor);
        self.buffers[buffer].set_mark('"', cursor);
    }

    fn buffer_switch_position(&self, window: WindowId, target: BufferId) -> Option<Pos> {
        let mut cursor = self.windows[window]
            .buffer_positions
            .get(&target)
            .copied()
            .or_else(|| self.buffers[target].mark('"'))?;
        if self.global_option("startofline") == Some(&crate::OptionValue::Bool(true)) {
            cursor.byte = 0;
        }
        Some(cursor)
    }

    pub(super) fn edit_requires_write(&self, path: Option<&std::path::Path>) -> bool {
        if !self.is_modified() {
            return false;
        }
        let current = self.windows[self.active_window].buffer;
        let reloading = path.is_none_or(|path| self.find_named_buffer(path) == Some(current));
        reloading || (!self.keep_hidden_buffers() && !self.current_buffer_is_shared())
    }

    pub(super) fn edit_command(
        &mut self,
        path: Option<PathBuf>,
        force: bool,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        if !force && self.edit_requires_write(path.as_deref()) {
            self.remember_refused_edit_target(path.as_deref());
            return Err(self.unsaved_file_change_error());
        }
        let edit_from_first_line = path.is_none() && self.cpoptions_contains(b'g');
        let mut path = path
            .or_else(|| self.ex_filename('%').map(std::path::Path::to_path_buf))
            .ok_or("E32: No file name")?;
        if let Some(target) = self.find_named_buffer(&path)
            && let Some(file) = self.files.get(&target)
        {
            let window = &self.windows[self.active_window];
            if target != window.buffer {
                let remembered = window.buffer_positions.get(&target).copied();
                let shown = self.windows.values().find(|pane| pane.buffer == target);
                let line = remembered
                    .or_else(|| shown.map(|pane| pane.cursor))
                    .or_else(|| self.buffers[target].mark('"'))
                    .unwrap_or_default()
                    .line;
                let first_nonblank =
                    self.bool_option("startofline") || (remembered.is_none() && shown.is_some());
                let effects = self.enter_buffer_discarding(target, silence, force)?;
                if first_nonblank {
                    self.first_non_blank(line.min(self.buffer().line_count() - 1));
                }
                return Ok(effects);
            }
            if self.fileignorecase() {
                path = file.path.clone();
            }
        }
        let effects = self.start_load(path, true, None);
        let pending = self.pending_load.as_mut().expect("edit load");
        pending.edit_from_first_line = edit_from_first_line;
        pending.departure = BufferDeparture::Switch {
            discard_changes: force,
        };
        pending.silence = silence;
        if silence != ExSilence::Inherit {
            self.clear_message();
        }
        Ok(effects)
    }

    pub(super) fn remember_refused_edit_target(&mut self, path: Option<&std::path::Path>) {
        if let Some(path) = path {
            let target = self.name_buffer(path.to_path_buf());
            let window = &mut self.windows[self.active_window];
            if target != window.buffer {
                window.alternate = Some(target);
            }
        }
    }

    pub fn execute_empty_file(&mut self, force: bool) -> Result<Vec<Effect>, String> {
        self.execute_empty_file_with_silence(force, ExSilence::Inherit)
    }

    pub fn execute_empty_file_with_silence(
        &mut self,
        force: bool,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.empty_file_with_departure(
            BufferDeparture::Switch {
                discard_changes: force,
            },
            silence,
        )
    }

    pub(super) fn empty_file_with_departure(
        &mut self,
        departure: BufferDeparture,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some()
            || self.pending_save.is_some()
            || self.pending_shell.is_some()
            || self.pending_readonly.is_some()
        {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        let original = self.windows[self.active_window].buffer;
        let force = match departure {
            BufferDeparture::Delete { .. } => {
                // Only the empty unnamed buffer left in the last view can be reused.
                self.close_other_buffer_windows(original);
                true
            }
            BufferDeparture::Switch { discard_changes } => discard_changes,
        };
        let shared = self.current_buffer_is_shared();
        let keep_original = shared || self.keep_hidden_buffers();
        let modified = self.is_modified();
        if !force && !keep_original && modified {
            if self.autowrite_all() {
                return self.begin_autowrite(crate::saving::AfterAutoWrite::EmptyBuffer(silence));
            }
            return Err(self.unsaved_file_change_error());
        }
        self.disarm_startup_argument();
        let reuse = !shared
            && !modified
            && !self.buffer_names.contains_key(&original)
            && self.buffer().is_empty_buffer();
        let target = if reuse {
            self.buffers[original] = Buffer::default();
            self.syntax_highlights.remove(&original);
            self.reset_journal(original);
            self.saved_versions.remove(&original);
            self.saved_file_options.remove(&original);
            original
        } else {
            self.remember_buffer_position(self.active_window, original);
            self.new_buffer(String::new())
        };
        self.set_buffer_readonly(target, false);
        self.buffers[target].set_mark('"', Pos::default());
        self.ensure_window_options(self.active_window, target);
        let window = &mut self.windows[self.active_window];
        if !reuse {
            window.alternate = Some(original);
        }
        window.buffer = target;
        window.cursor = Pos::default();
        window.ex_line_context = None;
        window.topline = 0;
        window.top_screen_row = 0;
        window.desired_column = None;
        window.context_marks = [Some(Pos::default()), Some(Pos::default())];
        if !reuse {
            self.finish_buffer_departure(original, departure);
        }
        use std::os::unix::ffi::OsStrExt;
        let Some(crate::OptionValue::Str(name)) = self.global_option("fileencoding") else {
            unreachable!("encoding type")
        };
        let name = name.clone();
        let format = self.new_file_format();
        let options = FileOptions {
            format,
            encoding: if name.is_empty() {
                rv_core::Encoding::Utf8
            } else {
                rv_core::Encoding::from_name(&rv_core::ByteText::from_bytes(name.as_bytes()))
            },
            ..Default::default()
        };
        self.set_file_options_for(target, options);
        let values = self
            .buffer_options
            .get_mut(&target)
            .expect("buffer options");
        values.insert("fileencoding", crate::OptionValue::Str(name));
        values.insert("fileformat", crate::OptionValue::Str(format.name().into()));
        values.insert("endofline", crate::OptionValue::Bool(true));
        self.record_saved_file_options(target);
        self.mode = Mode::Normal;
        self.insert_recording = None;
        self.pending_change = None;
        self.message = None;
        Ok(Vec::new())
    }
    pub fn wrapped_file_read_scroll(&self) -> usize {
        self.wrapped_file_read_scroll
    }
    pub(super) fn mark_wrapped_file_read(&mut self, scroll: usize) {
        if let Some(pending) = self.pending_load.as_mut()
            && pending.edit
            && pending.after.is_none()
            && pending.silence == ExSilence::Inherit
        {
            pending.edit_scroll = scroll;
        }
        if self
            .pending_load
            .as_ref()
            .is_some_and(|pending| pending.after.is_some())
            || self.readonly_file_read_pending()
            || self.silent_edit_is_pending()
        {
            self.wrapped_file_read_scroll = scroll;
        }
    }
    pub(super) fn read_command(
        &mut self,
        path: Option<PathBuf>,
        after: usize,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.ensure_modifiable()?;
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        if after > self.buffer().line_count() {
            return Err("行番号が範囲外です".into());
        }
        let silence = silence.with_parent(self.ex_silence());
        if let Some(request) = self.readonly_warning_with_silence(silence) {
            if self.script_ex_active && self.has_unloaded_startup_argument() {
                self.startup_readonly_warning = Some(StartupReadonlyWarning::BeforeRead);
            }
            self.suspend_readonly(
                request,
                crate::readonly_warning::ReadonlyIntent::ReadFile {
                    path,
                    after,
                    options: crate::FileIoOptions::default(),
                },
                true,
            );
            return Ok(vec![Effect::WarnReadonly { request }]);
        }
        let cursor = self.windows[self.active_window].cursor;
        let read_undo =
            if self.has_unloaded_startup_argument() {
                Some(self.with_context_marks(|buffer| {
                    buffer.prepare_line_undo(after..after, None, cursor)
                }))
            } else {
                self.with_context_marks(|buffer| buffer.save_undo_lines(after, 0, cursor));
                None
            };
        let read_current_file = path.is_none();
        let unnamed = self.ex_filename('%').is_none();
        if self.cpoptions_contains(b'a')
            && let Some(path) = path.as_ref()
        {
            let alternate = if self.startup_read_argument_name() == Some(path.as_path()) {
                self.windows[self.active_window].buffer
            } else {
                self.name_buffer(path.clone())
            };
            self.windows[self.active_window].alternate = Some(alternate);
        }
        let Some(path) = path.or_else(|| self.ex_filename('%').map(std::path::Path::to_path_buf))
        else {
            self.report_text_cursor_message(READ_WITHOUT_FILENAME.into());
            return Err(READ_WITHOUT_FILENAME.into());
        };
        if unnamed && self.cpoptions_contains(b'f') {
            let buffer = self.windows[self.active_window].buffer;
            self.adopt_file_name(buffer, path.clone());
        }
        let background = self
            .completed_command_line_echo()
            .map(|echo| echo.physical_text());
        let effects = self.start_load(path, true, Some(after));
        let pending = self.pending_load.as_mut().expect("read load");
        pending.read_undo = read_undo;
        pending.read_current_file = read_current_file;
        pending.silence = silence;
        pending.read_command_background = background;
        if silence != ExSilence::Inherit {
            self.message = None;
        }
        Ok(effects)
    }
    pub(super) fn mark_read_warning(&mut self, request: RequestId) {
        if let Some(pending) = self
            .pending_load
            .as_mut()
            .filter(|pending| pending.request == request)
        {
            pending.read_warning = true;
        }
    }

    pub(super) fn retain_silent_read_messages(&mut self, messages: &[crate::MessageLine]) -> bool {
        let Some(load) = self.pending_load.as_ref() else {
            return false;
        };
        if load.silence == ExSilence::Inherit {
            return false;
        }
        let background = crate::history_output::HistoryBackground::capture(self);
        self.pending_load.as_mut().unwrap().read_prior_output =
            Some(crate::ex::FileContinuationOutput {
                lines: messages.to_vec(),
                background,
                retain_previous_message: true,
                scroll: None,
            });
        true
    }
    pub(super) fn inherit_read_output_background(
        &mut self,
        background: crate::history_output::HistoryBackground,
    ) {
        if let Some(pending) = self.pending_load.as_mut()
            && pending.after.is_some()
            && self
                .pending_ex
                .as_ref()
                .is_some_and(|ex| ex.request == pending.request)
        {
            if let Some(output) = pending.read_prior_output.as_mut() {
                output.background = background;
            } else {
                pending.read_output_background = Some(background);
            }
        }
    }
    fn finish_read(
        &mut self,
        mut pending: PendingLoad,
        after: usize,
        result: Result<Loaded, IoError>,
        empty_buffer: Option<bool>,
        diagnostic: Option<String>,
    ) -> Vec<Effect> {
        let mac = self.file_options().format == rv_core::FileFormat::Mac;
        let open_error = || {
            let mut bytes = b"E484: Can't open file ".to_vec();
            bytes.extend_from_slice(pending.path.as_os_str().as_encoded_bytes());
            crate::format_native_message(&bytes, mac)
        };
        let result = match result {
            Ok(loaded) if loaded.meta.is_some() => Ok(loaded),
            Ok(_) => {
                if pending.read_undo.is_some() {
                    self.startup_read_missing = Some(pending.path.clone());
                }
                Err(open_error())
            }
            Err(_) if pending.silence != ExSilence::Inherit => Err(open_error()),
            Err(error) => Err(crate::MessageLine::from(error.0)),
        };
        if pending.read_undo.is_some()
            && result
                .as_ref()
                .is_ok_and(|loaded| !empty_buffer.unwrap_or_else(|| loaded.is_empty_file()))
            && self
                .startup_argument
                .as_ref()
                .is_some_and(|(buffer, _)| *buffer == pending.buffer)
        {
            return self.defer_startup_read(
                pending,
                result.expect("successful read"),
                empty_buffer,
            );
        }
        self.deferred_read_report = None;
        let suppress_error = pending.silence == ExSilence::MessagesAndErrors;
        let succeeded = result.is_ok() || suppress_error;
        let mut prior_output = pending.read_prior_output.take();
        let has_tail = self
            .pending_ex
            .as_ref()
            .is_some_and(|ex| ex.request == pending.request && !ex.command.is_empty())
            || self.input.has_ex_continuation();
        let retain_prior = has_tail || result.is_err();
        let mut continuation_report = None;
        match result {
            Err(_) if suppress_error => {
                self.message = None;
            }
            Err(error) => {
                let show_prefix = pending.silence == ExSilence::Inherit && pending.interactive_read;
                let prefix = diagnostic.as_ref().filter(|_| show_prefix).map(|message| {
                    let report = self.file_report(&pending.path, message);
                    crate::format_native_message(&report.to_bytes(), mac)
                });
                self.report_text_cursor_message_lines(vec![error.clone()]);
                if let Some(mut prior) = prior_output.take() {
                    prior.lines.extend(prefix);
                    prior.lines.push(error);
                    self.show_message_output_lines(prior.lines);
                    let metrics = prior.background.text_metrics(self);
                    if let Some(output) = self.history_output.as_mut() {
                        output.use_pre_read_background(prior.background, metrics);
                        output.command_line_scroll = self.wrapped_file_read_scroll;
                    }
                } else if !self.show_silent_global_error(error.text()) {
                    if pending.silence != ExSilence::Inherit && self.wrapped_file_read_scroll > 0 {
                        self.show_message_output_lines(vec![error]);
                        if let Some(background) = self.input.edit_continuation_background() {
                            self.use_ex_line_edit_background(background);
                        }
                        if let Some(output) = self.history_output.as_mut() {
                            output.command_line_scroll = self.wrapped_file_read_scroll;
                        }
                    } else if show_prefix
                        && let Some(prefix) = prefix.or_else(|| {
                            pending
                                .read_warning
                                .then(|| crate::READONLY_WARNING.to_owned().into())
                        })
                    {
                        let text = error.text().to_owned();
                        self.show_message_output_lines(vec![prefix, error]);
                        self.message = Some(text);
                    } else {
                        self.show_silent_normal_error();
                    }
                }
            }
            Ok(loaded) => {
                if pending.read_edit {
                    self.set_file_options_for(pending.buffer, loaded.options.clone());
                    self.sync_file_option_values(pending.buffer);
                    self.record_saved_file_options(pending.buffer);
                }
                let count = if empty_buffer.unwrap_or_else(|| loaded.is_empty_file()) {
                    0
                } else {
                    loaded.text.split_count('\n')
                };
                if pending.silence != ExSilence::Inherit
                    && !has_tail
                    && count > 0
                    && after < self.buffers[pending.buffer].line_count()
                {
                    self.clear_completed_command_line_echo();
                }
                let startup = pending.read_undo.is_some() || pending.startup_read_done.is_some();
                let wrapped_readonly_background = (pending.read_warning
                    && self.wrapped_file_read_scroll > 0
                    && self.global.is_none()
                    && self.readonly_read_report.is_none())
                .then(|| crate::history_output::HistoryBackground::capture(self));
                let ordinary = after == self.buffers[pending.buffer].line_count()
                    && !self.global_read_report_active()
                    && self.readonly_read_report.is_none()
                    && self.wrapped_file_read_scroll == 0;
                let command_scroll = self.wrapped_file_read_scroll;
                let wrapped = command_scroll > 0;
                let (file_report, deferred, page_report, read_report) = if pending.silence
                    == ExSilence::Inherit
                {
                    let report_path = if startup && pending.read_current_file {
                        self.startup_file_report_name
                            .as_deref()
                            .unwrap_or(&pending.path)
                    } else {
                        &pending.path
                    };
                    let report = {
                        let flags = self.file_report_flags(
                            loaded.options.format,
                            !loaded.is_empty_file() && !loaded.options.endofline,
                            self.readonly(),
                        );
                        let report = self.file_report(
                            report_path,
                            &self.file_report_details(
                                flags,
                                count
                                    + pending
                                        .startup_read_done
                                        .as_ref()
                                        .map_or(0, |done| done.additional_lines),
                                loaded.meta.as_ref().map_or(0, |meta| meta.len),
                            ),
                        );
                        if pending
                            .startup_read_done
                            .as_ref()
                            .is_some_and(|done| done.retain_read_name)
                        {
                            let mut prefix = self.file_report(report_path, "");
                            prefix.push_text(&report);
                            prefix
                        } else {
                            report
                        }
                    };
                    self.record_range_read_report(
                        pending.request,
                        &self.file_report_text(report_path),
                        &report,
                    );
                    let collected =
                        self.global_read_report_active() || self.readonly_read_report.is_some();
                    let read_report = (collected || wrapped).then(|| report.clone());
                    if !startup
                        && !collected
                        && (!wrapped || !pending.read_warning)
                        && self.history_output.is_none()
                        && self.range_confirmation_io != Some(pending.request)
                        && self.pending_ex.as_ref().is_some_and(|ex| {
                            ex.request == pending.request && !ex.command.is_empty()
                        })
                    {
                        continuation_report = Some(crate::ex::FileContinuationOutput {
                            lines: vec![self.file_message_line(&report)],
                            background: pending.read_output_background.take().unwrap_or_else(
                                || crate::history_output::HistoryBackground::capture(self),
                            ),
                            retain_previous_message: false,
                            scroll: None,
                        });
                    }
                    let page = self
                        .pending_ex
                        .as_ref()
                        .filter(|ex| {
                            ex.request == pending.request
                                && ex.read_after_output
                                && !startup
                                && read_report.is_none()
                                && self.range_confirmation_io != Some(pending.request)
                        })
                        .map(|ex| !ex.command.is_empty());
                    let page_report = page.map(|resume| (self.file_message_line(&report), resume));
                    let mut deferred =
                        (wrapped && continuation_report.is_some()).then(|| report.clone());
                    let sourced_read = self.script_ex_active
                        && !self.input_silent
                        && !collected
                        && self.global.is_none()
                        && self.range_confirmation_io != Some(pending.request);
                    let file_report =
                        if startup || (ordinary || sourced_read) && page_report.is_none() {
                            Some(report)
                        } else {
                            if pending.interactive_read
                                && !pending.read_warning
                                && !pending.read_edit
                                && !self.script_ex_active
                                && self.global.is_none()
                                && self.history_output.is_none()
                                && read_report.is_none()
                                && page_report.is_none()
                                && self.range_confirmation_io != Some(pending.request)
                            {
                                deferred = Some(report);
                            }
                            None
                        };
                    (file_report, deferred, page_report, read_report)
                } else {
                    (None, None, None, None)
                };
                let mut report_background = file_report
                    .as_ref()
                    .or(read_report
                        .as_ref()
                        .filter(|_| wrapped && !pending.read_warning))
                    .filter(|report| self.file_message_needs_confirmation(report))
                    .map(|_| crate::history_output::HistoryBackground::capture(self));
                self.prepare_global_file_read();
                let before = self.windows[pending.window].cursor;
                self.record_read_eol(
                    pending.buffer,
                    (count > 0 && !loaded.options.endofline).then_some(after + count),
                );
                if count > 0 && pending.startup_read_done.is_none() {
                    let buffer = &self.buffers[pending.buffer];
                    let (at, text) = if after == buffer.line_count() {
                        let mut text = ByteText::from("\n");
                        text.push_text(&loaded.text);
                        (buffer.len_bytes(), text)
                    } else {
                        (
                            buffer
                                .pos_to_byte(Pos {
                                    line: after,
                                    byte: 0,
                                })
                                .unwrap(),
                            {
                                let mut text = loaded.text;
                                text.push('\n');
                                text
                            },
                        )
                    };
                    self.with_context_marks(|buffer| {
                        buffer.apply(Transaction {
                            edits: vec![Edit {
                                range: at..at,
                                text,
                            }],
                            mark_policy: MarkPolicy::Linewise {
                                at: after,
                                deleted: 0,
                                inserted: count,
                            },
                            undo_save: UndoSave::Continue,
                            cursor_before: before,
                            cursor_after: Pos {
                                line: after,
                                byte: 0,
                            },
                        })
                    });
                }
                if count > 0 {
                    self.buffers[pending.buffer].set_change_mark(Pos {
                        line: after,
                        byte: 0,
                    });
                }
                self.buffers[pending.buffer].clear_operation_marks();
                self.buffers[pending.buffer].set_operation_marks(
                    Pos {
                        line: after,
                        byte: 0,
                    },
                    Pos {
                        line: (after
                            + count
                            + pending
                                .startup_read_done
                                .as_ref()
                                .map_or(0, |done| done.additional_lines))
                        .saturating_sub(1),
                        byte: 0,
                    },
                );
                if after + count == 0 {
                    self.buffers[pending.buffer].clear_operation_marks();
                    self.buffers[pending.buffer].set_mark('[', Pos::default());
                }
                let row = after.min(self.buffer().line_count() - 1);
                let cursor = crate::motion::destination(
                    self.buffer(),
                    Pos { line: row, byte: 0 },
                    '^',
                    None,
                    1,
                )
                .unwrap()
                .0;
                self.set_cursor(cursor);
                self.message = pending
                    .startup_read_done
                    .as_ref()
                    .and_then(|done| done.warning.clone());
                if self.message.is_none()
                    && let Some(report) = file_report
                {
                    let echo = self.read_command_echo(&pending);
                    self.show_file_read_report_with_echo(report, echo, command_scroll);
                    if let Some(output) = self.history_output.as_mut()
                        && let Some(background) = report_background.take()
                    {
                        output.use_background(background);
                    }
                }
                if let Some(message) = deferred {
                    let window = &self.windows[pending.window];
                    self.deferred_read_report = Some(DeferredReadReport {
                        inserted: after..after + count,
                        viewport: (window.topline(), window.top_screen_row()),
                        command_scroll,
                        buffer: pending.buffer,
                        version: self.buffers[pending.buffer].version(),
                        message,
                        echo: self.read_command_echo(&pending),
                    });
                }
                if let Some((line, resume)) = page_report {
                    self.replace_last_page_message(line, resume);
                }
                if let Some(report) = read_report {
                    self.record_global_file_read_complete(pending.buffer);
                    if self.readonly_read_report.is_some() {
                        let line = if pending.read_warning {
                            self.readonly_read_report_line(&pending.path, &report)
                        } else {
                            self.file_message_line(&report)
                        };
                        self.readonly_read_report.as_mut().unwrap().complete = true;
                        self.readonly_history_lines = Some(vec![line].into());
                    } else if self.wrapped_file_read_scroll > 0 && self.global.is_none() {
                        if let Some(background) = wrapped_readonly_background {
                            let line = self.readonly_read_report_line(&pending.path, &report);
                            self.show_message_output_lines(vec![line]);
                            let output = self.history_output.as_mut().unwrap();
                            output.use_background(background);
                            output.reuse_read_screen = true;
                            output.command_line_scroll = self.wrapped_file_read_scroll;
                        } else {
                            self.show_wrapped_file_report(&report, command_scroll);
                            if let Some(output) = self.history_output.as_mut()
                                && let Some(background) = report_background.take()
                            {
                                output.use_background(background);
                            }
                        }
                    } else {
                        self.record_global_file_read_message(
                            &self.file_report_text(&pending.path),
                            report,
                            pending.read_warning,
                        );
                    }
                }
            }
        }
        if succeeded
            && retain_prior
            && let Some(prior) = prior_output
        {
            self.report_text_cursor_message_lines(prior.lines.clone());
            continuation_report = Some(prior);
        }
        if self
            .pending_ex
            .as_ref()
            .is_some_and(|ex| ex.request == pending.request)
        {
            if let Some(report) = continuation_report.as_mut()
                && self.edit_file_report_visible()
                && let (Some(bytes), Some(display)) =
                    (self.message_bytes(), self.presentation_message())
            {
                report.lines = vec![crate::MessageLine::new(bytes.to_vec(), display.to_owned())];
            }
            self.finish_ex_io_with_output(
                pending.request,
                succeeded,
                Vec::new(),
                continuation_report,
            )
        } else {
            if !succeeded {
                self.flush_generated_input();
            }
            self.drain_input()
        }
    }
    pub fn open_file(&mut self, path: PathBuf) -> Vec<Effect> {
        self.start_load(path, false, None)
    }
    pub fn open_startup_file(&mut self, path: PathBuf, meta: Option<FileMeta>) -> Vec<Effect> {
        let buffer = self.windows[self.active_window].buffer;
        if self.buffer_names.contains_key(&buffer) {
            return Vec::new();
        }
        if self.buffers[buffer].version() != 0 {
            self.buffer_names.insert(buffer, path.clone());
            self.files.insert(
                buffer,
                BufferFile {
                    recovery: None,
                    path,
                    options: self.file_options_for(buffer),
                    meta,
                    roundtrip_warning: false,
                },
            );
            self.unloaded_file_options.remove(&buffer);
            return Vec::new();
        }
        let effects = self.open_file(path);
        self.pending_load.as_mut().expect("startup load").startup = true;
        effects
    }
    pub(super) fn start_load(
        &mut self,
        path: PathBuf,
        edit: bool,
        after: Option<usize>,
    ) -> Vec<Effect> {
        if edit && after.is_none() {
            self.disarm_startup_argument();
        }
        if after.is_some() {
            self.no_eol_lines
                .remove(&self.windows[self.active_window].buffer);
        }
        self.pending_clipboard = None;
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        let interactive_read =
            self.current_input.is_some() && !self.input_silent && !self.script_ex_active;
        let edit_command_end = if edit && interactive_read {
            self.completed_command_line_echo()
                .and_then(|echo| echo.cells.last())
                .map(|cell| (cell.column, cell.text.clone()))
        } else {
            None
        };
        let buffer = self.windows[self.active_window].buffer;
        let other_destination = if after.is_none() {
            self.find_named_buffer(&path)
                .filter(|&id| id != buffer)
                .map(|id| (id, LoadRevision::capture(self, id)))
        } else {
            None
        };
        self.pending_load = Some(PendingLoad {
            stat_reload: false,
            source_revision: LoadRevision::capture(self, buffer),
            other_destination,
            request,
            buffer,
            window: self.active_window,
            path: path.clone(),
            edit,
            edit_from_first_line: false,
            departure: BufferDeparture::Switch {
                discard_changes: false,
            },
            split_file: false,
            record_departure: true,
            buffer_switch: None,
            argument_index: None,
            jump_position: None,
            edit_scroll: 0,
            edit_echo: if edit && after.is_none() && self.short_message(b'F') {
                self.completed_command_line_echo().cloned()
            } else {
                None
            },
            edit_command_end,
            startup: false,
            after,
            read_edit: false,
            read_current_file: false,
            read_warning: false,
            silence: ExSilence::Inherit,
            read_prior_output: None,
            interactive_read,
            read_command_background: None,
            read_output_background: None,
            binary_override: None,
            effective_binary: false,
            startup_substitute: None,
            startup_put: None,
            startup_insert: None,
            startup_read: None,
            read_undo: None,
            startup_read_done: None,
        });
        self.message = Some("読み込み中".into());
        let options = self.configure_file_read(request, crate::FileIoOptions::default());
        if options == crate::FileIoOptions::default() {
            vec![Effect::LoadFile { request, path }]
        } else {
            vec![Effect::LoadFileConfigured {
                request,
                path,
                options,
            }]
        }
    }
    pub(super) fn finish_startup_read_skipped(
        &mut self,
        request: RequestId,
        diagnostic: String,
    ) -> Vec<Effect> {
        if !self.is_startup_argument_load(request) {
            return Vec::new();
        }
        let loaded = Loaded {
            text: String::new().into(),
            options: self.file_options(),
            readonly: self.readonly(),
            recovery: None,
            roundtrip_warning: false,
            meta: None,
        };
        self.finish_load(request, Ok(loaded), Some(true), Some(diagnostic), false)
    }
    pub(super) fn finish_load(
        &mut self,
        request: RequestId,
        result: Result<Loaded, IoError>,
        empty_buffer: Option<bool>,
        diagnostic: Option<String>,
        read_report: bool,
    ) -> Vec<Effect> {
        if !self.is_pending_load(request) {
            return Vec::new();
        }
        let mut pending = self.pending_load.take().expect("matching load request");
        if !pending.stat_reload {
            // A foreground load can be followed by Ex commands that act on
            // the current buffer. Cancel the whole operation if its view changed.
            let error = if !pending.is_at_active_view(self) {
                Some("読み込み先のウィンドウが変わったため、読み込みを中止しました".into())
            } else if !pending.source_revision.matches(self, pending.buffer)
                || !pending.destination_is_current(self)
            {
                Some("読み込み中にバッファが変更されたため、読み込みを中止しました".into())
            } else if let BufferDeparture::Delete { force } = pending.departure {
                self.check_buffer_delete(pending.buffer, force).err()
            } else {
                None
            };
            if let Some(error) = error {
                self.message = (pending.silence != ExSilence::MessagesAndErrors).then_some(error);
                self.flush_generated_input();
                self.settle_quickfix_jump();
                if self
                    .pending_ex
                    .as_ref()
                    .is_some_and(|ex| ex.request == request)
                {
                    return self.finish_ex_io(request, false, Vec::new());
                }
                return self.drain_input();
            }
            return self.finish_load_at_active_view(
                pending,
                result,
                empty_buffer,
                diagnostic,
                read_report,
            );
        }
        let Some(window) = self
            .reload_window(pending.buffer, pending.window)
            .filter(|_| {
                pending.source_revision.matches(self, pending.buffer)
                    && pending.destination_is_current(self)
            })
        else {
            self.forget_file_observation(pending.buffer);
            self.clear_message();
            return self.drain_input();
        };
        pending.window = window;
        let tab = self.window_tab(window).expect("window tab");
        let previous = (self.active_tab, self.active_window);
        (self.active_tab, self.active_window) = (tab, window);
        let mut effects =
            self.finish_load_at_active_view(pending, result, empty_buffer, diagnostic, read_report);
        (self.active_tab, self.active_window) = previous;
        effects.extend(self.drain_input());
        effects
    }

    fn finish_load_at_active_view(
        &mut self,
        mut pending: PendingLoad,
        result: Result<Loaded, IoError>,
        empty_buffer: Option<bool>,
        diagnostic: Option<String>,
        read_report: bool,
    ) -> Vec<Effect> {
        let request = pending.request;
        if let Some(after) = pending.after {
            return self.finish_read(
                pending,
                after,
                result,
                empty_buffer,
                if read_report { diagnostic } else { None },
            );
        }
        if let Some(read) = pending.startup_read.take() {
            return self.finish_startup_read(pending, *read, result, empty_buffer);
        }
        if let Some(task) = pending.startup_substitute.take() {
            return self.finish_startup_substitute(pending, task, result);
        }
        let mut succeeded = result.is_ok();
        let quiet_edit = pending.edit && pending.silence != ExSilence::Inherit;
        let mut prior = if quiet_edit {
            self.take_file_transition_output(request, succeeded)
        } else {
            None
        };
        match result {
            Ok(loaded) => {
                let mut read_progress = None;
                let edit_report = if (pending.edit || pending.startup) && !quiet_edit {
                    let report_path = if pending.startup {
                        self.startup_file_report_name
                            .as_ref()
                            .unwrap_or(&pending.path)
                    } else {
                        &pending.path
                    };
                    if let Some(message) = diagnostic {
                        Some(self.file_report(report_path, &message))
                    } else {
                        let report = self.loaded_file_report(report_path, &loaded);
                        if report.is_some() && loaded.meta.is_some() && pending.edit_scroll == 0 {
                            let name = self.file_report(report_path, "");
                            let name = self.file_message_text_for_rows(&name, 1);
                            let display = crate::format_native_message(&name.to_bytes(), false);
                            read_progress = Some(display.display().to_owned());
                        }
                        report
                    }
                } else {
                    None
                };
                if let Some(put) = pending.startup_put.take() {
                    return self.finish_startup_put(pending, put, loaded, edit_report);
                }
                if let Some(insert) = pending.startup_insert.take() {
                    return self.finish_startup_insert(pending, insert, loaded, edit_report);
                }
                let modelines = self.file_modelines(&loaded.text);
                let original = pending.buffer;
                let known = pending
                    .buffer_switch
                    .or_else(|| self.find_named_buffer(&pending.path));
                let switched_cursor = pending
                    .buffer_switch
                    .and_then(|target| self.buffer_switch_position(pending.window, target));
                let target = if let Some(id) = known {
                    if !self.files.contains_key(&id) && self.buffers[id].version() == 0 {
                        self.buffer_options
                            .insert(id, self.options.scope_values(crate::OptionScope::Buffer));
                    }
                    id
                } else if !pending.split_file
                    && !self.buffer_names.contains_key(&original)
                    && self.buffers[original].len_bytes() == 0
                    && self.buffers[original].state_version() == 0
                {
                    if pending.edit {
                        self.buffer_options.insert(
                            original,
                            self.options.scope_values(crate::OptionScope::Buffer),
                        );
                        self.windows[pending.window].options.remove(&original);
                    }
                    original
                } else {
                    self.new_buffer(String::new())
                };
                let initial_line = self.initial_buffer_lines.remove(&target);
                let empty = empty_buffer.unwrap_or_else(|| {
                    loaded.text.is_empty() && (!loaded.options.endofline || loaded.is_empty_file())
                });
                let old_cursor = self.windows[pending.window].cursor;
                self.record_read_eol(
                    target,
                    (!empty && !loaded.options.endofline).then_some(loaded.text.split_count('\n')),
                );
                let reload = pending.edit
                    && known.is_some()
                    && (self.files.contains_key(&target) || self.buffers[target].version() != 0);
                let inactive_cursors: Vec<_> = self
                    .windows
                    .iter()
                    .filter(|(id, pane)| *id != pending.window && pane.buffer == target)
                    .map(|(id, pane)| {
                        (
                            id,
                            rv_core::NativePos {
                                line: pane.cursor.line,
                                column: self.buffers[target]
                                    .native_byte_column(pane.cursor)
                                    .expect("inactive cursor"),
                            },
                        )
                    })
                    .collect();
                let cursor = if reload && target == original {
                    self.buffers[target].set_mark('"', old_cursor);
                    old_cursor
                } else if reload {
                    self.buffers[target].mark('"').unwrap_or_default()
                } else {
                    Pos::default()
                };
                if reload {
                    let before = if target == original {
                        reload_undo_cursor(&self.buffers[target], &loaded.text, old_cursor)
                    } else {
                        cursor
                    };
                    self.buffers[target].close_undo_group();
                    let length = self.buffers[target].len_bytes();
                    let tx = Transaction {
                        edits: vec![Edit {
                            range: 0..length,
                            text: loaded.text,
                        }],
                        mark_policy: MarkPolicy::Reload { empty },
                        undo_save: if target == original {
                            UndoSave::Save
                        } else {
                            UndoSave::Reset
                        },
                        cursor_before: before,
                        cursor_after: cursor,
                    };
                    if target == original {
                        let context = &mut self.windows[pending.window].context_marks;
                        self.buffers[target].with_context_marks(context, |buffer| buffer.apply(tx));
                    } else {
                        self.buffers[target].apply(tx);
                    }
                    self.buffers[target].close_undo_group();
                    self.buffers[target].clear_operation_marks();
                    if !empty || loaded.meta.is_some() {
                        self.buffers[target].set_mark('[', Pos::default());
                    }
                    if !empty {
                        let last = self.buffers[target].line_count() - 1;
                        self.buffers[target].set_mark(
                            ']',
                            Pos {
                                line: last,
                                byte: 0,
                            },
                        );
                    }
                } else {
                    self.buffers[target] = Buffer::with_empty_buffer(loaded.text, empty);
                    if pending.edit && loaded.meta.is_none() && empty {
                        self.buffers[target].set_mark('"', Pos::default());
                    } else {
                        crate::visual::initialize_marks(&mut self.buffers[target]);
                    }
                }
                if target != original
                    || (pending.edit && !self.buffer_names.contains_key(&original))
                {
                    if pending.edit && pending.record_departure && pending.jump_position.is_none() {
                        self.record_window_jump(pending.window);
                    }
                    self.remember_buffer_position(pending.window, original);
                    self.windows[pending.window].alternate = Some(original);
                }
                self.ensure_window_options(pending.window, target);
                self.set_buffer_binary(
                    target,
                    pending.effective_binary,
                    pending.binary_override.is_some(),
                );
                self.set_buffer_readonly(target, loaded.readonly);
                self.windows[pending.window].buffer = target;
                self.note_buffer_used(target);
                if target != original && pending.edit && !pending.split_file {
                    self.finish_buffer_departure(original, pending.departure);
                }
                self.buffer_names
                    .entry(target)
                    .or_insert_with(|| pending.path.clone());
                self.saved_versions
                    .insert(target, self.buffers[target].state_version());
                self.files.insert(
                    target,
                    BufferFile {
                        path: pending.path,
                        recovery: loaded.recovery.clone(),
                        options: loaded.options,
                        meta: loaded.meta,
                        roundtrip_warning: loaded.roundtrip_warning,
                    },
                );
                self.unloaded_file_options.remove(&target);
                self.sync_file_option_values(target);
                self.record_saved_file_options(target);
                self.initialize_recovery_modified(target);
                self.syntax_highlights.remove(&target);
                self.reset_journal(target);
                let cursor = if let Some(jump) = pending.jump_position {
                    jump.resolve(&self.buffers[target])
                } else if let Some(cursor) = switched_cursor {
                    self.buffers[target].editing_floor_pos(cursor)
                } else if pending.edit {
                    let row = if self.has_edit_command_after_load(request) {
                        0
                    } else if let Some(line) = initial_line {
                        line
                    } else if pending.edit_from_first_line {
                        0
                    } else {
                        cursor.line
                    }
                    .min(self.buffers[target].line_count() - 1);
                    crate::motion::destination(
                        &self.buffers[target],
                        Pos { line: row, byte: 0 },
                        '^',
                        None,
                        1,
                    )
                    .unwrap()
                    .0
                } else if pending.startup {
                    crate::motion::destination(&self.buffers[target], Pos::default(), '^', None, 1)
                        .unwrap()
                        .0
                } else {
                    Pos::default()
                };
                let context =
                    crate::motion::destination(&self.buffers[target], Pos::default(), '^', None, 1)
                        .unwrap()
                        .0;
                let buffer = &self.buffers[target];
                let last = buffer.line_count() - 1;
                for (id, mut position) in inactive_cursors {
                    let window = &mut self.windows[id];
                    position.line = position.line.min(last);
                    window.cursor = buffer.native_mark_position(position);
                    if window.topline > last {
                        window.topline = last;
                        window.top_screen_row = 0;
                    }
                    window.ex_line_context = None;
                }
                let window = &mut self.windows[pending.window];
                window.cursor = cursor;
                if let Some(index) = pending.argument_index {
                    window.argument_index = index;
                }
                window.ex_line_context = None;
                window.context_marks = [
                    Some(if pending.edit {
                        Pos::default()
                    } else {
                        context
                    }),
                    Some(Pos::default()),
                ];
                window.topline = 0;
                window.top_screen_row = 0;
                window.desired_column = None;
                self.mode = Mode::Normal;
                self.insert_recording = None;
                self.insert_count = 1;
                self.pending_change = None;
                self.parser.reset();
                self.record_register_pending = false;
                self.command_line = None;
                self.message = if loaded.recovery.is_some() {
                    Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
                } else {
                    loaded.roundtrip_warning.then(|| {
                        "文字コードの往復変換が一致しません。上書きには :w! が必要です".into()
                    })
                };
                if !self.apply_file_modelines(modelines) {
                    succeeded = self.keep_load_command_after_modeline_error(request);
                }
                self.report_script_hook(crate::ScriptEvent::BufRead);
                if self.startup_prints.is_some() {
                    self.startup_edit_snapshot = pending
                        .edit
                        .then(|| (target, request, self.buffers[target].snapshot()));
                }
                if self.message.is_none() {
                    if let Some(report) = edit_report {
                        let opening_confirmation =
                            pending.startup && self.file_message_needs_confirmation(&report);
                        self.show_file_read_report_with_echo(report, None, pending.edit_scroll);
                        if opening_confirmation && let Some(output) = self.history_output.as_mut() {
                            output.opening_file_report = true;
                        }
                        if self.edit_file_report_visible() && self.history_output.is_none() {
                            std::rc::Rc::make_mut(&mut self.ex_scrollback).file_read_report =
                                read_progress.map(|name| {
                                    crate::history_output::FileReadScrollback {
                                        request,
                                        name,
                                        command_end: pending.edit_command_end,
                                        startup: pending.startup,
                                    }
                                });
                        }
                    } else if !quiet_edit && let Some(echo) = pending.edit_echo {
                        self.command_line_echo = Some(echo);
                    }
                }
            }
            Err(error) => {
                if pending.startup_insert.is_some() || pending.startup_put.is_some() {
                    self.buffer_names
                        .entry(pending.buffer)
                        .or_insert_with(|| pending.path.clone());
                    self.flush_generated_input();
                }
                if quiet_edit {
                    if pending.silence == ExSilence::MessagesAndErrors {
                        self.clear_message();
                        succeeded = true;
                    } else {
                        let mut lines = prior.take().map_or_else(Vec::new, |report| report.lines);
                        lines.push(error.0.into());
                        self.report_text_cursor_message_lines(lines);
                        self.activate_text_cursor_lines();
                    }
                } else {
                    self.message = Some(error.0);
                }
            }
        }
        if pending.edit
            && self
                .pending_ex
                .as_ref()
                .is_some_and(|ex| ex.request == request)
        {
            if let Some(report) = &prior {
                self.report_text_cursor_message_lines(report.lines.clone());
            }
            self.settle_quickfix_jump();
            self.finish_ex_io_with_output(request, succeeded, Vec::new(), prior)
        } else {
            if pending.edit && !succeeded {
                self.flush_generated_input();
            }
            if pending.stat_reload {
                Vec::new()
            } else {
                self.drain_input()
            }
        }
    }
}

// Vimのu_find_first_changed()は新しい本文の最終行を比較しない。
fn reload_undo_cursor(buffer: &Buffer, text: &ByteText, cursor: Pos) -> Pos {
    let lines: Vec<_> = text.split_ranges('\n').collect();
    let mut row = 0;
    while row + 1 < lines.len() && row < buffer.line_count() {
        let start = buffer.pos_to_byte(Pos { line: row, byte: 0 }).unwrap();
        let length = buffer.line_content(row).unwrap().len_bytes();
        if buffer.byte_text(start..start + length) != text.slice(lines[row].clone()) {
            return Pos { line: row, byte: 0 };
        }
        row += 1;
    }
    if lines.len() != buffer.line_count() {
        Pos { line: row, byte: 0 }
    } else {
        cursor
    }
}

#[cfg(test)]
mod first_load_tests {
    use super::*;
    #[test]
    fn a_named_but_unloaded_buffer_gets_initial_marks_on_its_first_load() {
        let mut editor = Editor::with_text("abc".into());
        let target = editor.name_buffer("B".into());
        let effects = editor
            .edit_command(Some("B".into()), true, ExSilence::Inherit)
            .unwrap();
        let Effect::LoadFile { request, .. } = effects[0] else {
            panic!("load")
        };
        editor.handle(crate::Event::FileLoaded {
            request,
            result: Ok(Loaded {
                readonly: false,
                text: "def".into(),
                options: FileOptions::default(),
                recovery: None,
                roundtrip_warning: false,
                meta: None,
            }),
        });
        assert_eq!(editor.buffers[target].mark('"'), Some(Pos::default()));
    }

    #[test]
    fn absolute_and_relative_edits_share_the_loaded_buffer() {
        fn complete(editor: &mut Editor, effects: Vec<Effect>) {
            let [Effect::LoadFile { request, .. }] = effects.as_slice() else {
                panic!("expected a file load, got {effects:?}");
            };
            editor.handle(Event::FileLoaded {
                request: *request,
                result: Ok(Loaded {
                    readonly: false,
                    text: "abc".into(),
                    options: FileOptions::default(),
                    recovery: None,
                    roundtrip_warning: false,
                    meta: None,
                }),
            });
        }
        for (first, reopened) in [
            ("dir/argument", "/workspace/dir/argument"),
            ("/workspace/dir/argument", "./dir/argument"),
        ] {
            let mut editor = Editor::default();
            editor.set_working_directory("/workspace".into());
            let opening = editor.open_startup_file(first.into(), None);
            complete(&mut editor, opening);
            let original = editor
                .window(editor.active_window_id())
                .unwrap()
                .buffer_id();
            editor
                .set_option("shiftwidth", crate::OptionValue::Int(4))
                .unwrap();
            editor
                .set_option("number", crate::OptionValue::Bool(true))
                .unwrap();
            let next = editor
                .edit_command(Some("other".into()), true, ExSilence::Inherit)
                .unwrap();
            complete(&mut editor, next);
            editor
                .set_option("shiftwidth", crate::OptionValue::Int(8))
                .unwrap();
            editor
                .set_option("number", crate::OptionValue::Bool(false))
                .unwrap();
            let next = editor
                .edit_command(Some(reopened.into()), true, ExSilence::Inherit)
                .unwrap();
            complete(&mut editor, next);
            let current = editor
                .window(editor.active_window_id())
                .unwrap()
                .buffer_id();
            assert_eq!(current, original);
            assert_eq!(editor.ex_filename('%').unwrap().to_str(), Some(first));
            assert_eq!(
                editor.option("shiftwidth"),
                Some(&crate::OptionValue::Int(4))
            );
            assert_eq!(
                editor.option("number"),
                Some(&crate::OptionValue::Bool(true))
            );
        }
    }
}
