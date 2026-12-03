//! The quickfix list: `errorformat` parsing, navigation and the commands
//! that fill it.

pub mod errorformat;

pub use errorformat::{ErrorFormat, QuickfixEntry, QuickfixFs, parse_lines, split_error_lines};

use crate::{BufferId, Editor, Effect, MessageLine, Pos, RequestId};
use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// Where an error list is read from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum QuickfixSource {
    /// An error file (`:cfile`, the output of `:make`/`:grep`).
    File {
        path: PathBuf,
        /// Delete the file after reading it (the temporary file of `:make`).
        remove: bool,
    },
    /// Lines of a buffer (`:cbuffer`).
    Lines(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VimgrepPath {
    File(PathBuf),
    Pattern(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vimgrep {
    pub pattern: rv_core::ByteText,
    pub paths: Vec<VimgrepPath>,
    pub all_matches: bool,
    pub limit: usize,
    pub magic: bool,
    pub ignore_case: bool,
    pub filename: Option<rv_core::KeywordSet>,
    pub file_matching: crate::FilenameExpansionOptions,
    pub file_options: crate::FileIoOptions,
    pub buffers: std::collections::HashMap<PathBuf, rv_core::Snapshot>,
}

/// One entry of the quickfix list, with its file turned into a buffer.
#[derive(Clone, Debug)]
pub(super) struct Item {
    buffer: Option<BufferId>,
    module: String,
    lnum: usize,
    end_lnum: usize,
    col: usize,
    end_col: usize,
    vcol: bool,
    utf16: bool,
    pattern: String,
    nr: i64,
    kind: u8,
    text: String,
    valid: bool,
}

impl Item {
    pub(super) fn from_entry(buffer: Option<BufferId>, entry: QuickfixEntry) -> Self {
        Self {
            buffer,
            module: entry.module,
            lnum: entry.lnum,
            end_lnum: entry.end_lnum,
            col: entry.col,
            end_col: entry.end_col,
            vcol: entry.vcol,
            utf16: false,
            pattern: entry.pattern,
            nr: entry.nr,
            kind: entry.kind,
            text: entry.text,
            valid: entry.valid,
        }
    }

    fn column_in(&self, buffer: &rv_core::Buffer, line: usize) -> usize {
        if !self.utf16 {
            return self.col;
        }
        let text = buffer.line(line).unwrap_or_default();
        let text = text.strip_suffix('\n').unwrap_or(&text);
        rv_core::decode_lsp_column(text, (self.col - 1) as u32, true) + 1
    }

    fn write_column(&self, line: &mut String) {
        line.push_str(&format!(" col {}", self.col));
        if self.utf16 {
            line.push_str(" (UTF-16)");
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QuickfixUpdate {
    Replace,
    Append,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum QuickfixProgram {
    Make,
    Grep,
    GrepAdd,
}

struct PendingRead {
    title: String,
    update: QuickfixUpdate,
    request: RequestId,
    jump: bool,
    force: bool,
    /// Read after `:make`/`:grep`; whether the buffer was written first.
    after_program: Option<bool>,
    vimgrep: Option<(rv_core::ByteText, crate::ExSilence)>,
}

struct PendingJump {
    opened_window: Option<crate::WindowId>,
    target: BufferId,
    index: usize,
    old_index: usize,
    origin: (BufferId, usize),
    after_program: Option<bool>,
}

/// A `:make` or `:grep` whose shell command is running.
struct PendingProgram {
    title: String,
    program: QuickfixProgram,
    command: std::ffi::OsString,
    temp: PathBuf,
    jump: bool,
    wrote: bool,
    previous_shell_command: Option<std::ffi::OsString>,
}

#[derive(Default)]
pub(crate) struct QuickfixState {
    pub(super) revision: u64,
    pending_program: Option<PendingProgram>,
    jump_after_program: Option<bool>,
    /// The next message output continues one on a cleared screen.
    pub(crate) blank_output_carry: bool,
    /// The `[Quickfix List]` buffer, once a quickfix window was opened.
    window_buffer: Option<BufferId>,
    temp_directory: Option<PathBuf>,
    temp_counter: u64,
    current: QuickfixList,
    older: Vec<QuickfixList>,
    newer: Vec<QuickfixList>,
    pending_read: Option<PendingRead>,
    pending_jump: Option<PendingJump>,
}

#[derive(Default)]
struct QuickfixList {
    title: Option<String>,
    items: Vec<Item>,
    /// 1-based index of the current entry; 0 when the list is empty.
    index: usize,
    nonevalid: bool,
}

impl QuickfixList {
    fn summary(&self, number: usize, total: usize, prefix: &str) -> String {
        let text = format!(
            "{prefix}error list {number} of {total}; {} errors",
            self.items.len()
        );
        format!("{text:<34}{}", self.title.as_deref().unwrap_or_default())
    }
}

/// How `:cc`, `:cnext` and friends move through the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickfixMove {
    /// `:cc N` (0: the current entry), `:crewind`, `:cfirst`, `:clast`.
    Number(usize),
    Next,
    Previous,
    NextFile,
    PreviousFile,
}

pub const E42: &str = "E42: No Errors";
pub const E553: &str = "E553: No more items";

#[derive(Clone, Copy)]
pub enum QuickfixDirection {
    Above,
    Below,
    Before,
    After,
}

impl QuickfixState {
    pub(super) fn has_lists(&self) -> bool {
        self.current.title.is_some()
    }

    pub(super) fn replace_buffer(&mut self, displaced: BufferId, replacement: BufferId) {
        for list in self
            .older
            .iter_mut()
            .chain([&mut self.current])
            .chain(&mut self.newer)
        {
            for item in &mut list.items {
                if item.buffer == Some(displaced) {
                    item.buffer = Some(replacement);
                }
            }
        }
    }

    pub(crate) fn read_pending(&self) -> bool {
        self.pending_read.is_some()
    }
}

fn type_label(kind: u8, nr: i64) -> String {
    let label = match kind {
        b'W' | b'w' => " warning".to_owned(),
        b'I' | b'i' => " info".to_owned(),
        b'N' | b'n' => " note".to_owned(),
        b'E' | b'e' => " error".to_owned(),
        0 if nr > 0 => " error".to_owned(),
        0 | 1 => String::new(),
        c => format!(" {}", char::from(c)),
    };
    if nr <= 0 {
        label
    } else {
        format!("{label} {nr:3}")
    }
}

/// Vim's `qf_fmt_text()`: a newline and the blanks after it become one space.
fn format_text(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            out.push(' ');
            while chars
                .next_if(|&c| c == ' ' || c == '\t' || c == '\n')
                .is_some()
            {}
        } else {
            out.push(c);
        }
    }
    out
}

fn skip_white(text: &str) -> &str {
    text.trim_start_matches([' ', '\t'])
}

impl Editor {
    /// The private directory for temporary files (Vim's `vim_tempname()`),
    /// created by the host.
    pub fn set_temp_directory(&mut self, directory: PathBuf) {
        self.quickfix.temp_directory = Some(directory);
    }

    /// The command line `:make`/`:grep` would run for `arguments`: the
    /// program option with `$*` replaced, or followed by a space and the
    /// arguments (Vim's `replace_makeprg()`).
    pub fn quickfix_program_text(&self, grep: bool, arguments: &str) -> String {
        let program = self.quickfix_option(if grep { "grepprg" } else { "makeprg" });
        let arguments = skip_white(arguments);
        if program.contains("$*") {
            program.replace("$*", arguments)
        } else {
            format!("{program} {arguments}")
        }
    }

    /// Run `:make`/`:grep` with its expanded command line: through the
    /// shell with 'shellpipe' into a temporary file, then read the file with
    /// 'errorformat' (or 'grepformat') and, without `!`, jump to the first
    /// entry (Vim's `ex_make()`).
    pub fn run_quickfix_program(
        &mut self,
        grep: bool,
        command: &std::ffi::OsStr,
        force: bool,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        let program = if grep {
            QuickfixProgram::Grep
        } else {
            QuickfixProgram::Make
        };
        self.run_quickfix_tool(program, command, force, silence)
    }

    pub fn run_quickfix_tool(
        &mut self,
        program: QuickfixProgram,
        command: &std::ffi::OsStr,
        force: bool,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let directory = self
            .quickfix
            .temp_directory
            .clone()
            .ok_or("E482: Can't create file for the error list")?;
        self.quickfix.temp_counter += 1;
        let temp = directory.join(self.quickfix.temp_counter.to_string());
        let mut full = command.as_bytes().to_vec();
        let pipe = self.quickfix_option("shellpipe");
        if !pipe.is_empty() {
            let temp_bytes = temp.as_os_str().as_bytes();
            let mut placeholder = None;
            let bytes = pipe.as_bytes();
            let mut at = 0;
            while at < bytes.len() {
                if bytes[at] == b'%' && bytes.get(at + 1) == Some(&b's') {
                    placeholder = Some(at);
                    break;
                }
                at += if bytes[at] == b'%' && bytes.get(at + 1) == Some(&b'%') {
                    2
                } else {
                    1
                };
            }
            if let Some(at) = placeholder {
                full.push(b' ');
                full.extend(bytes[..at].to_vec().replace_percent());
                full.extend_from_slice(temp_bytes);
                full.extend(bytes[at + 2..].to_vec().replace_percent());
            } else {
                full.push(b' ');
                full.extend_from_slice(bytes);
                full.push(b' ');
                full.extend_from_slice(temp_bytes);
            }
        }
        let title = format!(":{}", command.to_string_lossy());
        let command = std::ffi::OsString::from_vec(full);
        // `:make` runs its command as is; `start_shell()` would replace `!`
        // with the previous command, so quote each one.
        let mut quoted = Vec::new();
        for &byte in command.as_bytes() {
            if byte == b'!' {
                quoted.push(b'\\');
            }
            quoted.push(byte);
        }
        let wrote = self.is_modified()
            && (self.autowrite_all()
                || self.option("autowrite") == Some(&crate::OptionValue::Bool(true)));
        self.quickfix.pending_program = Some(PendingProgram {
            title,
            program,
            command: command.clone(),
            temp,
            jump: !force,
            wrote,
            previous_shell_command: self.last_shell_command.clone(),
        });
        let result = self.execute_shell_os_with_silence(
            &std::ffi::OsString::from_vec(quoted),
            None,
            silence,
        );
        if result.is_err() {
            self.quickfix.pending_program = None;
        }
        result
    }

    /// Called when a plain shell command finished: read the error list of a
    /// `:make`/`:grep` that ran it.
    pub(super) fn finish_quickfix_program(&mut self) -> Vec<Effect> {
        let Some(program) = self.quickfix.pending_program.as_ref() else {
            return Vec::new();
        };
        if self.last_shell_command.as_ref() != Some(&program.command) {
            return Vec::new();
        }
        let program = self.quickfix.pending_program.take().expect("program");
        self.last_shell_command = program.previous_shell_command;
        let effects = self
            .read_named_quickfix(
                program.title,
                QuickfixSource::File {
                    path: program.temp,
                    remove: true,
                },
                if program.program != QuickfixProgram::Make {
                    "grepformat"
                } else {
                    "errorformat"
                },
                program.jump,
                false,
                if program.program == QuickfixProgram::GrepAdd {
                    QuickfixUpdate::Append
                } else {
                    QuickfixUpdate::Replace
                },
            )
            .unwrap_or_default();
        if let Some(pending) = self.quickfix.pending_read.as_mut() {
            pending.after_program = Some(program.wrote);
        }
        effects
    }

    fn quickfix_option(&self, name: &str) -> String {
        match self.option(name) {
            Some(crate::OptionValue::Str(value)) => value.to_string_lossy().into_owned(),
            _ => String::new(),
        }
    }

    /// Start reading an error list. With `jump` the first entry is shown
    /// when the list arrives (`:cfile`, `:cbuffer`, `:make`).
    pub fn read_quickfix(
        &mut self,
        source: QuickfixSource,
        format_option: &str,
        jump: bool,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        self.read_quickfix_with_update(source, format_option, jump, force, QuickfixUpdate::Replace)
    }

    pub fn read_quickfix_with_update(
        &mut self,
        source: QuickfixSource,
        format_option: &str,
        jump: bool,
        force: bool,
        update: QuickfixUpdate,
    ) -> Result<Vec<Effect>, String> {
        let title = match &source {
            QuickfixSource::File { path, .. } => format!(":cfile {}", path.display()),
            QuickfixSource::Lines(_) => ":cbuffer".to_owned(),
        };
        self.read_named_quickfix(title, source, format_option, jump, force, update)
    }

    pub fn read_named_quickfix(
        &mut self,
        title: String,
        source: QuickfixSource,
        format_option: &str,
        jump: bool,
        force: bool,
        update: QuickfixUpdate,
    ) -> Result<Vec<Effect>, String> {
        let request = self.begin_quickfix_read(title, update, jump, force, None)?;
        Ok(vec![Effect::ReadQuickfix {
            request,
            source,
            errorformat: self.quickfix_option(format_option),
            isfname: self.quickfix_option("isfname"),
            directory: self.working_directory.clone().unwrap_or_default(),
        }])
    }

    pub fn start_vimgrep(
        &mut self,
        title: String,
        query: Vimgrep,
        jump: bool,
        force: bool,
        update: QuickfixUpdate,
    ) -> Result<Vec<Effect>, String> {
        let options = (query.pattern.clone(), self.ex_silence());
        let request = self.begin_quickfix_read(title, update, jump, force, Some(options))?;
        Ok(vec![Effect::SearchQuickfix {
            request,
            query: Box::new(query),
            directory: self.working_directory.clone().unwrap_or_default(),
        }])
    }

    fn begin_quickfix_read(
        &mut self,
        title: String,
        update: QuickfixUpdate,
        jump: bool,
        force: bool,
        vimgrep: Option<(rv_core::ByteText, crate::ExSilence)>,
    ) -> Result<RequestId, String> {
        if self.quickfix.pending_read.is_some() {
            return Err("前のコマンドの完了をお待ちください".into());
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = RequestId(self.next_request);
        self.quickfix.pending_read = Some(PendingRead {
            title,
            update,
            request,
            jump,
            force,
            after_program: None,
            vimgrep,
        });
        Ok(request)
    }

    pub fn vimgrep_query(
        &self,
        pattern: rv_core::ByteText,
        paths: Vec<VimgrepPath>,
        all_matches: bool,
        limit: usize,
    ) -> Result<Vimgrep, String> {
        let (pattern, magic) = if pattern.is_empty() {
            (
                self.search_pattern
                    .clone()
                    .ok_or("E35: No previous regular expression")?,
                self.search_pattern_magic,
            )
        } else {
            (pattern, self.magic())
        };
        let directory = self
            .working_directory
            .as_deref()
            .unwrap_or_else(|| std::path::Path::new(""));
        let buffers = self
            .buffer_names
            .iter()
            .map(|(&id, path)| (path, id))
            .chain(self.buffer_full_names.iter().map(|(&id, path)| (path, id)))
            .chain(self.buffer_aliases.iter().map(|(path, &id)| (path, id)))
            .filter(|(_, id)| self.files.contains_key(id) || self.buffers[*id].version() != 0)
            .map(|(path, id)| {
                (
                    normalize(&directory.join(path)),
                    self.buffers[id].snapshot(),
                )
            })
            .collect();
        let mut file_options = crate::FileIoOptions::default();
        self.configure_file_formats(&mut file_options, None);
        self.configure_file_encodings(&mut file_options, None);
        Ok(Vimgrep {
            pattern,
            paths,
            all_matches,
            limit,
            magic,
            ignore_case: self.option("ignorecase") == Some(&crate::OptionValue::Bool(true)),
            filename: rv_core::KeywordSet::parse_isfname(&self.quickfix_option("isfname")).ok(),
            file_matching: crate::FilenameExpansionOptions {
                fileignorecase: self.fileignorecase(),
                wildignorecase: self.option("wildignorecase")
                    == Some(&crate::OptionValue::Bool(true)),
                wildignore: self.quickfix_option("wildignore").into(),
                suffixes: self.quickfix_option("suffixes").into(),
                filename_characters: self.filename_characters(),
            },
            file_options,
            buffers,
        })
    }

    pub(super) fn cancel_vimgrep(&mut self) -> Option<Effect> {
        let pending = self.quickfix.pending_read.as_ref()?;
        pending.vimgrep.as_ref()?;
        let request = pending.request;
        self.quickfix.pending_read = None;
        Some(Effect::CancelFilename { request })
    }

    pub(super) fn report_vimgrep_progress(&mut self, request: RequestId, path: PathBuf) {
        if self.quickfix.pending_read.as_ref().is_some_and(|pending| {
            pending.request == request
                && pending
                    .vimgrep
                    .as_ref()
                    .is_some_and(|(_, silence)| *silence == crate::ExSilence::Inherit)
        }) {
            self.report_text_cursor_message(path.to_string_lossy().into_owned());
        }
    }

    pub fn quickfix_read_request(&self) -> Option<RequestId> {
        self.quickfix
            .pending_read
            .as_ref()
            .map(|pending| pending.request)
    }

    /// Run the rest of an Ex line after the error list has been read.
    pub fn defer_ex_after_quickfix(
        &mut self,
        request: RequestId,
        command: rv_core::ByteText,
    ) -> Result<(), String> {
        if self.quickfix_read_request() != Some(request) {
            return Err("Exの継続をquickfix要求へ結び付けられません".into());
        }
        self.defer_ex_after_request(request, command)
    }

    pub(super) fn finish_quickfix_read(
        &mut self,
        request: RequestId,
        result: Result<Vec<QuickfixEntry>, String>,
    ) -> Vec<Effect> {
        if self
            .quickfix
            .pending_read
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self.quickfix.pending_read.take().expect("pending read");
        let silence = pending
            .vimgrep
            .as_ref()
            .map_or(self.ex_silence(), |(_, silence)| *silence);
        let result = result.and_then(|entries| {
            self.update_quickfix_list(entries, pending.update, pending.title);
            if self.quickfix.current.items.is_empty() {
                return match &pending.vimgrep {
                    Some((pattern, _)) => Err(format!("E480: No match: {}", pattern.as_str())),
                    None => Ok(Vec::new()),
                };
            }
            if !pending.jump {
                return Ok(Vec::new());
            }
            self.quickfix.jump_after_program = pending.after_program;
            let jump = self.with_ex_silence(silence, |editor| {
                editor.quickfix_jump(QuickfixMove::Number(0), pending.force)
            });
            self.quickfix.jump_after_program = None;
            match jump {
                Err(message) if pending.vimgrep.is_none() => {
                    self.report_text_cursor_message(message);
                    Ok(Vec::new())
                }
                result => result,
            }
        });
        let (effects, succeeded) = match result {
            Ok(effects) => (effects, true),
            Err(message) => {
                let suppressed =
                    pending.vimgrep.is_some() && silence == crate::ExSilence::MessagesAndErrors;
                if !suppressed && !message.is_empty() {
                    self.report_text_cursor_message(message);
                }
                (Vec::new(), suppressed)
            }
        };
        if let Some(load) = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                Some(*request)
            }
            Effect::SaveFile { request, .. } if pending.vimgrep.is_some() => Some(*request),
            _ => None,
        }) {
            self.transfer_ex_after_autowrite(request, load);
            return effects;
        }
        let output = (pending.vimgrep.is_some()
            && succeeded
            && !pending.jump
            && silence == crate::ExSilence::Inherit)
            .then(|| crate::ex::FileContinuationOutput {
                lines: Vec::new(),
                background: crate::history_output::HistoryBackground::capture(self),
                retain_previous_message: true,
                scroll: None,
            });
        let mut effects = self.finish_ex_io_with_output(request, succeeded, effects, output);
        effects.extend(self.drain_input());
        effects
    }

    fn update_quickfix_list(
        &mut self,
        entries: Vec<QuickfixEntry>,
        update: QuickfixUpdate,
        title: String,
    ) {
        let mut items = Vec::with_capacity(entries.len());
        for mut entry in entries {
            let buffer = entry
                .filename
                .take()
                .map(|name| self.quickfix_file_buffer(&name));
            items.push(Item::from_entry(buffer, entry));
        }
        self.install_quickfix_items(items, update, title);
    }

    fn quickfix_file_buffer(&mut self, name: &Path) -> BufferId {
        let name = normalize(name);
        let path = self
            .working_directory
            .as_ref()
            .and_then(|directory| name.strip_prefix(directory).ok())
            .unwrap_or(&name);
        self.find_named_buffer(path).unwrap_or_else(|| {
            let id = self.name_buffer(path.to_path_buf());
            self.unlisted_buffers.insert(id);
            id
        })
    }

    pub(super) fn install_lsp_locations<'a>(
        &mut self,
        locations: impl IntoIterator<Item = (rv_core::LspLocation, Cow<'a, str>)>,
        title: String,
    ) -> bool {
        let mut files = std::collections::HashMap::new();
        let mut seen = std::collections::HashSet::new();
        let mut items = Vec::new();
        for (location, label) in locations {
            let buffer = *files.entry(location.uri).or_insert_with_key(|uri| {
                rv_core::file_path_from_uri(uri).map(|path| self.quickfix_file_buffer(&path))
            });
            let Some(buffer) = buffer else { continue };
            if seen.insert((buffer, location.line, location.character, label.clone())) {
                let mut item = Item::from_entry(
                    Some(buffer),
                    QuickfixEntry {
                        lnum: location.line as usize + 1,
                        col: location.character as usize + 1,
                        text: label.into_owned(),
                        valid: true,
                        ..Default::default()
                    },
                );
                item.utf16 = location.utf16;
                items.push(item);
            }
        }
        if items.is_empty() {
            return false;
        }
        self.install_quickfix_items(items, QuickfixUpdate::Replace, title);
        true
    }

    pub fn filter_quickfix(
        &mut self,
        argument: rv_core::ByteText,
        exclude: bool,
    ) -> Result<(), String> {
        let text = argument.as_str();
        let Some(first) = text.chars().next() else {
            return Err("E471: Argument required".into());
        };
        let pattern = if matches!(first, '/' | '\'' | '"') && text.ends_with(first) {
            if text.len() <= 2 {
                let Some(previous) = self.search_pattern.clone() else {
                    return Ok(());
                };
                previous
            } else {
                argument.slice(1..text.len() - 1)
            }
        } else {
            argument
        };
        let regex = rv_regex::Regex::compile_string_text(&pattern, Default::default())
            .map_err(|error| error.to_string())?;
        let matches = |text: rv_core::ByteText| -> Result<bool, String> {
            let empty = text.is_empty();
            let snapshot = rv_core::Buffer::with_empty_buffer(text, empty).snapshot();
            regex
                .find(&snapshot, 0, None)
                .map(|found| found.is_some())
                .map_err(|error| error.to_string())
        };
        let mut items = Vec::new();
        let mut filenames = std::collections::HashMap::new();
        for item in &self.quickfix.current.items {
            let buffer = item.buffer.or(self.windows[self.active_window].alternate);
            let name_matches = match filenames.entry(buffer) {
                std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    let name = buffer.and_then(|id| {
                        self.buffer_names
                            .get(&id)
                            .map(PathBuf::as_path)
                            .or_else(|| self.startup_buffer_name(id))
                    });
                    let bytes = name.map_or(&[][..], |path| path.as_os_str().as_encoded_bytes());
                    *entry.insert(matches(rv_core::ByteText::from_bytes(bytes))?)
                }
            };
            if (name_matches || matches(item.text.as_str().into())?) != exclude {
                items.push(item.clone());
            }
        }
        let bang = if exclude { "!" } else { "" };
        let title = format!(":Cfilter{bang} /{}/", pattern.as_str());
        self.install_quickfix_items(items, QuickfixUpdate::Replace, title);
        Ok(())
    }

    pub(super) fn install_quickfix_items(
        &mut self,
        items: Vec<Item>,
        update: QuickfixUpdate,
        title: String,
    ) {
        if update == QuickfixUpdate::Replace && self.quickfix.current.title.is_some() {
            self.quickfix.newer.clear();
            self.quickfix
                .older
                .push(std::mem::take(&mut self.quickfix.current));
            if self.quickfix.older.len() == 10 {
                self.quickfix.older.remove(0);
            }
        }
        self.quickfix.current.title.get_or_insert(title);
        let first_valid = items.iter().position(|item| item.valid);
        let extending = update == QuickfixUpdate::Append && !self.quickfix.current.items.is_empty();
        if extending {
            if items.is_empty() {
                return;
            }
            self.quickfix.current.nonevalid &= first_valid.is_none();
            self.quickfix.current.items.extend(items);
        } else {
            self.quickfix.current.nonevalid = first_valid.is_none();
            self.quickfix.current.index = if items.is_empty() {
                0
            } else {
                first_valid.map_or(1, |at| at + 1)
            };
            self.quickfix.current.items = items;
        }
        self.quickfix.revision += 1;
        self.quickfix.pending_jump = None;
        self.refresh_quickfix_buffer();
        if extending && self.quickfix.window_buffer.is_some() {
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        } else if !extending {
            self.sync_quickfix_windows();
        }
    }

    pub fn list_quickfix_history(&mut self, output: &mut Vec<MessageLine>) {
        let initial = output.len();
        let total = self.quickfix_history_len();
        if total == 0 {
            output.push("No entries".to_owned().into());
        } else {
            let lists = self
                .quickfix
                .older
                .iter()
                .chain(std::iter::once(&self.quickfix.current))
                .chain(self.quickfix.newer.iter().rev());
            for (index, list) in lists.enumerate() {
                let prefix = if index == self.quickfix.older.len() {
                    "> "
                } else {
                    "  "
                };
                let text = list.summary(index + 1, total, prefix);
                output.push(crate::format_native_message(text.as_bytes(), false));
            }
        }
        self.show_print_output(output.clone(), self.cursor(), initial != 0);
    }

    fn quickfix_history_len(&self) -> usize {
        self.quickfix.older.len()
            + self.quickfix.newer.len()
            + usize::from(self.quickfix.current.title.is_some())
    }

    pub fn select_quickfix_history(&mut self, number: usize) -> Result<String, String> {
        let total = self.quickfix_history_len();
        if !(1..=total).contains(&number) {
            return Err("E16: Invalid range".into());
        }
        let state = &mut self.quickfix;
        if state.older.len() + 1 != number {
            state.revision += 1;
        }
        while state.older.len() + 1 != number {
            let (from, to) = if number <= state.older.len() {
                (&mut state.older, &mut state.newer)
            } else {
                (&mut state.newer, &mut state.older)
            };
            to.push(std::mem::replace(
                &mut state.current,
                from.pop().expect("existing list"),
            ));
        }
        let message = state.current.summary(number, total, "");
        state.pending_jump = None;
        self.refresh_quickfix_buffer();
        self.sync_quickfix_windows();
        Ok(message)
    }

    pub fn step_quickfix_history(&mut self, newer: bool, count: usize) -> Result<String, String> {
        let current = self.quickfix.older.len() + 1;
        let available = if newer {
            self.quickfix.newer.len()
        } else {
            self.quickfix.older.len()
        };
        let steps = count.min(available);
        let result = self.select_quickfix_history(if newer {
            current + steps
        } else {
            current - steps
        });
        if steps < count {
            return Err(if newer {
                "E381: At top of quickfix stack"
            } else {
                "E380: At bottom of quickfix stack"
            }
            .into());
        }
        result
    }

    /// `:cc`, `:cnext`, `:cprevious`, `:cnfile`, `:cpfile`, ... (`qf_jump()`).
    pub fn quickfix_jump(
        &mut self,
        movement: QuickfixMove,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        if self.quickfix.current.items.is_empty() {
            return Err(E42.into());
        }
        let old_index = self.quickfix.current.index;
        let index = match movement {
            QuickfixMove::Number(0) => old_index,
            QuickfixMove::Number(number) => number.clamp(1, self.quickfix.current.items.len()),
            QuickfixMove::Next | QuickfixMove::NextFile => {
                self.nth_valid_entry(1, true, movement == QuickfixMove::NextFile)?
            }
            QuickfixMove::Previous | QuickfixMove::PreviousFile => {
                self.nth_valid_entry(1, false, movement == QuickfixMove::PreviousFile)?
            }
        };
        self.quickfix_jump_to(index, old_index, force)
    }

    /// `:cnext N` and friends: `count` steps, stopping early without an
    /// error once at least one step was taken (`get_nth_valid_entry()`).
    pub fn quickfix_step(
        &mut self,
        movement: QuickfixMove,
        count: usize,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        if self.quickfix.current.items.is_empty() {
            return Err(E42.into());
        }
        let (forward, file) = match movement {
            QuickfixMove::Number(_) => return self.quickfix_jump(movement, force),
            QuickfixMove::Next => (true, false),
            QuickfixMove::NextFile => (true, true),
            QuickfixMove::Previous => (false, false),
            QuickfixMove::PreviousFile => (false, true),
        };
        let old_index = self.quickfix.current.index;
        let index = self.nth_valid_entry(count.max(1), forward, file)?;
        self.quickfix_jump_to(index, old_index, force)
    }

    pub fn quickfix_from_cursor(
        &mut self,
        direction: QuickfixDirection,
        count: usize,
    ) -> Result<Vec<Effect>, String> {
        let window = &self.windows[self.active_window];
        let by_line = matches!(
            direction,
            QuickfixDirection::Above | QuickfixDirection::Below
        );
        let forward = matches!(
            direction,
            QuickfixDirection::Below | QuickfixDirection::After
        );
        let cursor = (
            window.cursor.line + 1,
            if by_line { 0 } else { window.cursor.byte + 1 },
        );
        let mut locations = Vec::new();
        let mut has_location = false;
        for (index, item) in self.quickfix.current.items.iter().enumerate() {
            if !item.valid || item.buffer != Some(window.buffer) || item.lnum == 0 {
                continue;
            }
            has_location = true;
            let position = (
                item.lnum,
                if by_line {
                    0
                } else {
                    item.column_in(self.buffer(), item.lnum - 1)
                },
            );
            if (forward && position > cursor) || (!forward && position < cursor) {
                locations.push((position, index + 1));
            }
        }
        if locations.is_empty() {
            return Err(if has_location { E553 } else { E42 }.into());
        }
        locations.sort_unstable();
        if by_line {
            locations.dedup_by_key(|entry| entry.0);
        }
        let steps = count.clamp(1, locations.len());
        let offset = if forward {
            steps - 1
        } else {
            locations.len() - steps
        };
        self.quickfix_jump_to(locations[offset].1, self.quickfix.current.index, false)
    }

    fn nth_valid_entry(&self, count: usize, forward: bool, file: bool) -> Result<usize, String> {
        let items = &self.quickfix.current.items;
        let mut index = self.quickfix.current.index;
        for step in 0..count {
            let old_buffer = items[index - 1].buffer;
            let mut at = index;
            let found = loop {
                if forward {
                    if at == items.len() {
                        break None;
                    }
                    at += 1;
                } else {
                    if at == 1 {
                        break None;
                    }
                    at -= 1;
                }
                let item = &items[at - 1];
                if (!self.quickfix.current.nonevalid && !item.valid)
                    || (file && item.buffer == old_buffer)
                {
                    continue;
                }
                break Some(at);
            };
            match found {
                Some(at) => index = at,
                None if step == 0 => return Err(E553.into()),
                None => break,
            }
        }
        Ok(index)
    }

    fn quickfix_jump_to(
        &mut self,
        index: usize,
        old_index: usize,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        let item = self.quickfix.current.items[index - 1].clone();
        let mut opened_window = None;
        if self.is_quickfix_buffer(self.windows[self.active_window].buffer) {
            // Without a file there is nowhere to go, but the index moves.
            if item.buffer.is_none() {
                self.quickfix.current.index = index;
                self.sync_quickfix_windows();
                return Ok(Vec::new());
            }
            opened_window = self.leave_quickfix_window()?;
        }
        let window = self.active_window;
        let current = self.windows[window].buffer;
        self.quickfix.current.index = index;
        let jump = PendingJump {
            opened_window,
            target: item.buffer.unwrap_or(current),
            index,
            old_index,
            origin: (current, self.windows[window].cursor.line),
            after_program: self.quickfix.jump_after_program,
        };
        if let Some(target) = item.buffer.filter(|&target| target != current) {
            match self.quickfix_switch_buffer(target, force) {
                Ok(effects) => {
                    self.quickfix.pending_jump = Some(jump);
                    self.settle_quickfix_jump();
                    return Ok(effects);
                }
                Err(message) => {
                    if let Some(window) = opened_window {
                        self.close_window_preserving_changes(window);
                    }
                    self.quickfix.current.index = old_index;
                    return Err(message);
                }
            }
        }
        self.set_pcmark();
        self.quickfix.pending_jump = Some(jump);
        self.settle_quickfix_jump();
        Ok(Vec::new())
    }

    /// Vim's `getfile()` for a quickfix jump: with `!` the changes of the
    /// current buffer are discarded unless 'hidden' keeps it.
    fn quickfix_switch_buffer(
        &mut self,
        target: BufferId,
        force: bool,
    ) -> Result<Vec<Effect>, String> {
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        let silence = crate::ExSilence::Inherit.with_parent(self.ex_silence());
        let discard =
            self.is_modified() && !self.current_buffer_is_shared() && !self.keep_hidden_buffers();
        if discard && !force {
            return self.switch_buffer(target, false, silence, None);
        }
        if matches!(self.mode, crate::Mode::Visual { .. }) {
            self.leave_visual();
        }
        let effects = self.enter_buffer_discarding(target, silence, discard)?;
        Ok(self.configure_file_effects(effects, crate::FileIoOptions::default()))
    }

    /// Finish a jump once its buffer is shown: place the cursor like
    /// `qf_jump_goto_line()` and print `(N of M): text`.
    pub(super) fn settle_quickfix_jump(&mut self) {
        if self.history_output.is_none() && !self.command_is_pending() {
            self.quickfix.blank_output_carry = false;
        }
        let Some(jump) = self.quickfix.pending_jump.as_ref() else {
            return;
        };
        let current = self.windows[self.active_window].buffer;
        if current != jump.target {
            if self.pending_load.is_none() && self.pending_save.is_none() {
                // The switch failed (or was refused after an autowrite).
                if self.quickfix.current.index == jump.index {
                    self.quickfix.current.index = jump.old_index;
                }
                let opened = jump.opened_window;
                self.quickfix.pending_jump = None;
                if opened == Some(self.active_window)
                    && self.is_quickfix_buffer(current)
                    && self.current_buffer_is_shared()
                {
                    self.close_window_preserving_changes(self.active_window);
                }
            }
            return;
        }
        if self.pending_load.is_some() {
            return;
        }
        let jump = self.quickfix.pending_jump.take().expect("pending jump");
        let Some(item) = self.quickfix.current.items.get(jump.index - 1).cloned() else {
            return;
        };
        self.relist_buffer(jump.target);
        self.quickfix_goto_line(&item);
        if !self.quickfix_windows().is_empty() {
            if jump.index != jump.old_index {
                self.sync_quickfix_windows();
            }
            return;
        }
        let total = self.quickfix.current.items.len();
        let message = format!(
            "({} of {}){}: {}",
            jump.index,
            total,
            type_label(item.kind, item.nr),
            format_text(skip_white(&item.text))
        );
        let display = crate::format_native_message(message.as_bytes(), false)
            .display()
            .to_owned();
        let display = if self.short_message(b'T') {
            let room = usize::from(self.message_footer_columns().saturating_sub(1));
            crate::native_message::truncate_native_message(
                display.as_bytes(),
                room,
                self.ambiwidth(),
            )
            .as_str()
            .to_owned()
        } else {
            display
        };
        // After the shell output of :make, Vim has not redrawn the screen
        // yet when the cursor stays put (the message scrolls) or when the
        // autowrite report scrolled before the command: the message then
        // waits for Enter below the cleared screen.
        let moved = (current, self.windows[self.active_window].cursor.line) != jump.origin;
        // Commands after it on the line add their output below it.
        let continued = self.input.has_ex_continuation();
        if let Some(wrote) = jump.after_program
            && (wrote || !moved || continued)
        {
            self.show_message_output(vec![display]);
            if let Some(output) = self.history_output.as_mut() {
                output.ends_on_blank_screen = true;
                output.continuing_ex_output = continued;
            }
        } else {
            self.report_text_cursor_message(display);
        }
    }

    fn quickfix_goto_line(&mut self, item: &Item) {
        self.clear_ex_line_context();
        let buffer = self.buffer();
        if !item.pattern.is_empty() {
            let options = rv_regex::CompileOptions {
                ignore_case: self.option("ignorecase") == Some(&crate::OptionValue::Bool(true)),
                smart_case: self.option("smartcase") == Some(&crate::OptionValue::Bool(true)),
                ..Default::default()
            };
            if let Ok(regex) = rv_regex::Regex::compile(&item.pattern, options)
                && let Ok(Some(found)) = regex.find(&buffer.snapshot(), 0, None)
            {
                let pos = buffer.byte_to_pos(found.range.start).unwrap_or_default();
                self.set_cursor(pos);
                self.windows[self.active_window].desired_column = None;
                self.clamp_normal_cursor();
            }
            return;
        }
        let mut line = self.windows[self.active_window].cursor.line;
        if item.lnum > 0 {
            line = item.lnum.min(buffer.line_count()) - 1;
        }
        if item.col > 0 {
            if item.vcol {
                self.set_cursor(Pos { line, byte: 0 });
                self.execute_motion(
                    crate::Motion::Column,
                    Some(u32::try_from(item.col).unwrap_or(u32::MAX)),
                );
            } else {
                let len = buffer.line_content(line).map_or(0, |text| text.len_bytes());
                let byte = (item.column_in(buffer, line) - 1).min(len);
                let pos = buffer.editing_floor_pos(Pos { line, byte });
                self.set_cursor(pos);
            }
            self.windows[self.active_window].desired_column = None;
            self.clamp_normal_cursor();
        } else {
            self.first_non_blank(line);
        }
    }

    /// `:clist[!] [range]`.
    pub fn list_quickfix(
        &mut self,
        arguments: &str,
        all: bool,
        output: &mut Vec<MessageLine>,
    ) -> Result<(), String> {
        if self.quickfix.current.items.is_empty() {
            return Err(E42.into());
        }
        let initial = output.len();
        let total = i64::try_from(self.quickfix.current.items.len()).unwrap_or(i64::MAX);
        let mut rest = skip_white(arguments);
        let plus = rest.starts_with('+');
        if plus {
            rest = &rest[1..];
        }
        let (mut first, mut last) = (1i64, -1i64);
        let trailing = || format!("E488: Trailing characters: {arguments}");
        if !list_range(&mut rest, &mut first, &mut last) || !rest.is_empty() {
            return Err(trailing());
        }
        if plus {
            let current = i64::try_from(self.quickfix.current.index).unwrap_or(i64::MAX);
            last = current + first;
            first = current;
        } else {
            if first < 0 {
                first = if -first > total { 0 } else { first + total + 1 };
            }
            if last < 0 {
                last = if -last > total { 0 } else { last + total + 1 };
            }
        }
        let all = all || self.quickfix.current.nonevalid;
        // Every entry starts on a new line, so the typed command stays
        // visible above the listing (as for `:set all`).
        if output.is_empty()
            && !self.global_is_active()
            && self.input_context().is_some()
            && let Some(echo) = self.take_option_listing_echo()
        {
            output.push(echo);
        }
        let echo_lines = output.len();
        for (at, item) in self.quickfix.current.items.iter().enumerate() {
            let number = i64::try_from(at + 1).unwrap_or(i64::MAX);
            if !(item.valid || all) || number < first || number > last {
                continue;
            }
            let name = item.buffer.and_then(|buffer| {
                self.buffer_number(buffer)
                    .and_then(|number| self.buffer_name_by_number(number))
                    .map(|path| {
                        self.format_status_file_name(Some(path))
                            .to_string_lossy()
                            .into_owned()
                    })
            });
            let mut line = if !item.module.is_empty() {
                format!("{number:2} {}", item.module)
            } else if let Some(name) = &name {
                format!("{number:2} {name}")
            } else {
                format!("{number:2}")
            };
            if item.lnum != 0 {
                line.push(':');
                line.push_str(&item.lnum.to_string());
                if item.end_lnum > 0 && item.lnum != item.end_lnum {
                    line.push_str(&format!("-{}", item.end_lnum));
                }
                if item.col > 0 {
                    item.write_column(&mut line);
                    if item.end_col > 0 && item.col != item.end_col {
                        line.push_str(&format!("-{}", item.end_col));
                    }
                }
            }
            line.push_str(&type_label(item.kind, item.nr));
            line.push(':');
            if !item.pattern.is_empty() {
                line.push_str(&format_text(&item.pattern));
                line.push(':');
            }
            line.push(' ');
            let text = if name.is_some() || item.lnum != 0 {
                skip_white(&item.text)
            } else {
                &item.text
            };
            line.push_str(&format_text(text));
            let display = crate::format_native_message(line.as_bytes(), false)
                .display()
                .to_owned();
            output.push(MessageLine::new(line.into_bytes(), display));
        }
        if output.len() > echo_lines {
            self.show_print_output(output.clone(), self.cursor(), initial != 0);
        } else {
            output.truncate(initial);
        }
        Ok(())
    }

    pub fn quickfix_index(&self) -> usize {
        self.quickfix.current.index
    }

    pub(super) fn adjust_quickfix_lines(
        &mut self,
        buffer: BufferId,
        changes: &[rv_core::LineChanges],
    ) {
        if changes.is_empty() {
            return;
        }
        let adjust = |list: &mut QuickfixList| {
            let mut changed = false;
            for item in &mut list.items {
                if item.buffer != Some(buffer) {
                    continue;
                }
                let old = (item.lnum, item.end_lnum);
                for change in changes {
                    // Vim keeps the reported number for a deleted diagnostic;
                    // only entries below the old extent shift.
                    let old_end = change.end.saturating_add_signed(-change.line_delta);
                    if item.lnum > old_end {
                        item.lnum = item.lnum.saturating_add_signed(change.line_delta);
                    }
                    if item.end_lnum > old_end {
                        item.end_lnum = item.end_lnum.saturating_add_signed(change.line_delta);
                    }
                }
                if old != (item.lnum, item.end_lnum) {
                    if item.end_lnum != 0 && item.end_lnum < item.lnum {
                        item.end_lnum = 0;
                        item.end_col = 0;
                    }
                    changed = true;
                }
            }
            changed
        };
        for list in self
            .quickfix
            .older
            .iter_mut()
            .chain(&mut self.quickfix.newer)
        {
            adjust(list);
        }
        if adjust(&mut self.quickfix.current) && self.quickfix.window_buffer.is_some() {
            self.refresh_quickfix_buffer();
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
    }

    /// One-based raw list indices in the address domain of :cdo or :cfdo.
    pub(super) fn quickfix_batch_indices(&self, files: bool) -> impl Iterator<Item = usize> + '_ {
        let mut previous = None;
        self.quickfix
            .current
            .items
            .iter()
            .enumerate()
            .filter_map(move |(i, item)| {
                if !item.valid || (files && (item.buffer.is_none() || item.buffer == previous)) {
                    return None;
                }
                previous = item.buffer;
                Some(i + 1)
            })
    }

    pub fn quickfix_batch_addresses(&self, files: bool) -> (usize, usize) {
        let mut current = 0;
        let mut total = 0;
        for index in self.quickfix_batch_indices(files) {
            total += 1;
            if index <= self.quickfix_index() {
                current = total;
            }
        }
        (total, current.max(1))
    }

    pub(super) fn quickfix_entry_buffer(&self, index: usize) -> Option<BufferId> {
        self.quickfix.current.items[index - 1].buffer
    }

    pub fn quickfix_len(&self) -> usize {
        self.quickfix.current.items.len()
    }

    pub fn quickfix_buffer_line_count(&self, buffer: BufferId) -> usize {
        self.buffers
            .get(buffer)
            .map_or(0, rv_core::Buffer::line_count)
    }

    /// Lines `first..=last` (1-based) of a buffer for `:cbuffer`.
    pub fn quickfix_buffer_lines(
        &self,
        buffer: BufferId,
        first: usize,
        last: usize,
    ) -> Result<Vec<String>, String> {
        let text = self
            .buffers
            .get(buffer)
            .ok_or("E681: Buffer is not loaded")?;
        if !self.windows.values().any(|window| window.buffer == buffer)
            && !self.files.contains_key(&buffer)
            && text.version() == 0
        {
            return Err("E681: Buffer is not loaded".into());
        }
        let count = text.line_count();
        if first < 1 || last > count || first > last {
            return Err("E16: Invalid range".into());
        }
        Ok((first - 1..last)
            .map(|line| {
                text.line_content(line)
                    .map(|content| content.chunks().collect())
                    .unwrap_or_default()
            })
            .collect())
    }
}

/// Vim's `get_list_range()`; `false` on a malformed range.
fn list_range(text: &mut &str, first: &mut i64, last: &mut i64) -> bool {
    fn number(text: &mut &str) -> Option<i64> {
        let negative = text.starts_with('-');
        let digits_start = usize::from(negative);
        let digits = text[digits_start..]
            .bytes()
            .take_while(u8::is_ascii_digit)
            .count();
        if digits == 0 && !negative {
            return None;
        }
        let value: i64 = text[digits_start..digits_start + digits]
            .parse()
            .unwrap_or(0);
        *text = &text[digits_start + digits..];
        Some(if negative { -value } else { value })
    }
    *text = skip_white(text);
    let mut given = false;
    if text.starts_with('-') || text.starts_with(|c: char| c.is_ascii_digit()) {
        match number(text) {
            Some(value) if value <= i64::from(i32::MAX) => *first = value,
            _ => return false,
        }
        given = true;
    }
    *text = skip_white(text);
    if let Some(rest) = text.strip_prefix(',') {
        *text = skip_white(rest);
        if text.starts_with('-') || text.starts_with(|c: char| c.is_ascii_digit()) {
            if let Some(value) = number(text) {
                *last = value;
                *text = skip_white(text);
            }
        } else if !given {
            return false;
        }
    } else if given {
        *last = *first;
    }
    true
}

/// Remove `.` and `..` components the way Vim's full path names do.
pub fn normalize(path: &std::path::Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}

trait ReplacePercent {
    fn replace_percent(self) -> Vec<u8>;
}

impl ReplacePercent for Vec<u8> {
    /// `printf()` turns `%%` into `%`.
    fn replace_percent(self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len());
        let mut at = 0;
        while at < self.len() {
            out.push(self[at]);
            at += if self[at] == b'%' && self.get(at + 1) == Some(&b'%') {
                2
            } else {
                1
            };
        }
        out
    }
}

/// Default height of the quickfix window (Vim's `QF_WINHEIGHT`).
const WINDOW_HEIGHT: usize = 10;

impl Editor {
    pub fn is_quickfix_buffer(&self, buffer: BufferId) -> bool {
        self.quickfix.window_buffer == Some(buffer)
    }

    /// The windows of the current tab page that show the quickfix list.
    fn quickfix_windows(&self) -> Vec<crate::WindowId> {
        let Some(buffer) = self.quickfix.window_buffer else {
            return Vec::new();
        };
        self.window_areas()
            .iter()
            .map(|area| area.window)
            .filter(|&window| self.windows[window].buffer == buffer)
            .collect()
    }

    /// One line of the quickfix window (Vim's `qf_buf_add_line()`).
    fn quickfix_window_line(&self, item: &Item) -> String {
        let mut line = if !item.module.is_empty() {
            item.module.clone()
        } else {
            item.buffer
                .and_then(|buffer| {
                    self.buffer_number(buffer)
                        .and_then(|number| self.buffer_name_by_number(number))
                })
                .map(|path| {
                    self.format_status_file_name(Some(path))
                        .to_string_lossy()
                        .into_owned()
                })
                .unwrap_or_default()
        };
        line.push('|');
        if item.lnum > 0 {
            line.push_str(&item.lnum.to_string());
            if item.end_lnum > 0 && item.lnum != item.end_lnum {
                line.push_str(&format!("-{}", item.end_lnum));
            }
            if item.col > 0 {
                item.write_column(&mut line);
                if item.end_col > 0 && item.col != item.end_col {
                    line.push_str(&format!("-{}", item.end_col));
                }
            }
            line.push_str(&type_label(item.kind, item.nr));
        } else if !item.pattern.is_empty() {
            line.push_str(&format_text(&item.pattern));
        }
        line.push_str("| ");
        let text = if line.len() > 3 {
            skip_white(&item.text)
        } else {
            &item.text
        };
        line.push_str(&format_text(text));
        line
    }

    /// Fill the shared `[Quickfix List]` buffer from the current entries.
    fn refresh_quickfix_buffer(&mut self) {
        let Some(buffer) = self.quickfix.window_buffer else {
            return;
        };
        let lines: Vec<String> = self
            .quickfix
            .current
            .items
            .iter()
            .map(|item| self.quickfix_window_line(item))
            .collect();
        self.buffers[buffer] = rv_core::Buffer::new(lines.join("\n"));
        self.buffers[buffer].set_journal_recording(false);
        self.saved_versions
            .insert(buffer, self.buffers[buffer].state_version());
    }

    fn sync_quickfix_windows(&mut self) {
        let line = self.quickfix.current.index.saturating_sub(1);
        if self.quickfix.window_buffer.is_some() {
            for tab in 0..self.tabs.len() {
                self.position_quickfix_windows(tab, line);
            }
        }
    }

    pub fn quickfix_bottom(&mut self) {
        self.position_quickfix_windows(
            self.active_tab,
            self.quickfix.current.items.len().saturating_sub(1),
        );
    }

    fn position_quickfix_windows(&mut self, tab: usize, line: usize) {
        let Some(buffer) = self.quickfix.window_buffer else {
            return;
        };
        let mut shown = false;
        for area in self.tab_window_areas(tab) {
            let pane = &mut self.windows[area.window];
            if pane.buffer != buffer {
                continue;
            }
            shown = true;
            let height = usize::from(area.rows).max(1);
            pane.cursor = Pos { line, byte: 0 };
            pane.desired_column = None;
            if line < pane.topline {
                pane.topline = line;
            } else if line >= pane.topline + height {
                pane.topline = line + 1 - height;
            }
            pane.top_screen_row = 0;
        }
        if shown && tab == self.active_tab {
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
    }

    /// `:copen [height]`: go to the quickfix window, opening it below all
    /// other windows when there is none.
    pub fn open_quickfix_window(&mut self, height: Option<usize>) -> Result<Vec<Effect>, String> {
        if matches!(self.mode, crate::Mode::Visual { .. }) {
            self.leave_visual();
        }
        if let Some(&window) = self.quickfix_windows().first() {
            if window != self.active_window {
                self.focus_quickfix_window(window);
            }
        } else {
            let size = u16::try_from(height.unwrap_or(WINDOW_HEIGHT)).unwrap_or(u16::MAX);
            let reused = self.quickfix.window_buffer;
            let buffer = match reused {
                Some(buffer) => buffer,
                None => {
                    let buffer = self.new_buffer(String::new());
                    self.unlisted_buffers.insert(buffer);
                    self.buffer_options
                        .get_mut(&buffer)
                        .expect("buffer options")
                        .insert("modifiable", crate::OptionValue::Bool(false));
                    self.quickfix.window_buffer = Some(buffer);
                    buffer
                }
            };
            let original = self.windows[self.active_window].buffer;
            let window = self.split_window_bottom(size)?;
            self.ensure_window_options(window, buffer);
            let pane = &mut self.windows[window];
            pane.buffer = buffer;
            pane.alternate = Some(original);
            pane.topline = 0;
            pane.top_screen_row = 0;
            pane.ex_line_context = None;
            self.note_buffer_used(buffer);
            if reused.is_some() {
                self.refresh_quickfix_buffer();
                let total = self.buffers[buffer].line_count();
                // Vim reports the freshly opened view before positioning the selected entry.
                self.report_text_cursor_message(format!(
                    "\"[Quickfix List]\" line 1 of {total} --{}%-- col 1",
                    100 / total.max(1)
                ));
            }
        }
        self.refresh_quickfix_buffer();
        self.sync_quickfix_windows();
        self.clamp_active_window_cursor();
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Ok(Vec::new())
    }

    fn focus_quickfix_window(&mut self, window: crate::WindowId) {
        let tab = &mut self.tabs[self.active_tab];
        tab.previous = Some(self.active_window);
        tab.window = window;
        self.active_window = window;
        self.clamp_active_window_cursor();
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
    }

    /// `:cclose`: close the quickfix windows of the current tab page.
    pub fn close_quickfix_window(&mut self) -> Result<Vec<Effect>, String> {
        let mut effects = Vec::new();
        for window in self.quickfix_windows() {
            if self.windows.len() == 1 {
                return Err("E444: Cannot close last window".into());
            }
            effects.extend(self.close_window_preserving_changes(window));
        }
        Ok(effects)
    }

    /// `:cwindow [height]`: open the quickfix window when the list has
    /// valid entries, close it otherwise.
    pub fn quickfix_cwindow(&mut self, height: Option<usize>) -> Result<Vec<Effect>, String> {
        if self.quickfix.current.items.is_empty() || self.quickfix.current.nonevalid {
            if !self.quickfix_windows().is_empty() {
                return self.close_quickfix_window();
            }
            Ok(Vec::new())
        } else if self.quickfix_windows().is_empty() {
            self.open_quickfix_window(height)
        } else {
            Ok(Vec::new())
        }
    }

    /// `<CR>` in the quickfix window: jump to the entry under the cursor.
    pub(super) fn quickfix_window_enter(&mut self) -> Vec<Effect> {
        let line = self.windows[self.active_window].cursor.line + 1;
        match self.quickfix_jump(QuickfixMove::Number(line), false) {
            Ok(effects) => effects,
            Err(message) => {
                self.report_text_cursor_message(message);
                Vec::new()
            }
        }
    }

    fn leave_quickfix_window(&mut self) -> Result<Option<crate::WindowId>, String> {
        let areas = self.window_areas();
        let is_editing = |window| !self.is_quickfix_buffer(self.windows[window].buffer);
        let previous = self.tabs[self.active_tab]
            .previous
            .filter(|&window| areas.iter().any(|area| area.window == window) && is_editing(window));
        if let Some(target) = previous {
            self.focus_quickfix_window(target);
        } else if let Some(target) = areas.iter().rev().find(|area| is_editing(area.window)) {
            self.focus_window(crate::WindowFocus::Up, None);
            if self.is_quickfix_buffer(self.windows[self.active_window].buffer) {
                self.focus_quickfix_window(target.window);
            }
        } else {
            return self
                .split_window_at(crate::SplitDirection::Horizontal, None, false)
                .map(Some);
        }
        Ok(None)
    }
}
