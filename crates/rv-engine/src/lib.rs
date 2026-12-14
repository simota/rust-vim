//! I/Oを行わない同期編集エンジン。
mod file_io_options;
mod global_delete;
mod range_confirmation;
pub use file_io_options::{
    BadCharBehavior, Encoding, EncodingPrefix, FileFormat, FileFormats, FileIoOptions,
};
mod history_output;
mod history_report;
pub use history_output::{
    CompletionListContinuation, HistoryBackground, HistoryOutput, HistoryReplayChunk,
    HistoryRestore, HistoryScreenChange, more_advance, more_back, more_prompt,
};
mod command_history;
mod command_palette;
mod file_tree;
pub use command_palette::{CommandPalette, PaletteEntry};
pub use file_tree::{FileTree, TreeEntry};
mod command_line_completion;
mod command_line_echo;
pub use command_line_completion::{
    CommandCompletionMenu, CommandLineCompletion, FilenameCompletionContext,
    FilenameCompletionExpression, FilenameCompletionKind,
};
pub use command_line_echo::{CommandLineEcho, CommandLineEchoCell};
mod mapping;
pub use mapping::{
    MappingListing, MappingMode, MappingOptions, MappingScope, validate_mapping_lhs,
};
pub use rv_core::{ByteText, DiagnosticSeverity, Line, NativeCodepoint, is_composing};
mod cells;
pub use cells::{Ambiwidth, TextCells, TextMetrics, native_cursor_uncertain, native_unprintable};
use rv_core::{Buffer, Pos};
pub use rv_regex::HighlightMap;
mod block_put;
mod buffer_list;
pub use buffer_list::BufferStep;
mod visual;
pub use visual::VisualKind;
mod clipboard;
pub use clipboard::Clipboard;
pub use lsp::{DiagnosticSpan, diagnostic_at};
mod delete;
mod emacs_keys;
mod ex;
mod ex_batch;
pub use ex_batch::ExBatchKind;
mod ex_everyday;
pub use ex_everyday::{Alignment, SortNumber, SortOptions};
mod ex_global;
mod ex_normal;
pub use ex_global::GlobalOptions;
pub use ex_normal::ExSilence;
mod filename_characters;
mod message_line;
mod options;
mod window_layout;
pub use window_layout::{Layout, SplitDirection, Weight, WindowArea, WindowFocus, WindowReorder};
mod pastetoggle;
pub use filename_characters::{FilenameCharacters, IdentifierCharacters};
pub use message_line::{MessageHighlight, MessageLine, MessageStyle};
pub use pastetoggle::decode_pastetoggle;
mod native_message;
mod print_screen;
pub use native_message::{
    arabic_display, arabic_display_grapheme, format_highlighted_message, format_native_error,
    format_native_message, truncate_native_message,
};
pub mod quickfix;
mod shell;
pub use ex::{
    ExHandler, ExWarningPolicy, FilenameDiagnostic, FilenameExpansionOptions,
    FilenameModifierOptions, MessageAcknowledgement, ResolvedFilename,
};
pub use options::{
    BelowMinimum, OPTION_DEFS, OptionDef, OptionScope, OptionTarget, OptionValue, option_definition,
};
pub use shell::{
    EMPTY_SHELL_DIAGNOSTIC, FilterPreparationError, FilterResult, ShellIoMode, ShellIoOptions,
    shell_status_message,
};
mod line_operation;
mod line_transfer;
pub use line_transfer::LineTransfer;
mod everyday_edit;
mod extra_motion;
mod half_page;
mod insert_completion;
mod insert_keys;
pub use insert_completion::{InsertCompletionMenu, InsertCompletionState};
mod scroll;
pub use scroll::ZScroll;
mod normal_case;
mod normal_join;
mod operator;
mod operator_motion;
mod text_object;
pub use operator_motion::{MotionKind, MotionResult, resolve_operator_motion};
pub use text_object::resolve_text_object;
mod put;
mod register;
mod repeat;
mod substitute;
pub use substitute::{FilenameSubstitution, SubstituteOptions};
mod lsp;
mod script_hook;
mod search;
mod search_highlights;
pub use script_hook::{ScriptContext, ScriptEdit, ScriptEvent, ScriptHook};
mod highlight_groups;
mod syntax_highlights;
pub use highlight_groups::{Attributes, SyntaxColors, SyntaxStyle};
pub use search_highlights::{
    IncSearchRequest, SearchHighlightRequest, SearchHighlightResult, SearchPreviewMatch,
};
pub use syntax_highlights::SyntaxRequest;
mod search_pattern;
pub use search_pattern::{
    normalize_search_pattern_text, normalize_search_pattern_text_with_magic,
    replacement_byte_delimiter, search_pattern_byte_delimiter, search_pattern_end_with_magic,
};
mod special_register;
pub use register::{Register, RegisterKind};
pub use special_register::{filename_bytes_eq_ignore_case, filename_matches_ignore_case};
mod command_line_literal;
pub use command_line_literal::literal_terminal_sequence;
mod input;
mod input_queue;
mod macros;
mod parser;
mod readonly_warning;
pub use input::{ExternalAcknowledgement, InputBufferEvent, KeySource, QueuedKey};
pub use parser::{
    Command, InsertEntry, Motion, MotionForce, Operator, Parse, Parser, RegisterName, Target,
    TextObject,
};
pub use readonly_warning::READONLY_WARNING;
mod file_stat;
mod journal;
pub use journal::EditJournalTarget;
mod loading;
mod saving;
pub use saving::{FileCommand, StartupWriteError};
mod terminal_input;
mod terminal_key;
mod terminal_output;
pub use terminal_key::simplify_terminal_code;
mod undo;
pub use loading::{
    BufferFile, DeferredReadReport, StartupConfirmationReadReport, StartupReadonlyWarning,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(pub u64);
mod insert;
mod insert_wrap;
mod intro;
mod jumplist;
mod marks;
mod modeline;
mod motion;
mod word;
pub use word::word_class;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Normal,
    Insert,
    Visual {
        anchor: Pos,
        kind: VisualKind,
        replay: bool,
    },
}
use slotmap::{SlotMap, new_key_type};

new_key_type! { pub struct BufferId; pub struct WindowId; }

#[derive(Clone)]
pub struct Window {
    options: std::collections::HashMap<BufferId, options::OptionValues>,
    option_defaults: options::OptionValues,
    buffer: BufferId,
    alternate: Option<BufferId>,
    argument_index: usize,
    buffer_positions: std::collections::HashMap<BufferId, Pos>,
    cursor: Pos,
    ex_line_context: Option<i64>,
    topline: usize,
    top_screen_row: usize,
    desired_column: Option<motion::Column>,
    scroll: OptionValue,
    context_marks: [Option<Pos>; 2],
    jumps: jumplist::JumpList,
}
impl Window {
    fn new(buffer: BufferId, options: &options::Options, rows: u16) -> Self {
        let local = options.scope_values(OptionScope::Window);
        let mut option_defaults = local.clone();
        option_defaults.insert("scroll", OptionValue::Int(0));
        Self {
            options: [(buffer, local)].into_iter().collect(),
            option_defaults,
            buffer,
            alternate: None,
            argument_index: 0,
            buffer_positions: std::collections::HashMap::new(),
            cursor: Pos::default(),
            ex_line_context: None,
            topline: 0,
            top_screen_row: 0,
            desired_column: None,
            scroll: half_page::default_scroll(rows.saturating_sub(1)),
            context_marks: [Some(Pos::default()), None],
            jumps: jumplist::JumpList::default(),
        }
    }
    pub fn buffer_id(&self) -> BufferId {
        self.buffer
    }
    pub fn cursor(&self) -> Pos {
        self.cursor
    }
    pub fn top_screen_row(&self) -> usize {
        self.top_screen_row
    }
    pub fn topline(&self) -> usize {
        self.topline
    }
}
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Native(rv_core::NativeCodepoint),
    Alt(char),
    Control(char),
    Modified { character: char, modifiers: u8 },
    Escape,
    Enter,
    Backspace,
    Left,
    Right,
    Up,
    Down,
    Special { name: [u8; 2], modifiers: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalCandidate {
    Pending,
    Complete(Key),
    Literal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalInputPiece {
    pub id: u64,
    pub raw: Vec<Key>,
    pub candidate: TerminalCandidate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Lsp(rv_core::LspMessage),
    QuickfixRead {
        request: RequestId,
        result: Result<Vec<quickfix::QuickfixEntry>, String>,
    },
    QuickfixSearchProgress {
        request: RequestId,
        path: std::path::PathBuf,
    },
    SyntaxReady {
        buffer: BufferId,
        request: RequestId,
        highlights: rv_core::Highlights,
    },
    FocusGained,
    FileTreeReady {
        request: RequestId,
        result: Result<Vec<TreeEntry>, String>,
    },
    FileStat {
        request: RequestId,
        result: Result<Option<rv_core::FileMeta>, rv_core::IoError>,
    },
    Paste(rv_core::ByteText),
    FilenameCompletionWarned {
        request: RequestId,
        candidates: Vec<rv_core::ByteText>,
        diagnostics: Vec<String>,
    },
    FilenameCompletionDone {
        request: RequestId,
        result: Result<Vec<rv_core::ByteText>, rv_core::IoError>,
    },
    DiscardTerminalInput {
        ids: Vec<u64>,
    },
    ReparseTerminalSpan {
        ids: Vec<u64>,
        raw: Vec<Key>,
        pieces: Vec<TerminalInputPiece>,
    },
    ReparseTerminalInput {
        id: u64,
        pieces: Vec<TerminalInputPiece>,
    },
    TerminalFragment {
        id: u64,
        raw: Vec<Key>,
        candidate: TerminalCandidate,
    },
    TerminalInput {
        raw: Vec<Key>,
        key: Key,
    },
    FilterPreparationInterrupted {
        request: RequestId,
        error: FilterPreparationError,
    },
    FilterPrepared {
        request: RequestId,
        result: Result<(), FilterPreparationError>,
    },
    ReadonlyWarningDone {
        request: RequestId,
        interrupted: bool,
    },
    FilterDone {
        request: RequestId,
        result: Result<FilterResult, rv_core::IoError>,
    },
    ShellDone {
        request: RequestId,
        result: Result<std::process::ExitStatus, rv_core::IoError>,
    },
    ShellDoneAcknowledged {
        request: RequestId,
        result: Result<std::process::ExitStatus, rv_core::IoError>,
    },
    HistoryTimesFormatted {
        request: RequestId,
        result: Result<Vec<String>, rv_core::IoError>,
    },
    SubstituteConfirmationScrolled {
        request: RequestId,
        topline: usize,
        top_screen_row: usize,
    },
    SearchHighlighted {
        request: RequestId,
        result: Result<std::sync::Arc<SearchHighlightResult>, String>,
    },
    /// An operating-system interrupt, independent of keyboard mappings.
    Interrupt,
    TerminalKey(Key),
    Key(Key),
    /// A physical key read directly from the terminal with mappings bypassed.
    DirectKey(Key),
    Input(Vec<QueuedKey>),
    ContinueInput,
    TerminalCursorPosition {
        row: u8,
        column: u16,
    },
    Resize {
        cols: u16,
        rows: u16,
    },
    Timer(TimerId),
    ClipboardLost {
        request: RequestId,
        clipboard: Clipboard,
    },
    ClipboardRead {
        request: RequestId,
        result: Result<Register, rv_core::IoError>,
    },
    ClipboardWritten {
        request: RequestId,
        result: Result<(), rv_core::IoError>,
    },
    FileSaved {
        request: RequestId,
        result: Result<rv_core::SavedMeta, rv_core::IoError>,
    },
    FileWriteRefused {
        request: RequestId,
        diagnostic: rv_core::ByteText,
    },
    OptionExpanded {
        request: RequestId,
        result: Result<std::ffi::OsString, rv_core::IoError>,
    },
    FilenameExpansionWarned {
        request: RequestId,
        path: ResolvedFilename,
        warning: rv_core::IoError,
    },
    FilenameExpansionSkipped {
        request: RequestId,
    },
    FilenameResolved {
        request: RequestId,
        result: Result<ResolvedFilename, rv_core::IoError>,
    },
    FileLoaded {
        request: RequestId,
        result: Result<rv_core::Loaded, rv_core::IoError>,
    },
    FileLoadedConfigured {
        request: RequestId,
        result: Result<rv_core::Loaded, rv_core::IoError>,
        empty_buffer: bool,
    },
    FileLoadedDiagnosed {
        request: RequestId,
        loaded: rv_core::Loaded,
        empty_buffer: bool,
        diagnostic: String,
        read_report: bool,
    },
    StartupFileReadSkipped {
        request: RequestId,
        diagnostic: String,
    },
    FileReadInitialized {
        request: RequestId,
        format: rv_core::FileFormat,
    },
    JournalWriteFailed(String),
    JournalReadFailed(String),
    EditJournalFound {
        target: EditJournalTarget,
        token: u64,
        snapshot: rv_core::Snapshot,
        cursor: Pos,
        torn_tail: bool,
    },
    FileWriteInitialized {
        request: RequestId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Lsp(rv_core::LspRequest),
    ParseSyntax(SyntaxRequest),
    ReadFileTree {
        request: RequestId,
        root: std::path::PathBuf,
        expanded: Vec<std::path::PathBuf>,
    },
    StatFile {
        request: RequestId,
        path: std::path::PathBuf,
    },
    AppendJournal {
        buffer: BufferId,
        path: Option<std::path::PathBuf>,
        notices: rv_core::JournalNotices,
    },
    AcceptEditJournal {
        buffer: BufferId,
        token: u64,
    },
    ResetJournal {
        buffer: BufferId,
    },
    PrepareFilter {
        request: RequestId,
        filter: Box<Effect>,
    },
    WarnReadonly {
        request: RequestId,
    },
    RunFilter {
        request: RequestId,
        command: std::ffi::OsString,
        shell: std::path::PathBuf,
        command_flag: std::ffi::OsString,
        shellquote: std::ffi::OsString,
        xquote: std::ffi::OsString,
        xescape: std::ffi::OsString,
        snapshot: rv_core::Snapshot,
        lines: std::ops::Range<usize>,
        options: rv_core::FileOptions,
        mode: ShellIoMode,
        shell_io: ShellIoOptions,
    },
    RunShell {
        request: RequestId,
        silence: ExSilence,
        warn_modified: bool,
        save_error: Option<String>,
        command: std::ffi::OsString,
        shell: std::path::PathBuf,
        command_flag: std::ffi::OsString,
        shellquote: std::ffi::OsString,
        xquote: std::ffi::OsString,
        xescape: std::ffi::OsString,
    },
    FormatHistoryTimes {
        request: RequestId,
        now: isize,
        timestamps: Vec<isize>,
    },
    ScrollSubstituteConfirmation {
        request: RequestId,
        snapshot: rv_core::Snapshot,
        cursor: Pos,
        topline: usize,
        top_screen_row: usize,
        rows: u16,
        up: bool,
        metrics: TextMetrics,
    },
    SearchHighlights(SearchHighlightRequest),
    CancelSearchHighlights,
    ContinueInput,
    ReadClipboard {
        request: RequestId,
        clipboard: Clipboard,
    },
    SetClipboard {
        request: RequestId,
        clipboard: Clipboard,
        value: Register,
    },
    RecoverFile {
        request: RequestId,
        path: std::path::PathBuf,
        recovery: rv_core::RecoveryInfo,
        version: u64,
    },
    SaveFile {
        request: RequestId,
        path: std::path::PathBuf,
        snapshot: rv_core::Snapshot,
        options: rv_core::WriteOptions,
    },
    CancelFilename {
        request: RequestId,
    },
    ExpandOption {
        request: RequestId,
        value: std::ffi::OsString,
        identifiers: Box<IdentifierCharacters>,
    },
    CompleteFilename {
        request: RequestId,
        pattern: rv_core::ByteText,
        context: Box<FilenameCompletionContext>,
    },
    ExpandFilename {
        identifiers: Box<IdentifierCharacters>,
        matching: Box<FilenameExpansionOptions>,
        shell_xquote: std::ffi::OsString,
        shell_xescape: std::ffi::OsString,
        command_flag: std::ffi::OsString,
        shell: std::path::PathBuf,
        request: RequestId,
        pattern: std::path::PathBuf,
    },
    ModifyFilename {
        request: RequestId,
        path: std::path::PathBuf,
        modifiers: String,
        options: Box<FilenameModifierOptions>,
    },
    ExpandFilenameEnvironment {
        request: RequestId,
        path: std::path::PathBuf,
        identifiers: Box<IdentifierCharacters>,
    },
    MatchFilename {
        request: RequestId,
        path: std::path::PathBuf,
        candidates: Vec<std::path::PathBuf>,
        ignore_case: bool,
        same_file: bool,
    },
    ResolveFilename {
        request: RequestId,
        path: std::path::PathBuf,
    },
    LoadFile {
        request: RequestId,
        path: std::path::PathBuf,
    },
    LoadFileConfigured {
        request: RequestId,
        path: std::path::PathBuf,
        options: FileIoOptions,
    },
    SetTimer {
        id: TimerId,
        after: Duration,
    },
    /// Read and parse an error list (`:cfile`, `:cbuffer`, `:make`, `:grep`).
    ReadQuickfix {
        request: RequestId,
        source: quickfix::QuickfixSource,
        errorformat: String,
        isfname: String,
        directory: std::path::PathBuf,
    },
    SearchQuickfix {
        request: RequestId,
        query: Box<quickfix::Vimgrep>,
        directory: std::path::PathBuf,
    },
    Quit,
}

struct TextCursorMessage {
    text: String,
    lines: Option<Vec<MessageLine>>,
    bytes: Vec<u8>,
    display: String,
    echo: Option<Vec<CommandLineEchoCell>>,
    native_echo: Option<CommandLineEcho>,
    keep_cursor: bool,
    clear_on_redraw: bool,
}

pub struct Editor {
    file_status: file_stat::FileStatus,
    journal_enabled: bool,
    journal_in_event: bool,
    /// `:global` may substitute its lines in one pass (see substitute/global_batch.rs).
    global_substitute_batching: bool,
    global_delete_batching: bool,
    address_search_bounded: bool,
    journal_resets: Vec<BufferId>,
    journal_proposals: std::collections::HashMap<BufferId, journal::Proposal>,
    startup_journal_baseline: Option<(BufferId, rv_core::Snapshot)>,
    screen_redraw_generation: u64,
    command_line_redraw_generation: u64,
    completion_draw_generation: u64,
    completion_input: Option<(String, u16, bool)>,
    command_line_rows: usize,
    completion_body_scroll: usize,
    wrapped_file_read_scroll: usize,
    screen_geometry_generation: u64,
    options: options::Options,
    paste_toggle_keys: Vec<Key>,
    buffer_options: std::collections::HashMap<BufferId, options::OptionValues>,
    ex_handler: Option<std::rc::Rc<dyn ExHandler>>,
    pending_readonly: Option<readonly_warning::PendingReadonly>,
    readonly_message_preview: Option<readonly_warning::ReadonlyPreview>,
    history_report: Option<history_report::HistoryReport>,
    readonly_history_lines: Option<message_line::MessageLines>,
    readonly_read_report: Option<readonly_warning::ReadonlyReadReport>,
    readonly_insert_warning: bool,
    unreported_move: Option<readonly_warning::UnreportedMove>,
    readonly_warned: std::collections::HashSet<BufferId>,
    pending_ex: Option<ex::PendingEx>,
    pending_shell: Option<shell::PendingShell>,
    filter_text_cursor_message: Option<String>,
    retain_silent_filter_echo: bool,
    filter_has_following_lines: bool,
    text_cursor_message: Option<TextCursorMessage>,
    edit_file_report: Option<String>,
    startup_global_report: Option<String>,
    file_read_report: Option<ByteText>,
    deferred_read_report: Option<DeferredReadReport>,
    substitute_reports: Vec<MessageLine>,
    startup_confirmation_read_report: Option<StartupConfirmationReadReport>,
    startup_write_report: Option<saving::StartupWriteReport>,
    startup_write_error: Option<StartupWriteError>,
    startup_read_missing: Option<std::path::PathBuf>,
    startup_readonly_warning: Option<StartupReadonlyWarning>,
    working_directory: Option<std::path::PathBuf>,
    home_directory: Option<std::path::PathBuf>,
    resolved_home_directory: Option<std::path::PathBuf>,
    startup_file_report_name: Option<std::path::PathBuf>,
    last_shell_command: Option<std::ffi::OsString>,
    insert_escape_preview: bool,
    mapping_wait_preview: bool,
    pending_escape: Option<TimerId>,
    pending_ctrl_x: Option<TimerId>,
    terminal_codes: std::collections::BTreeMap<[u8; 2], Vec<u8>>,
    initial_terminal_codes: std::collections::BTreeMap<[u8; 2], Vec<u8>>,
    reset_terminal_codes: std::collections::BTreeMap<[u8; 2], Vec<u8>>,
    initial_output_terminal_codes: std::collections::BTreeMap<[u8; 2], Vec<u8>>,
    output_terminal_codes: std::collections::BTreeMap<[u8; 2], Vec<u8>>,
    mappings: mapping::Mappings,
    local_mappings: std::collections::HashMap<BufferId, mapping::Mappings>,
    pending_mapping: Option<mapping::PendingMapping>,
    mapping_depth: usize,
    pending_record_start: Option<usize>,
    current_record_start: Option<usize>,
    next_timer: u64,
    ttimeoutlen: Option<Duration>,
    timeoutlen: Duration,
    pending_clipboard: Option<clipboard::PendingClipboard>,
    clipboard_writes: std::collections::HashSet<u64>,
    clipboard_owners: std::collections::HashMap<Clipboard, RequestId>,
    startup_argument: Option<(BufferId, std::path::PathBuf)>,
    startup_arguments: Vec<std::path::PathBuf>,
    argument_list: Vec<std::path::PathBuf>,
    guide: bool,
    command_palette: Option<CommandPalette>,
    file_tree: Option<FileTree>,
    intro: Option<(BufferId, u64)>,
    oldfiles: Vec<std::path::PathBuf>,
    startup_load_effects: Vec<Effect>,
    pending_load: Option<loading::PendingLoad>,
    pending_save: Option<saving::PendingSave>,
    saved_versions: std::collections::HashMap<BufferId, u64>,
    script_hook: Option<std::rc::Rc<dyn ScriptHook>>,
    script_event_active: bool,
    script_file_event: bool,
    lsp: lsp::LspState,
    quickfix: quickfix::QuickfixState,
    syntax_requests: std::collections::HashMap<BufferId, SyntaxRequest>,
    highlight_groups: highlight_groups::HighlightGroups,
    syntax_colors: SyntaxColors,
    syntax_highlights:
        std::collections::HashMap<BufferId, (rv_core::Snapshot, rv_core::Highlights)>,
    saved_file_options: std::collections::HashMap<BufferId, loading::SavedFileOptions>,
    normal_frames: Vec<ex_normal::NormalFrame>,
    script_normal_finished: bool,
    global: Option<ex_global::GlobalFrame>,
    pending_substitute: Option<substitute::confirm::PendingSubstitute>,
    pending_substitute_operator: Option<operator::SubstituteOperator>,
    last_motion_kind: MotionKind,
    pending_range_confirmation: Option<range_confirmation::PendingRangeConfirmation>,
    script_ex_active: bool,
    startup_source: Option<(std::path::PathBuf, usize)>,
    startup_prints: Option<Vec<Vec<u8>>>,
    startup_terminal_resets: Vec<Vec<u8>>,
    startup_edit_snapshot: Option<(BufferId, RequestId, rv_core::Snapshot)>,
    range_confirmation_output: Option<Vec<u8>>,
    range_confirmation_io: Option<RequestId>,
    range_confirmation_deferred: Option<range_confirmation::PendingRangeConfirmation>,
    input: input_queue::InputQueue,
    input_scheduled: bool,
    current_input: Option<QueuedKey>,
    input_buffer_events: Option<Vec<InputBufferEvent>>,
    input_silent: bool,
    ex_suffix_silence: ExSilence,
    command_line_echo: Option<CommandLineEcho>,
    wrapped_listing_echo: Option<Box<MessageLine>>,
    command_line_draw_start: usize,
    recording: Option<macros::Recording>,
    record_register_pending: bool,
    last_macro: Option<char>,
    macro_active: bool,
    files: std::collections::HashMap<BufferId, BufferFile>,
    unloaded_file_options: std::collections::HashMap<BufferId, rv_core::FileOptions>,
    no_eol_lines: std::collections::HashMap<BufferId, usize>,
    buffer_names: std::collections::HashMap<BufferId, std::path::PathBuf>,
    initial_buffer_lines: std::collections::HashMap<BufferId, usize>,
    buffer_full_names: std::collections::HashMap<BufferId, std::path::PathBuf>,
    buffer_aliases: std::collections::HashMap<std::path::PathBuf, BufferId>,
    buffer_numbers: std::collections::HashMap<BufferId, u32>,
    buffer_last_used: std::collections::HashMap<BufferId, u64>,
    buffer_clock_seconds: u64,
    file_marks: std::collections::HashMap<char, marks::FileMark>,
    next_buffer_number: u32,
    last_change: Option<repeat::Change>,
    last_visual: Option<visual::Shape>,
    pending_change: Option<repeat::Change>,
    insert_count: u32,
    insert_open_line: bool,
    insert_undo_saved: bool,
    last_insert: Option<Vec<Key>>,
    insert_recording: Option<Vec<Key>>,
    insert_literal: Option<command_line_literal::LiteralNumber>,
    insert_arrow_used: bool,
    generated_insert_run: bool,
    insert_key_has_lookahead: bool,
    terminal_insert_run: u8,
    last_command: Option<rv_core::ByteText>,
    preserve_ex_command_register: bool,
    clock: isize,
    history_output: Option<HistoryOutput>,
    retained_file_report_output: Option<(HistoryOutput, history_output::FileReportDisplay)>,
    ex_scrollback: std::rc::Rc<history_output::ExScrollback>,
    ex_scrollback_fragment: Option<String>,
    command_completion_output: Option<HistoryOutput>,
    history_empty_continuation: bool,
    history_restore: Option<HistoryRestore>,
    pending_history_output: Option<history_output::PendingHistoryOutput>,
    pending_history_continuation: Option<history_output::HistoryContinuation>,
    previous_substitute: Option<substitute::PreviousSubstitute>,
    substitute_pattern: Option<ByteText>,
    previous_replacement: Option<ByteText>,
    search_pattern: Option<rv_core::ByteText>,
    search_slot_pattern: Option<rv_core::ByteText>,
    search_pattern_magic: bool,
    search_slot_magic: bool,
    substitute_pattern_magic: bool,
    search_highlights: Option<search_highlights::HighlightState>,
    /// `:nohlsearch` hides highlighting until the next search.
    hlsearch_suppressed: bool,
    /// Buffers removed from the buffer list by `:bdelete`.
    unlisted_buffers: std::collections::HashSet<BufferId>,
    search_forward: bool,
    last_find: extra_motion::LastFind,
    redo_keeps_find: Option<bool>,
    search_no_smartcase: bool,
    search_start_override: Option<Pos>,
    viewport_sync: Option<fn(&mut Editor)>,
    gv_end_of_line: bool,
    /// Vim's did_ai: the line holds only an autoindent nothing was typed after.
    did_ai: bool,
    insert_register_pending: bool,
    insert_register_literal: bool,
    /// A space was typed in this insertion (Vim's inserted_space).
    inserted_space: bool,
    /// After Ctrl-O: re-enter Insert mode after the next command; true when
    /// the cursor was at the end of the line.
    ctrl_o_restart: Option<bool>,
    ctrl_o_keep_cursor: bool,
    ctrl_o_command_done: bool,
    insert_completion: Option<insert_completion::InsertCompletion>,
    /// The last `Ctrl-N`/`Ctrl-P` found nothing; shown with the mode until the next key.
    insert_completion_missed: bool,
    /// Replace mode (`R`): the characters each typed key replaced, `None` for appended ones.
    replace_stack: Option<Vec<Option<rv_core::ByteText>>>,
    shift_amount: u32,
    search_input: Option<search::SearchInput>,
    search_offset: search::SearchOffset,
    next_request: u64,
    message: Option<String>,
    shell_ack_command: Option<command_line_echo::ShellAckCommand>,
    message_acknowledgement: Option<MessageAcknowledgement>,
    mode: Mode,
    insert_start: rv_core::NativePos,
    parser: Parser,
    buffers: SlotMap<BufferId, Buffer>,
    windows: SlotMap<WindowId, Window>,
    tabs: Vec<window_layout::TabPage>,
    active_tab: usize,
    previous_tab: Option<u64>,
    next_tab_id: u64,
    active_window: WindowId,
    registers: register::Registers,
    cols: u16,
    rows: u16,
    command_line: Option<rv_core::ByteText>,
    command_line_cursor: Option<usize>,
    command_history: command_history::History,
    command_line_typed: bool,
    command_line_register: Option<input::CommandLineRegisterPaste>,
    command_line_literal: bool,
    command_line_literal_number: command_line_literal::LiteralNumber,
    command_line_wild_escape: bool,
    command_completion: Option<command_line_completion::Cycle>,
    listed_filename_start: Option<usize>,
    retained_completion_menu: Option<command_line_completion::RetainedCompletionMenu>,
    wildmenu_saved_laststatus: Option<i64>,
    pending_filename_completion: Option<command_line_completion::PendingFilenameCompletion>,
}

impl Default for Editor {
    fn default() -> Self {
        let mut buffers = SlotMap::with_key();
        let mut initial = Buffer::default();
        visual::initialize_marks(&mut initial);
        let buffer = buffers.insert(initial);
        let options = options::Options::default();
        let rows = 24;
        let mut windows = SlotMap::with_key();
        let active_window = windows.insert(Window::new(buffer, &options, rows));
        Self {
            file_status: Default::default(),
            journal_enabled: false,
            journal_in_event: false,
            global_substitute_batching: true,
            global_delete_batching: true,
            address_search_bounded: true,
            journal_resets: Vec::new(),
            journal_proposals: std::collections::HashMap::new(),
            startup_journal_baseline: None,
            screen_redraw_generation: 0,
            command_line_redraw_generation: 0,
            completion_draw_generation: 0,
            completion_input: None,
            command_line_rows: 1,
            completion_body_scroll: 0,
            wrapped_file_read_scroll: 0,
            screen_geometry_generation: 0,
            ex_handler: None,
            pending_readonly: None,
            readonly_message_preview: None,
            history_report: None,
            readonly_history_lines: None,
            readonly_read_report: None,
            readonly_insert_warning: false,
            unreported_move: None,
            readonly_warned: std::collections::HashSet::new(),
            pending_ex: None,
            pending_shell: None,
            filter_text_cursor_message: None,
            retain_silent_filter_echo: false,
            filter_has_following_lines: false,
            text_cursor_message: None,
            edit_file_report: None,
            startup_global_report: None,
            file_read_report: None,
            deferred_read_report: None,
            substitute_reports: Vec::new(),
            startup_confirmation_read_report: None,
            startup_write_report: None,
            startup_write_error: None,
            startup_read_missing: None,
            startup_readonly_warning: None,
            working_directory: None,
            home_directory: None,
            resolved_home_directory: None,
            startup_file_report_name: None,
            last_shell_command: None,
            insert_escape_preview: false,
            mapping_wait_preview: false,
            pending_escape: None,
            pending_ctrl_x: None,
            terminal_codes: std::collections::BTreeMap::new(),
            initial_terminal_codes: std::collections::BTreeMap::new(),
            reset_terminal_codes: std::collections::BTreeMap::new(),
            initial_output_terminal_codes: std::collections::BTreeMap::new(),
            output_terminal_codes: std::collections::BTreeMap::new(),
            mappings: mapping::Mappings::default(),
            local_mappings: std::collections::HashMap::new(),
            pending_mapping: None,
            mapping_depth: 0,
            pending_record_start: None,
            current_record_start: None,
            next_timer: 0,
            ttimeoutlen: None,
            timeoutlen: Duration::from_millis(1000),
            pending_clipboard: None,
            buffer_options: [(buffer, options.scope_values(OptionScope::Buffer))]
                .into_iter()
                .collect(),
            options,
            paste_toggle_keys: Vec::new(),
            clipboard_writes: std::collections::HashSet::new(),
            clipboard_owners: std::collections::HashMap::new(),
            startup_argument: None,
            startup_arguments: Vec::new(),
            argument_list: Vec::new(),
            guide: false,
            command_palette: None,
            file_tree: None,
            intro: None,
            oldfiles: Vec::new(),
            startup_load_effects: Vec::new(),
            pending_load: None,
            pending_save: None,
            saved_versions: std::collections::HashMap::new(),
            script_hook: None,
            script_event_active: false,
            script_file_event: false,
            lsp: Default::default(),
            quickfix: Default::default(),
            syntax_requests: std::collections::HashMap::new(),
            highlight_groups: Default::default(),
            syntax_colors: Default::default(),
            syntax_highlights: std::collections::HashMap::new(),
            saved_file_options: [(
                buffer,
                loading::SavedFileOptions {
                    value: loading::FileOptionState {
                        encoding_name: std::ffi::OsString::new(),
                        format: rv_core::FileFormat::Unix,
                        endofline: true,
                    },
                    manual_epoch: 0,
                },
            )]
            .into_iter()
            .collect(),
            normal_frames: Vec::new(),
            script_normal_finished: false,
            global: None,
            pending_substitute: None,
            pending_substitute_operator: None,
            last_motion_kind: MotionKind::Exclusive,
            pending_range_confirmation: None,
            script_ex_active: false,
            startup_source: None,
            startup_prints: None,
            startup_terminal_resets: Vec::new(),
            startup_edit_snapshot: None,
            range_confirmation_output: None,
            range_confirmation_io: None,
            range_confirmation_deferred: None,
            input: input_queue::InputQueue::default(),
            input_scheduled: false,
            current_input: None,
            input_buffer_events: None,
            input_silent: false,
            ex_suffix_silence: ExSilence::Inherit,
            command_line_echo: None,
            wrapped_listing_echo: None,
            command_line_draw_start: 0,
            recording: None,
            record_register_pending: false,
            last_macro: None,
            macro_active: false,
            files: std::collections::HashMap::new(),
            unloaded_file_options: std::collections::HashMap::new(),
            no_eol_lines: std::collections::HashMap::new(),
            buffer_names: std::collections::HashMap::new(),
            initial_buffer_lines: std::collections::HashMap::new(),
            buffer_full_names: std::collections::HashMap::new(),
            buffer_aliases: std::collections::HashMap::new(),
            buffer_numbers: [(buffer, 1)].into_iter().collect(),
            buffer_last_used: std::collections::HashMap::new(),
            buffer_clock_seconds: 0,
            file_marks: std::collections::HashMap::new(),
            next_buffer_number: 1,
            last_change: None,
            last_visual: None,
            pending_change: None,
            insert_count: 1,
            insert_open_line: false,
            insert_undo_saved: false,
            last_insert: None,
            insert_recording: None,
            insert_literal: None,
            insert_arrow_used: false,
            generated_insert_run: false,
            insert_key_has_lookahead: false,
            terminal_insert_run: 0,
            last_command: None,
            preserve_ex_command_register: false,
            clock: 0,
            history_output: None,
            retained_file_report_output: None,
            ex_scrollback: Default::default(),
            ex_scrollback_fragment: None,
            command_completion_output: None,
            history_empty_continuation: false,
            history_restore: None,
            pending_history_output: None,
            pending_history_continuation: None,
            previous_substitute: None,
            substitute_pattern: None,
            previous_replacement: None,
            search_pattern: None,
            search_slot_pattern: None,
            search_pattern_magic: true,
            search_slot_magic: true,
            substitute_pattern_magic: true,
            search_highlights: None,
            hlsearch_suppressed: false,
            unlisted_buffers: std::collections::HashSet::new(),
            search_forward: true,
            last_find: Default::default(),
            redo_keeps_find: None,
            search_no_smartcase: false,
            search_start_override: None,
            viewport_sync: None,
            gv_end_of_line: false,
            did_ai: false,
            insert_register_pending: false,
            insert_register_literal: false,
            inserted_space: false,
            ctrl_o_restart: None,
            ctrl_o_keep_cursor: false,
            ctrl_o_command_done: false,
            insert_completion: None,
            insert_completion_missed: false,
            replace_stack: None,
            shift_amount: 1,
            search_input: None,
            search_offset: Default::default(),
            next_request: 0,
            message: None,
            shell_ack_command: None,
            message_acknowledgement: None,
            mode: Mode::Normal,
            insert_start: rv_core::NativePos::default(),
            parser: Parser::default(),
            buffers,
            windows,
            tabs: vec![window_layout::TabPage::new(0, active_window)],
            active_tab: 0,
            previous_tab: None,
            next_tab_id: 1,
            active_window,
            registers: register::Registers::default(),
            cols: 80,
            rows,
            command_line: None,
            command_line_cursor: None,
            command_history: Default::default(),
            command_line_typed: false,
            command_line_register: None,
            command_line_literal: false,
            command_line_literal_number: Default::default(),
            command_line_wild_escape: false,
            command_completion: None,
            listed_filename_start: None,
            retained_completion_menu: None,
            wildmenu_saved_laststatus: None,
            pending_filename_completion: None,
        }
    }
}

impl Editor {
    pub fn with_text(text: String) -> Self {
        let mut editor = Self::default();
        let buffer = editor.windows[editor.active_window].buffer;
        editor.buffers[buffer] = Buffer::new(text);
        visual::initialize_marks(&mut editor.buffers[buffer]);
        let pos = motion::destination(editor.buffer(), Pos::default(), '^', None, 1)
            .unwrap()
            .0;
        editor.windows[editor.active_window].context_marks = [Some(pos), Some(Pos::default())];
        editor
    }
    /// Installs the host's function that scrolls the active window so the
    /// cursor is visible (the view's equivalent of Vim's `update_topline`).
    /// Scrolling commands and `H` `M` `L` call it before they read the top line.
    pub fn set_viewport_sync(&mut self, sync: fn(&mut Editor)) {
        self.viewport_sync = Some(sync);
    }
    pub(crate) fn sync_viewport(&mut self) {
        if let Some(sync) = self.viewport_sync {
            sync(self);
        }
    }
    pub fn set_viewport(&mut self, topline: usize, top_screen_row: usize) {
        let topline = topline.min(self.buffer().line_count() - 1);
        let window = &mut self.windows[self.active_window];
        window.topline = topline;
        window.top_screen_row = top_screen_row;
    }
    pub fn set_mark(&mut self, name: char, pos: Pos) {
        if matches!(name, '\'' | '`') {
            self.windows[self.active_window].context_marks = [Some(pos), None];
            return;
        }
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_mark(name, pos);
        if name.is_ascii_uppercase() || name.is_ascii_digit() {
            self.file_marks.insert(name, marks::FileMark::InBuffer(id));
        }
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    /// Insert mode was entered with `R`.
    pub fn replace_mode_active(&self) -> bool {
        self.mode == Mode::Insert && self.replace_stack.is_some()
    }
    pub fn active_window_id(&self) -> WindowId {
        self.active_window
    }
    pub fn layout(&self) -> &Layout {
        &self.tabs[self.active_tab].layout
    }
    pub fn tab_layout(&self, index: usize) -> Option<&Layout> {
        self.tabs.get(index).map(|tab| &tab.layout)
    }
    pub fn window(&self, id: WindowId) -> Option<&Window> {
        self.windows.get(id)
    }
    pub fn buffer_by_id(&self, id: BufferId) -> Option<&Buffer> {
        self.buffers.get(id)
    }
    pub fn buffer(&self) -> &Buffer {
        &self.buffers[self.windows[self.active_window].buffer]
    }
    pub fn cursor(&self) -> (usize, usize) {
        let pos = self.windows[self.active_window].cursor;
        (pos.line, pos.byte)
    }
    pub fn set_cursor(&mut self, pos: Pos) {
        self.set_window_cursor(self.active_window, pos);
    }
    fn set_window_cursor(&mut self, window: WindowId, pos: Pos) {
        let pane = &mut self.windows[window];
        let buffer = &self.buffers[pane.buffer];
        let pos = if self.mode == Mode::Insert && buffer.native_position(pos).is_some() {
            pos
        } else {
            buffer.editing_floor_pos(pos)
        };
        if pane.cursor.line != pos.line {
            pane.ex_line_context = None;
        }
        pane.cursor = pos;
        pane.desired_column = None;
    }
    pub fn command_line_redraw_generation(&self) -> u64 {
        self.command_line_redraw_generation
    }
    pub fn screen_geometry_generation(&self) -> u64 {
        self.screen_geometry_generation
    }
    pub fn screen_redraw_generation(&self) -> u64 {
        self.screen_redraw_generation
    }
    pub fn take_line_changes(&mut self) -> Option<rv_core::LineChanges> {
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].take_line_changes()
    }
    pub fn dimensions(&self) -> (u16, u16) {
        (self.cols, self.rows)
    }

    pub fn command_line_prompt(&self) -> &'static str {
        match self.search_input {
            Some(input) if input.forward => "/",
            Some(_) => "?",
            None => ":",
        }
    }
    pub fn command_line(&self) -> Option<&str> {
        self.command_line.as_ref().map(rv_core::ByteText::as_str)
    }
    pub fn command_line_text(&self) -> Option<&rv_core::ByteText> {
        self.command_line.as_ref()
    }

    /// Handle an event while preserving whether another terminal key is buffered.
    pub fn handle_with_terminal_lookahead(
        &mut self,
        event: Event,
        has_lookahead: bool,
    ) -> Vec<Effect> {
        let previous = std::mem::replace(&mut self.insert_key_has_lookahead, has_lookahead);
        let effects = self.handle(event);
        self.insert_key_has_lookahead = previous;
        effects
    }

    /// Run each `:global` step on its own instead of in one pass, as the
    /// reference that tests compare the one-pass path against.
    #[doc(hidden)]
    pub fn set_global_substitute_batching(&mut self, enabled: bool) {
        self.global_substitute_batching = enabled;
    }

    /// Run each `:g/pat/d` step on its own instead of in one pass, as the
    /// reference that tests compare the one-pass path against.
    #[doc(hidden)]
    pub fn set_global_delete_batching(&mut self, enabled: bool) {
        self.global_delete_batching = enabled;
    }

    /// Scan every match for a `:/pat/` address instead of only those that
    /// can rank first, as the reference that tests compare against.
    #[doc(hidden)]
    pub fn set_address_search_bounded(&mut self, enabled: bool) {
        self.address_search_bounded = enabled;
    }

    pub fn handle(&mut self, event: Event) -> Vec<Effect> {
        self.with_journal_effects(|editor| {
            editor.with_script_events(|editor| editor.handle_input_event(event))
        })
    }

    fn handle_input_event(&mut self, event: Event) -> Vec<Effect> {
        self.sync_undo_time();
        if matches!(
            event,
            Event::Paste(_) | Event::Interrupt | Event::FocusGained
        ) {
            self.pending_ctrl_x = None;
        }
        if matches!(
            event,
            Event::Interrupt
                | Event::Key(_)
                | Event::DirectKey(_)
                | Event::TerminalKey(_)
                | Event::Input(_)
                | Event::Paste(_)
        ) {
            self.insert_escape_preview = false;
            self.mapping_wait_preview = false;
        }
        let mode = self.mode;
        let mut effects = self.handle_event(event);
        self.settle_quickfix_jump();
        effects.extend(self.finish_substitute_operator());
        if self.ctrl_o_restart.is_some() {
            self.resume_insert_after_ctrl_o();
        }
        if self.unreported_move.is_some() && !self.unreported_move_is_visible() {
            self.unreported_move = None;
        }
        if let Some(effect) = self.take_readonly_warning_effect("") {
            effects.push(effect);
        }
        self.activate_history_report();
        if let Some(effect) = self.take_history_report_effect("") {
            effects.push(effect);
        }
        if self.command_line.is_none()
            && ((self.mode != mode && self.show_mode()) || self.message.is_some())
        {
            self.command_line_echo = None;
        }
        if self.command_line.is_none() {
            self.retained_completion_menu = None;
        }
        effects.extend(self.refresh_search_highlights());
        effects.extend(self.present_file_change());
        if !self.command_is_pending() {
            self.clear_script_ex_context();
        }
        effects
    }
    fn handle_event(&mut self, event: Event) -> Vec<Effect> {
        match event {
            Event::SyntaxReady {
                buffer,
                request,
                highlights,
            } => {
                self.finish_syntax(buffer, request, highlights);
                Vec::new()
            }
            Event::Lsp(message) => self.receive_lsp(message),
            Event::QuickfixRead { request, result } => self.finish_quickfix_read(request, result),
            Event::QuickfixSearchProgress { request, path } => {
                self.report_vimgrep_progress(request, path);
                Vec::new()
            }
            Event::FocusGained => self.request_file_stats(),
            Event::FileTreeReady { request, result } => {
                self.finish_file_tree(request, result);
                Vec::new()
            }
            Event::FileStat { request, result } => {
                self.finish_file_stat(request, result);
                Vec::new()
            }
            Event::Paste(text) if self.file_change_active() => text
                .as_str()
                .chars()
                .next()
                .and_then(|character| self.answer_file_change(Key::Char(character)))
                .unwrap_or_default(),
            Event::Paste(text) if self.tree_focused() => {
                self.tree_paste(text.as_str());
                Vec::new()
            }
            Event::Paste(text) if self.command_palette.is_some() => {
                self.command_palette.as_mut().unwrap().append(text.as_str());
                Vec::new()
            }
            Event::Paste(text) => self.paste_terminal_text(text),
            Event::EditJournalFound {
                target,
                token,
                snapshot,
                cursor,
                torn_tail,
            } => self.offer_edit_journal(target, token, snapshot, cursor, torn_tail),
            Event::JournalReadFailed(error) => {
                self.message = Some(format!("編集ジャーナルの読み込みに失敗しました ({error})"));
                Vec::new()
            }
            Event::JournalWriteFailed(error) => {
                self.message = Some(format!(
                    "編集ジャーナルへの書き込みに失敗しました ({error})"
                ));
                Vec::new()
            }
            Event::TerminalCursorPosition { row, column } => {
                if row == 2 {
                    self.apply_terminal_ambiwidth(column);
                }
                Vec::new()
            }
            Event::FilenameCompletionDone { request, result } => {
                self.finish_command_line_filename_completion(request, result, Vec::new())
            }
            Event::FilenameCompletionWarned {
                request,
                candidates,
                diagnostics,
            } => self.finish_command_line_filename_completion(request, Ok(candidates), diagnostics),
            Event::ReadonlyWarningDone {
                request,
                interrupted,
            } => self.finish_readonly_warning(request, interrupted),
            Event::FilterPrepared { request, result } => {
                self.finish_filter_preparation(request, result)
            }
            Event::FilterPreparationInterrupted { request, error } => {
                self.finish_interrupted_filter_preparation(request, error)
            }
            Event::FilterDone { request, result } => self.finish_filter(request, result),
            Event::ShellDone { request, result } => self.finish_shell(request, result, false),
            Event::ShellDoneAcknowledged { request, result } => {
                self.finish_shell(request, result, true)
            }
            Event::HistoryTimesFormatted { request, result } => {
                self.finish_history_times(request, result)
            }
            Event::SubstituteConfirmationScrolled {
                request,
                topline,
                top_screen_row,
            } => self.substitute_confirmation_scrolled(request, topline, top_screen_row),
            Event::SearchHighlighted { request, result } => {
                self.finish_search_highlights(request, result);
                Vec::new()
            }
            Event::TerminalKey(key)
                if self.message_acknowledgement.is_some()
                    || self.history_output.is_some()
                    || self.completion_page_active()
                    || self.pending_substitute.is_some() =>
            {
                self.handle(Event::Key(key))
            }
            Event::TerminalKey(key) => self.terminal_key(key),
            Event::Interrupt => {
                if let Some(effects) = self.answer_file_change(Key::Char('\x03')) {
                    return effects;
                }
                if self.consume_completion_page_key(Key::Char('\x03')) {
                    return Vec::new();
                }
                let macro_active = self.macro_active;
                let escape = (self.mode == Mode::Insert || self.command_line.is_some())
                    && self.input.iter().next().is_some_and(|input| {
                        matches!(input.source, KeySource::Mapped | KeySource::Macro)
                    });
                let key = if escape {
                    Key::Escape
                } else {
                    Key::Char('\x03')
                };
                self.input_buffer_event(InputBufferEvent::Consume(QueuedKey::typed(key)));
                self.current_input = Some(QueuedKey::typed(key));
                self.record_typed_key(key);
                let effects = if escape {
                    let command = self.command_line.is_some();
                    self.remember_command_history(false);
                    let echo = if self.command_line.is_some() && !self.command_line_typed {
                        self.complete_command_line_echo();
                        self.command_line_echo.take()
                    } else {
                        None
                    };
                    let effects = self.interrupt_input();
                    if command {
                        self.record_typed_key(Key::Char('\x03'));
                    }
                    self.command_line_echo = echo;
                    effects
                } else {
                    self.interrupt_key()
                };
                // A signal aborts the executing register command; it is not an
                // idle Normal command to which nv_esc would add the exit hint.
                if macro_active && self.normal_interrupt_hint_visible() {
                    self.message = None;
                }
                effects
            }
            Event::DiscardTerminalInput { ids } => {
                self.input.discard_terminal(&ids);
                self.drain_input()
            }
            Event::ReparseTerminalSpan { ids, raw, pieces } => {
                if !self.input.reparse_terminal_span(&ids, raw.clone(), pieces) {
                    self.report_message("端末入力の再解析範囲が一致しません".into());
                    return Vec::new();
                }
                if !raw.is_empty() {
                    self.input_buffer_event(InputBufferEvent::SplitTerminal(raw));
                }
                self.drain_input()
            }
            Event::ReparseTerminalInput { id, pieces } => {
                if !self.input.reparse_terminal(id, pieces) {
                    self.report_message("端末入力の再解析範囲が一致しません".into());
                    return Vec::new();
                }
                self.drain_input()
            }
            Event::TerminalFragment { id, raw, candidate } => {
                if !raw.is_empty() {
                    self.input_buffer_event(InputBufferEvent::SplitTerminal(raw.clone()));
                }
                self.input.extend_terminal(id, raw, candidate);
                self.drain_input()
            }
            Event::TerminalInput { raw, key } => {
                self.input_buffer_event(InputBufferEvent::SplitTerminal(raw.clone()));
                self.input.push_terminal(raw, key);
                self.drain_input()
            }
            Event::Key(key) | Event::DirectKey(key) => {
                let mut input = QueuedKey::typed(key);
                input.remap = matches!(event, Event::Key(_));
                if self.message_acknowledgement.is_some()
                    || self.history_output.is_some()
                    || self.completion_page_active()
                {
                    self.input.push_back(input);
                    return self.drain_input();
                }
                if key == Key::Char('\x03') && self.physical_ctrl_c_interrupts() {
                    self.input_buffer_event(InputBufferEvent::Consume(QueuedKey::typed(key)));
                    self.current_input = Some(QueuedKey::typed(key));
                    self.record_typed_key(key);
                    return self.interrupt_key();
                }
                self.input.push_back(input);
                self.drain_input()
            }
            Event::Input(keys) => {
                let busy = self.pending_filename_completion.is_some()
                    || self.pending_readonly.is_some()
                    || !self.input.is_empty()
                    || self.pending_clipboard.is_some()
                    || self.pending_ex.is_some()
                    || self.pending_substitute.is_some()
                    || self.pending_history_output.is_some()
                    || self.history_output.is_some();
                self.input.extend(keys);
                if busy
                    && !self.completion_page_active()
                    && self.physical_ctrl_c_interrupts()
                    && self.input.has_typed_interrupt()
                {
                    return self.handle(Event::Key(Key::Char('\x03')));
                }
                self.drain_input()
            }
            Event::ContinueInput => {
                self.input_scheduled = false;
                if !self.completion_page_active()
                    && self.physical_ctrl_c_interrupts()
                    && self.input.has_typed_interrupt()
                {
                    return self.handle(Event::Key(Key::Char('\x03')));
                }
                self.drain_input()
            }
            Event::Resize { cols, rows } => {
                self.retained_file_report_output = None;
                if self.normal_interrupt_hint_visible() {
                    self.clear_message();
                }
                let changed = (self.cols, self.rows) != (cols, rows);
                if changed {
                    if self.option_report_clears_on_redraw() {
                        self.clear_message();
                    }
                    self.hide_completion_menu_for_resize();
                }
                if changed || self.completion_page_active() {
                    self.resize_completion_listing(cols, rows);
                }
                if self
                    .edit_file_report
                    .take()
                    .is_some_and(|report| self.message.as_ref() == Some(&report))
                {
                    self.message = None;
                }
                self.screen_geometry_generation = self.screen_geometry_generation.wrapping_add(1);
                self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
                self.unreported_move = None;
                self.resize_command_line_echo();
                let height_changed = self.rows != rows;
                self.cols = cols;
                self.rows = rows;
                if self.file_tree_width() == 0 {
                    self.focus_tree(false);
                }
                if height_changed {
                    self.reset_scroll_for_height();
                }
                if let Some(output) = self.history_output.as_mut() {
                    output.resize(cols, rows);
                }
                Vec::new()
            }
            Event::Timer(id) => {
                if let Some(effects) = self.mapping_timer(id) {
                    return effects;
                }
                // An arrow starts with Esc. Let the terminal decoder finish
                // the next key if its first byte arrived before the deadline.
                if self.pending_ctrl_x == Some(id)
                    && self.pending_escape.is_none()
                    && self.input.is_empty()
                {
                    self.pending_ctrl_x = None;
                    return self.decrement_after_ctrl_x();
                }
                if self.pending_escape == Some(id) {
                    self.pending_escape = None;
                    self.handle(Event::Key(Key::Escape))
                } else {
                    Vec::new()
                }
            }
            Event::ClipboardLost { request, clipboard } => self.lose_clipboard(request, clipboard),
            Event::ClipboardRead { request, result } => self.finish_clipboard_read(request, result),
            Event::ClipboardWritten { request, result } => {
                self.finish_clipboard_write(request, result)
            }
            Event::FileLoaded { request, result } => {
                self.finish_load(request, result, None, None, false)
            }
            Event::FileLoadedDiagnosed {
                request,
                loaded,
                empty_buffer,
                diagnostic,
                read_report,
            } => self.finish_load(
                request,
                Ok(loaded),
                Some(empty_buffer),
                Some(diagnostic),
                read_report,
            ),
            Event::StartupFileReadSkipped {
                request,
                diagnostic,
            } => self.finish_startup_read_skipped(request, diagnostic),
            Event::FileReadInitialized { request, format } => {
                self.initialize_file_read(request, format);
                Vec::new()
            }
            Event::FileWriteInitialized { request } => {
                self.initialize_file_write(request);
                Vec::new()
            }
            Event::FileLoadedConfigured {
                request,
                result,
                empty_buffer,
            } => self.finish_load(request, result, Some(empty_buffer), None, false),
            Event::OptionExpanded { request, result } => {
                self.finish_option_expansion(request, result)
            }
            Event::FilenameExpansionWarned {
                request,
                path,
                warning,
            } => self.finish_filename_warning(request, path, warning),
            Event::FilenameExpansionSkipped { request } => {
                self.finish_filename_result(request, Ok(None))
            }
            Event::FilenameResolved { request, result } => self.finish_filename(request, result),
            Event::FileSaved { request, result } => {
                self.finish_save(request, result.map_err(saving::SaveFailure::Io))
            }
            Event::FileWriteRefused {
                request,
                diagnostic,
            } => self.finish_save(request, Err(saving::SaveFailure::Refused(diagnostic))),
        }
    }
}
