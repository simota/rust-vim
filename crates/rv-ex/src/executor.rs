mod buffers;
mod everyday;
mod file_options;
mod mapping;
mod print;
mod tabs;
use rv_engine::ByteText;
use std::path::{Path, PathBuf};

use rv_engine::{Editor, Effect, ExHandler, ExSilence, FileCommand};

use crate::{RangeSpec, parse_next_for_execution as parse_next};

enum HistoryCount {
    Changes(usize),
    Files(usize),
    Seconds(isize),
}

fn history_number(digits: &[u8]) -> usize {
    digits.iter().fold(0_usize, |count, digit| {
        count
            .saturating_mul(10)
            .saturating_add(usize::from(digit - b'0'))
            .min(isize::MAX as usize)
    })
}

fn history_count(argument: &str) -> Result<HistoryCount, String> {
    if argument.is_empty() {
        return Ok(HistoryCount::Changes(1));
    }
    let suffix = argument.as_bytes().last().copied();
    let digits = if matches!(suffix, Some(b'f' | b's' | b'm' | b'h' | b'd')) {
        &argument[..argument.len() - 1]
    } else {
        argument
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("この履歴移動の引数はまだ扱えません".into());
    }
    let count = history_number(digits.as_bytes());
    Ok(match suffix {
        Some(b'f') => HistoryCount::Files(count),
        Some(b's' | b'm' | b'h' | b'd') => {
            let scale = match suffix {
                Some(b'm') => 60,
                Some(b'h') => 3600,
                Some(b'd') => 86400,
                _ => 1,
            };
            HistoryCount::Seconds((count as isize).wrapping_mul(scale))
        }
        _ => HistoryCount::Changes(count),
    })
}

pub struct Executor;

impl ExHandler for Executor {
    fn apply_modeline(
        &self,
        editor: &mut Editor,
        arguments: &ByteText,
    ) -> Result<(), rv_engine::MessageLine> {
        crate::options::apply_modeline(editor, arguments)
    }
    fn command_line_special_key(&self, code: i32, modifiers: u8) -> Option<ByteText> {
        Some(crate::options::terminal_codes::command_line_special_key(
            code, modifiers,
        ))
    }
    fn complete_command_line(
        &self,
        editor: &Editor,
        command: &str,
    ) -> rv_engine::CommandLineCompletion {
        crate::completion::query(editor, &command.into(), false)
    }
    fn complete_command_line_text(
        &self,
        editor: &Editor,
        command: &ByteText,
    ) -> rv_engine::CommandLineCompletion {
        crate::completion::query(editor, command, false)
    }
    fn list_command_line_text(
        &self,
        editor: &Editor,
        command: &ByteText,
    ) -> rv_engine::CommandLineCompletion {
        crate::completion::query(editor, command, true)
    }
    fn complete_interactive_command_line(
        &self,
        editor: &Editor,
        command: &rv_engine::ByteText,
        list: bool,
    ) -> rv_engine::CommandLineCompletion {
        crate::completion::complete_text(editor, command, list)
    }
    fn completion_filename_expression(
        &self,
        editor: &Editor,
        pattern: &ByteText,
    ) -> Option<rv_engine::FilenameCompletionExpression> {
        crate::filename_completion::expression(editor, pattern)
    }
    fn accepts_quoted_tab(&self, command: &str) -> bool {
        crate::options::accepts_quoted_tab(command)
    }
    fn execute(&self, editor: &mut Editor, input: &str) -> Result<Vec<Effect>, String> {
        self.execute_resolved(editor, &input.into(), Vec::new())
    }

    fn execute_text(&self, editor: &mut Editor, input: &ByteText) -> Result<Vec<Effect>, String> {
        self.execute_resolved(editor, input, Vec::new())
    }
    fn execute_text_with_messages(
        &self,
        editor: &mut Editor,
        input: &ByteText,
        messages: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_with_messages(editor, input, Vec::new(), messages, false)
    }
    fn resume_option_text(
        &self,
        editor: &mut Editor,
        input: &ByteText,
        messages: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_with_messages(editor, input, Vec::new(), messages, true)
    }
    fn resume_filenames_text(
        &self,
        editor: &mut Editor,
        input: &ByteText,
        paths: Vec<PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_filename(editor, input, paths)
    }
    fn skip_filename_text(
        &self,
        editor: &mut Editor,
        input: &ByteText,
    ) -> Result<Vec<Effect>, String> {
        let Some((_, remaining)) =
            parse_next(input.as_str(), editor.magic()).map_err(|error| error.to_string())?
        else {
            return Ok(Vec::new());
        };
        self.execute_resolved_filename(editor, &crate::text_part(input, remaining), Vec::new())
    }
    fn resume_filenames_warned_text(
        &self,
        editor: &mut Editor,
        input: &ByteText,
        paths: Vec<PathBuf>,
    ) -> Result<(Vec<Effect>, rv_engine::ExWarningPolicy), String> {
        let policy =
            match parse_next(input.as_str(), editor.magic()).map_err(|error| error.to_string())? {
                Some((command, _)) if command.command.name == "edit" => {
                    rv_engine::ExWarningPolicy::Continue
                }
                _ => rv_engine::ExWarningPolicy::Stop,
            };
        let effects = self.execute_resolved_filename(editor, input, paths)?;
        Ok((effects, policy))
    }
    fn resume_range_text(
        &self,
        editor: &mut Editor,
        input: &ByteText,
        messages: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_with_messages(editor, input, Vec::new(), messages, false)
    }
    fn resume_range(
        &self,
        editor: &mut Editor,
        input: &str,
        messages: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_with_messages(editor, &input.into(), Vec::new(), messages, false)
    }
    fn skip_filename(&self, editor: &mut Editor, input: &str) -> Result<Vec<Effect>, String> {
        let Some((_, remaining)) =
            parse_next(input, editor.magic()).map_err(|error| error.to_string())?
        else {
            return Ok(Vec::new());
        };
        self.execute_resolved(editor, &remaining.into(), Vec::new())
    }

    fn resume_option(
        &self,
        editor: &mut Editor,
        command: &str,
        messages: Vec<rv_engine::MessageLine>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved_with_messages(editor, &command.into(), Vec::new(), messages, true)
    }
    fn resume_filenames_warned(
        &self,
        editor: &mut Editor,
        input: &str,
        paths: Vec<PathBuf>,
    ) -> Result<(Vec<Effect>, rv_engine::ExWarningPolicy), String> {
        let policy = match parse_next(input, editor.magic()).map_err(|error| error.to_string())? {
            Some((command, _)) if command.command.name == "edit" => {
                rv_engine::ExWarningPolicy::Continue
            }
            _ => rv_engine::ExWarningPolicy::Stop,
        };
        let effects = self.execute_resolved(editor, &input.into(), paths)?;
        Ok((effects, policy))
    }
    fn resume_filenames(
        &self,
        editor: &mut Editor,
        input: &str,
        paths: Vec<PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        self.execute_resolved(editor, &input.into(), paths)
    }
}

impl Executor {
    fn execute_resolved(
        &self,
        editor: &mut Editor,
        source: &ByteText,
        resolved: Vec<PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        let messages = editor.take_ex_output_messages();
        self.execute_resolved_with_messages(editor, source, resolved, messages, false)
    }
    fn execute_resolved_filename(
        &self,
        editor: &mut Editor,
        source: &ByteText,
        paths: Vec<PathBuf>,
    ) -> Result<Vec<Effect>, String> {
        let messages = editor.take_resumed_filename_messages();
        self.execute_resolved_with_messages(editor, source, paths, messages, false)
    }

    fn execute_resolved_with_messages(
        &self,
        editor: &mut Editor,
        source: &ByteText,
        resolved: Vec<PathBuf>,
        mut messages: Vec<rv_engine::MessageLine>,
        mut continuing_set: bool,
    ) -> Result<Vec<Effect>, String> {
        let mut input = source.as_str();
        let mut resolved = resolved;
        let mut redraw_after_delete = false;
        let mut line_edit_background = None;
        let mut delete_report = None;
        loop {
            let parsed = match crate::parse_next_text(
                input,
                source,
                editor.magic(),
                editor.cpoptions_contains(b'b'),
            ) {
                Ok(parsed) => parsed,
                Err(error) => {
                    let (silence, _, operand) = crate::leading_ex_modifiers(input);
                    if silence.with_parent(editor.ex_silence()) == ExSilence::MessagesAndErrors {
                        return Ok(Vec::new());
                    }
                    if let Ok(range) = crate::range_prefix(input, editor.magic()) {
                        crate::address::resolve(editor, &range, source)?;
                    }
                    if error.message == crate::NO_RANGE_ALLOWED {
                        return Err(report_command_error(
                            editor,
                            &mut messages,
                            error.message.into(),
                        ));
                    }
                    if error.message == crate::UNSUPPORTED_COMMAND {
                        let input = if silence == ExSilence::Inherit {
                            input
                        } else {
                            operand
                        };
                        let input = if editor.global_is_active()
                            && editor.ex_silence() != ExSilence::Inherit
                        {
                            input.trim_start_matches([' ', '\t'])
                        } else {
                            input
                        };
                        let command = crate::text_part(source, input);
                        let line = if command.has_raw_bytes() {
                            use std::os::unix::ffi::OsStrExt;
                            let mut bytes = b"E492: Not an editor command: ".to_vec();
                            bytes.extend(command.to_bytes());
                            let display = crate::options::display_string_option(
                                std::ffi::OsStr::from_bytes(&bytes),
                                false,
                            )
                            .display()
                            .to_owned();
                            rv_engine::MessageLine::new(bytes, display)
                        } else {
                            format!("E492: Not an editor command: {input}").into()
                        };
                        messages.push(line);
                        editor.report_text_cursor_message_lines(messages);
                        return Err(editor.message().expect("unknown command report").to_owned());
                    }
                    return Err(error.to_string());
                }
            };
            let Some((mut command, remaining)) = parsed else {
                if redraw_after_delete
                    && !matches!(messages.as_slice(), [line] if Some(line) == delete_report.as_ref())
                {
                    editor.finish_ex_delete_redraw();
                }
                return Ok(Vec::new());
            };
            let remaining = if command.terminator == Some('\n') {
                remaining.trim_start_matches([' ', '\t', '\n'])
            } else {
                remaining
            };
            let name = command.command.name;
            let silence = command.silence.with_parent(editor.ex_silence());
            let address_count = everyday::address_count(&command.range);
            let line_operator = matches!(name, "delete" | "yank");
            let line_transfer = matches!(name, "move" | "copy" | "t");
            let is_mapping = command.command.is_mapping();
            let put = matches!(name, "put" | "iput");
            let write = matches!(name, "write" | "wq");
            let write_all = command.command.is_write_all();
            let edit = name == "edit";
            let split = matches!(name, "split" | "vsplit");
            let create_window = split || name == "tabnew";
            let tab_navigation = matches!(
                name,
                "tabnext"
                    | "tabprevious"
                    | "tabNext"
                    | "tabclose"
                    | "tabonly"
                    | "tabmove"
                    | "tabfirst"
                    | "tabrewind"
                    | "tablast"
            );
            let buffer_navigation = command.command.is_buffer_navigation();
            let buffer_listing = command.command.is_buffer_listing();
            let buffer_add = command.command.is_buffer_add();
            let replacement = matches!(name, "args" | "next" | "snext") && {
                let args = command.arguments;
                let files = if args.starts_with('+') && !args.starts_with("++") {
                    crate::plus_command_tail(args, crate::plus_command_word_end(args))
                } else {
                    args
                };
                if files.is_empty() && name == "args" {
                    command.arguments = files;
                }
                !files.is_empty()
            };
            let argument_edit = name == "argedit" || replacement;
            let argument_add = name == "argadd" || argument_edit;
            let add_file = buffer_add || argument_add;
            let argument_navigation = command.command.is_argument_navigation();
            let buffer_switch = matches!(name, "buffer" | "sbuffer")
                || buffer_navigation
                || argument_navigation
                || argument_edit;
            let file_transition = buffer_switch || matches!(name, "enew" | "quit");
            let batch = command.command.is_batch();
            let history = matches!(name, "undo" | "earlier" | "later" | "undolist");
            let shell = name == "!";
            let quickfix_program = matches!(name, "make" | "grep" | "grepadd");
            let global = matches!(name, "global" | "vglobal");
            let suppress_shell_errors = shell && silence == ExSilence::MessagesAndErrors;
            let suppress_file_errors = (name == "read"
                || write
                || write_all
                || edit
                || create_window
                || file_transition
                || add_file)
                && silence == ExSilence::MessagesAndErrors;
            if command.silence != ExSilence::Inherit
                && !matches!(
                    name,
                    "normal" | "set" | "setlocal" | "setglobal" | "substitute" | "&" | "~" | "read"
                )
                && !command.command.is_print()
                && !line_operator
                && !line_transfer
                && !is_mapping
                && !put
                && !write
                && !write_all
                && !edit
                && !create_window
                && !tab_navigation
                && !file_transition
                && !add_file
                && !matches!(name, "clearjumps" | "jumps" | "wincmd" | "redraw")
                && !history
                && !batch
                && !shell
                && !quickfix_program
                && !command.command.is_vimgrep()
                && !global
                && !everyday::handles(name)
            {
                return Err("このExコマンドのsilent修飾は未対応です".into());
            }
            if matches!(
                name,
                "delete" | "copy" | "t" | "move" | "read" | "put" | "iput"
            ) && crate::preliminary_command(input) == Some(name)
                && let Err(error) = editor.ensure_modifiable()
            {
                let suppress = silence == ExSilence::MessagesAndErrors;
                if command.range != RangeSpec::Default {
                    let evaluated = crate::address::evaluate(editor, &command.range, source);
                    if !suppress {
                        evaluated
                            .map_err(|error| report_command_error(editor, &mut messages, error))?;
                    }
                }
                if suppress {
                    return Ok(Vec::new());
                }
                return Err(report_source_command_error(
                    editor,
                    &mut messages,
                    error.into(),
                    &crate::text_part(source, input),
                ));
            }
            if source.has_raw_bytes() {
                let start = command.arguments.as_ptr() as usize - input.as_ptr() as usize;
                if crate::address::raw_outside_search_patterns(
                    source,
                    &command.range,
                    &input[..start],
                ) {
                    return Err("番地またはコマンド名の原バイト処理は未対応です".into());
                }
            }
            if source.has_raw_bytes()
                && !(command.command.is_print()
                    || is_mapping
                    || buffer_navigation
                    || argument_navigation
                    || buffer_listing
                    || batch
                    || add_file
                    || write_all
                    || (history && silence != ExSilence::Inherit)
                    || matches!(
                        name,
                        "set"
                            | "quit"
                            | "normal"
                            | "setlocal"
                            | "setglobal"
                            | "global"
                            | "vglobal"
                            | "substitute"
                            | "&"
                            | "~"
                            | "!"
                            | "edit"
                            | "split"
                            | "vsplit"
                            | "tabnew"
                            | "buffer"
                            | "sbuffer"
                            | "argdelete"
                            | "vimgrep"
                            | "vimgrepadd"
                            | "args"
                            | "wincmd"
                            | "redraw"
                            | "read"
                            | "write"
                            | "wq"
                            | "copy"
                            | "t"
                            | "move"
                            | "undo"
                            | "put"
                            | "iput"
                    ))
                && crate::text_part(source, command.arguments).has_raw_bytes()
            {
                return Err("このEx引数の原バイト処理は未対応です".into());
            }
            let original_arguments = command.arguments;
            if crate::preliminary_command(input) != Some(name) {
                crate::address::resolve(editor, &command.range, source)?;
                return Err(crate::UNSUPPORTED_COMMAND.into());
            }
            if (command.force && !command.command.accepts_bang())
                || (command.range != RangeSpec::Default && !command.command.accepts_range())
            {
                // 番地の検索/semicolonは先行するが、最終的な範囲境界検証はbang拒否より後。
                let prepared = crate::address::resolve_validation(
                    editor,
                    &command.range,
                    command.command,
                    source,
                );
                if silence == ExSilence::MessagesAndErrors {
                    return Ok(Vec::new());
                }
                let error = match prepared {
                    Err(error) => error,
                    _ if command.range != RangeSpec::Default
                        && !command.command.accepts_range() =>
                    {
                        crate::NO_RANGE_ALLOWED.to_owned()
                    }
                    _ => "E477: No ! allowed".to_owned(),
                };
                return Err(if name == "undo" && error.starts_with("E477:") {
                    report_source_command_error(
                        editor,
                        &mut messages,
                        error.into(),
                        &crate::text_part(source, input),
                    )
                } else {
                    report_command_error(editor, &mut messages, error)
                });
            }
            if batch {
                let result = buffers::execute_batch(editor, &command, source, silence);
                return match result {
                    Err(_) if silence == ExSilence::MessagesAndErrors => Ok(Vec::new()),
                    Err(error) => Err(report_command_error(editor, &mut messages, error)),
                    result => result,
                };
            }
            if name == "undo"
                && let RangeSpec::Addresses { addresses, .. } = &command.range
                && addresses.iter().any(|address| {
                    matches!(
                        address.base,
                        crate::AddressBase::Mark(_) | crate::AddressBase::Search { .. }
                    )
                })
            {
                if silence == ExSilence::MessagesAndErrors {
                    return Ok(Vec::new());
                }
                return Err(report_command_error(
                    editor,
                    &mut messages,
                    "E16: Invalid range".into(),
                ));
            }
            let window_count = if name == "tabnew" && command.range != RangeSpec::Default {
                let tabs = editor.tab_count();
                let mut current = editor.active_tab_index() as i64 + 1;
                let evaluated = crate::range::evaluate_range_addresses(
                    &command.range,
                    &mut current,
                    tabs,
                    |_, _| Err("E16: Invalid range".into()),
                )
                .and_then(|range| {
                    if !(0..=tabs as i64).contains(&range.first)
                        || !(0..=tabs as i64).contains(&range.last)
                    {
                        Err("E16: Invalid range".into())
                    } else if range.first > range.last {
                        Err("E493: Backwards range given".into())
                    } else {
                        Ok(range.last as u64)
                    }
                });
                match evaluated {
                    Ok(count) => Some(count),
                    Err(_) if suppress_file_errors => return Ok(Vec::new()),
                    Err(error) => {
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error.into(),
                            &crate::text_part(source, input),
                        ));
                    }
                }
            } else if split {
                match &command.range {
                    RangeSpec::Default => None,
                    RangeSpec::Addresses { addresses, .. } => match addresses.as_slice() {
                        [
                            crate::Address {
                                base: crate::AddressBase::Line(size),
                                offset: 0,
                                search_offset: None,
                            },
                        ] => Some(*size),
                        _ if suppress_file_errors => return Ok(Vec::new()),
                        _ => return Err("E16: Invalid range".into()),
                    },
                    _ if suppress_file_errors => return Ok(Vec::new()),
                    _ => return Err("E16: Invalid range".into()),
                }
            } else {
                None
            };
            if !create_window
                && !buffer_switch
                && command.range != RangeSpec::Default
                && (command.command.uses_line_addresses() || matches!(name, "undo" | "quit"))
                && !(command.implicit
                    && command.arguments.is_empty()
                    && command.terminator != Some('|'))
            {
                let window_range = name == "quit";
                if window_range && command.range == RangeSpec::Whole {
                    if suppress_file_errors {
                        return Ok(Vec::new());
                    }
                    return Err(report_source_command_error(
                        editor,
                        &mut messages,
                        "E16: Invalid range".into(),
                        &crate::text_part(source, input),
                    ));
                }
                let evaluated = if window_range {
                    if let RangeSpec::Addresses { separators, .. } = &mut command.range {
                        separators.fill(crate::Separator::Comma);
                    }
                    let areas = editor.window_areas();
                    let mut current = areas
                        .iter()
                        .position(|pane| pane.window == editor.active_window_id())
                        .expect("active window address")
                        as i64
                        + 1;
                    crate::range::evaluate_range_addresses(
                        &command.range,
                        &mut current,
                        areas.len(),
                        |_, _| Err("E16: Invalid range".into()),
                    )
                } else {
                    crate::address::evaluate(editor, &command.range, source)
                };
                let evaluated = match evaluated {
                    Err(_)
                        if suppress_file_errors
                            || suppress_shell_errors
                            || (global || history) && silence == ExSilence::MessagesAndErrors =>
                    {
                        return Ok(Vec::new());
                    }
                    result => result
                        .map_err(|error| report_command_error(editor, &mut messages, error))?,
                };
                let (first, last) = (evaluated.first, evaluated.last);
                if first > last {
                    if editor.global_is_active() {
                        if (global || history || window_range)
                            && silence == ExSilence::MessagesAndErrors
                        {
                            return Ok(Vec::new());
                        }
                        return Err(report_command_error(
                            editor,
                            &mut messages,
                            "E16: Invalid range".into(),
                        ));
                    }
                    if !(editor.ex_range_is_silent()
                        || (name == "read" || write || shell || global || history || window_range)
                            && silence != ExSilence::Inherit)
                    {
                        if !editor.ex_range_confirmation_is_interactive() {
                            if matches!(name, "undo" | "quit") {
                                return Err(report_source_command_error(
                                    editor,
                                    &mut messages,
                                    "E493: Backwards range given".into(),
                                    &crate::text_part(source, input),
                                ));
                            }
                            return Err(report_command_error(
                                editor,
                                &mut messages,
                                "E493: Backwards range given".into(),
                            ));
                        }
                        let mut pending = ByteText::from(format!(
                            "{}{},{}{}{} ",
                            silence_prefix(command.silence),
                            absolute_address(last),
                            absolute_address(first),
                            name,
                            if command.force { "!" } else { "" }
                        ));
                        pending.push_text(&crate::text_part(source, original_arguments));
                        if !remaining.is_empty() {
                            pending.push_text(&" | ".into());
                            pending.push_text(&crate::text_part(source, remaining));
                        }
                        editor.begin_range_confirmation(pending, messages);
                        return Ok(Vec::new());
                    }
                    command.range = numeric_range(last, first);
                } else if name != "undo" {
                    command.range = numeric_range(first, last);
                }
                if (name == "undo" && (first < 0 || last < 0))
                    || (window_range && {
                        let count = editor.window_areas().len() as i64;
                        !(0..=count).contains(&first) || !(0..=count).contains(&last)
                    })
                {
                    if silence == ExSilence::MessagesAndErrors {
                        return Ok(Vec::new());
                    }
                    return Err(report_source_command_error(
                        editor,
                        &mut messages,
                        "E16: Invalid range".into(),
                        &crate::text_part(source, input),
                    ));
                }
            }
            let file_range = if matches!(name, "read" | "write" | "wq")
                || (name == "!" && command.range != RangeSpec::Default)
            {
                let range = if name != "read" && command.range == RangeSpec::Default {
                    &RangeSpec::Whole
                } else {
                    &command.range
                };
                match crate::address::resolve_file(editor, range, source) {
                    Err(_) if suppress_file_errors || suppress_shell_errors => {
                        return Ok(Vec::new());
                    }
                    result => Some(
                        result
                            .map_err(|error| report_command_error(editor, &mut messages, error))?,
                    ),
                }
            } else {
                None
            };
            // 非同期のファイル名継続は、解決済みの行番号を再利用する。
            let pending_input = if let Some(range) = file_range {
                let mut pending = ByteText::from(format!(
                    "{}{},{}{}{} ",
                    silence_prefix(command.silence),
                    range.first,
                    range.last,
                    name,
                    if command.force { "!" } else { "" }
                ));
                pending.push_text(&crate::text_part(source, original_arguments));
                if !remaining.is_empty() {
                    let separator = if command.terminator == Some('\n') {
                        "\n"
                    } else {
                        " | "
                    };
                    pending.push_text(&separator.into());
                    pending.push_text(&crate::text_part(source, remaining));
                }
                pending
            } else {
                crate::text_part(source, input)
            };
            let file_options =
                if matches!(name, "read" | "write" | "wq" | "edit" | "wqall") || create_window {
                    let arguments = crate::text_part(source, command.arguments);
                    match file_options::parse(&arguments) {
                        Ok((options, used)) => {
                            command.arguments = &command.arguments[used..];
                            options
                        }
                        Err(file_options::FileOptionError::InvalidArgument) => {
                            if suppress_file_errors {
                                return Ok(Vec::new());
                            }
                            let error = "E474: Invalid argument".to_owned();
                            return Err(report_command_error(editor, &mut messages, error));
                        }
                    }
                } else {
                    rv_engine::FileIoOptions::default()
                };
            if write_all {
                if !command.arguments.is_empty() {
                    if suppress_file_errors {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    let mut diagnostic = ByteText::from("E488: Trailing characters: ");
                    diagnostic.push_text(&crate::text_part(source, command.arguments));
                    return Err(report_source_command_error(
                        editor,
                        &mut messages,
                        diagnostic,
                        &crate::text_part(source, input),
                    ));
                }
                let effects = editor.write_all(
                    command.force,
                    name != "wall",
                    file_options,
                    silence,
                    messages.clone(),
                )?;
                if let [Effect::SaveFile { request, .. }] = effects.as_slice() {
                    editor.defer_ex_after_save(*request, crate::text_part(source, remaining))?;
                }
                if !effects.is_empty() {
                    return Ok(effects);
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if command.command.is_vimgrep() {
                match editor.with_ex_silence(silence, |editor| {
                    vimgrep(editor, &command, source, remaining)
                }) {
                    Ok(effects) => return Ok(effects),
                    Err(_) if silence == ExSilence::MessagesAndErrors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) => return Err(report_command_error(editor, &mut messages, error)),
                }
            }
            if everyday::handles(name) && !replacement {
                let invocation = everyday::Invocation {
                    address_count,
                    input,
                    remaining,
                    silence,
                };
                match everyday::execute(editor, &command, invocation, source, &mut messages) {
                    everyday::Outcome::Continue => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    everyday::Outcome::Return(result) => return result,
                    everyday::Outcome::Rewrite(text) => {
                        return self.execute_resolved_with_messages(
                            editor,
                            &text,
                            Vec::new(),
                            messages,
                            false,
                        );
                    }
                }
            }
            if !command.command.is_print()
                && !matches!(
                    name,
                    "read"
                        | "quit"
                        | "wincmd"
                        | "!"
                        | "write"
                        | "wq"
                        | "delete"
                        | "yank"
                        | "put"
                        | "iput"
                        | "move"
                        | "copy"
                        | "t"
                        | "substitute"
                        | "&"
                        | "~"
                        | "normal"
                        | "global"
                        | "vglobal"
                        | "undo"
                        | "lspformat"
                        | "lspformatcheck"
                )
                && !create_window
                && !buffer_switch
                && !argument_add
                && !tab_navigation
                && command.range != RangeSpec::Default
            {
                return Err("このコマンドの範囲指定はまだ実行できません".into());
            }
            if name == "wincmd" {
                if let Err(error) = execute_window_command(editor, &command)
                    && silence != ExSilence::MessagesAndErrors
                {
                    return Err(report_source_command_error(
                        editor,
                        &mut messages,
                        error.into(),
                        &crate::text_part(source, input),
                    ));
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if matches!(name, "lspsymbols" | "lspworkspace") {
                let result = match name {
                    "lspworkspace" => editor.request_lsp_symbols(Some(command.arguments), silence),
                    _ if command.arguments.is_empty() => editor.request_lsp_symbols(None, silence),
                    _ => Err("E488: Trailing characters".into()),
                };
                return match result {
                    Err(_) if silence == ExSilence::MessagesAndErrors => Ok(Vec::new()),
                    Err(error) => Err(report_command_error(editor, &mut messages, error)),
                    result => result,
                };
            }
            if matches!(name, "lspformat" | "lspformatcheck") {
                let result = (|| {
                    if !command.arguments.is_empty() {
                        return Err("E488: Trailing characters".into());
                    }
                    let lines = if command.range == RangeSpec::Default {
                        None
                    } else {
                        let range = crate::address::resolve_file(editor, &command.range, source)?;
                        let first = range.first.checked_sub(1).ok_or("E16: Invalid range")?;
                        Some(first..range.last)
                    };
                    editor.request_lsp_format(lines, name == "lspformatcheck", silence)
                })();
                return match result {
                    Err(_) if silence == ExSilence::MessagesAndErrors => Ok(Vec::new()),
                    Err(error) => Err(report_command_error(editor, &mut messages, error)),
                    result => result,
                };
            }
            if matches!(
                name,
                "lsphover"
                    | "lspdefinition"
                    | "lspreferences"
                    | "lspdiagnostics"
                    | "lspdiagnext"
                    | "lspdiagprev"
            ) {
                if !command.arguments.is_empty() {
                    return Err("E488: Trailing characters".to_owned());
                }
                return match name {
                    "lsphover" => editor.request_lsp_hover(),
                    "lspdefinition" if command.force => editor.request_lsp_definition_list(),
                    "lspdefinition" => editor.request_lsp_definition(),
                    "lspreferences" => editor.request_lsp_references(command.force),
                    "lspdiagnostics" => editor.list_lsp_diagnostics(),
                    "lspdiagnext" => editor.step_lsp_diagnostic(true),
                    _ => editor.step_lsp_diagnostic(false),
                };
            }
            if name == "redraw" {
                if !command.arguments.is_empty() {
                    if silence != ExSilence::MessagesAndErrors {
                        let mut diagnostic = ByteText::from("E488: Trailing characters: ");
                        diagnostic.push_text(&crate::text_part(source, command.arguments));
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            diagnostic,
                            &crate::text_part(source, input),
                        ));
                    }
                } else {
                    if command.force {
                        editor.request_terminal_redraw();
                    }
                    editor.clear_message();
                    messages.clear();
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if matches!(name, "clearjumps" | "jumps") {
                if !command.arguments.is_empty() {
                    if silence == ExSilence::MessagesAndErrors {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    return Err(report_command_error(
                        editor,
                        &mut messages,
                        "E488: Trailing characters".into(),
                    ));
                }
                if name == "clearjumps" {
                    editor.clear_jumps();
                } else {
                    editor.show_jumps(&mut messages, silence != ExSilence::Inherit);
                    if editor.defer_paged_ex_text(&crate::text_part(source, remaining)) {
                        return Ok(Vec::new());
                    }
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if tab_navigation {
                if let Err(error) = tabs::execute(editor, &command)
                    && silence != ExSilence::MessagesAndErrors
                {
                    return Err(report_command_error(editor, &mut messages, error));
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if name == "enew" {
                if !command.arguments.is_empty() {
                    if suppress_file_errors {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    if silence == ExSilence::Messages {
                        let error = format!("E488: Trailing characters: {}", command.arguments);
                        return Err(report_command_error(editor, &mut messages, error));
                    }
                    return Err("enewにファイル名は指定できません".into());
                }
                let background = if silence != ExSilence::Inherit
                    && !messages.is_empty()
                    && !remaining.is_empty()
                    && line_edit_background.is_none()
                {
                    editor.capture_ex_line_edit_background()
                } else {
                    None
                };
                let effects = match editor.execute_empty_file_with_silence(command.force, silence) {
                    Err(_) if suppress_file_errors => {
                        editor.clear_message();
                        editor.report_text_cursor_message_lines(messages.clone());
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) => {
                        if !remaining.is_empty() {
                            editor.preserve_ex_command_register();
                        }
                        return Err(if silence == ExSilence::Messages {
                            report_command_error(editor, &mut messages, error)
                        } else {
                            error
                        });
                    }
                    Ok(effects) => effects,
                };
                if let [Effect::SaveFile { request, .. }] = effects.as_slice() {
                    editor.defer_ex_after_save(*request, crate::text_part(source, remaining))?;
                    if silence != ExSilence::Inherit {
                        editor.retain_file_transition_messages(
                            *request,
                            ExSilence::Inherit,
                            messages.clone(),
                        );
                    }
                    return Ok(effects);
                }
                if silence != ExSilence::Inherit {
                    editor.report_text_cursor_message_lines(messages.clone());
                }
                line_edit_background = line_edit_background.or(background);
                input = remaining;
                resolved.clear();
                continue;
            }
            if command.implicit && command.arguments.is_empty() && command.terminator != Some('|') {
                let range = crate::address::resolve_jump(editor, &command.range, source)
                    .inspect_err(|message| {
                        crate::address::report_error(editor, message);
                    })?;
                editor.execute_address_jump(range.last);
                input = remaining;
                resolved.clear();
                continue;
            }
            if command.command.is_print() {
                let output_was_open = editor.history_output().is_some();
                let initial_messages = messages.len();
                if let Err(error) =
                    print::execute(editor, &command, input, source, &mut messages, silence)
                {
                    if silence != ExSilence::MessagesAndErrors {
                        if let Some(background) = line_edit_background.take() {
                            editor.defer_paged_ex_text(&ByteText::default());
                            editor.use_ex_line_edit_background(background);
                        }
                        return Err(error);
                    }
                    messages.truncate(initial_messages);
                    editor.clear_message();
                    if !messages.is_empty() {
                        editor.report_text_cursor_message_lines(messages.clone());
                    }
                }
                if !output_was_open
                    && editor.history_output().is_some()
                    && let Some(background) = line_edit_background.take()
                {
                    editor.use_ex_line_edit_background(background);
                }
                if editor.defer_paged_ex_text(&crate::text_part(source, remaining)) {
                    return Ok(Vec::new());
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if global {
                let mut prior_messages = if silence == ExSilence::Messages {
                    messages.clone()
                } else {
                    Vec::new()
                };
                let result = crate::global::execute(editor, &command, source, messages, silence);
                return match result {
                    Err(_) if silence == ExSilence::MessagesAndErrors => Ok(Vec::new()),
                    Err(error) if silence == ExSilence::Messages && error.contains('\n') => {
                        prior_messages.extend(error.lines().map(|line| line.to_owned().into()));
                        editor.report_text_cursor_message_lines(prior_messages);
                        Err(editor.message().expect("global error report").to_owned())
                    }
                    Err(error) if silence == ExSilence::Messages => {
                        Err(report_command_error(editor, &mut prior_messages, error))
                    }
                    result => result,
                };
            }
            if matches!(name, "read" | "write")
                && (command.arguments.starts_with('!') || (name == "read" && command.force))
            {
                let script =
                    if command.arguments.starts_with('!') && !(name == "read" && command.force) {
                        &command.arguments[1..]
                    } else {
                        command.arguments
                    };
                let expansion =
                    crate::shell::expand(editor, &crate::text_part(source, script), &resolved);
                let expansion = match expansion {
                    Err(_) if suppress_file_errors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    result => result.inspect_err(|error| {
                        crate::filename::report_expansion_error(editor, error)
                    })?,
                };
                let ready = matches!(&expansion, crate::shell::Expansion::Ready(..));
                let effects = match expansion {
                    crate::shell::Expansion::Ready(value, diagnostic) => {
                        let mode = if name == "read" {
                            rv_engine::ShellIoMode::Read
                        } else {
                            rv_engine::ShellIoMode::Write
                        };
                        let range = file_range.expect("shell file range");
                        let lines = if name == "read" {
                            range.first.saturating_sub(1)..range.last
                        } else {
                            range.first.max(1) - 1..range.last.max(1)
                        };
                        editor.execute_shell_io_configured_with_silence(
                            &value,
                            lines,
                            mode,
                            diagnostic,
                            file_options,
                            silence,
                        )
                    }
                    crate::shell::Expansion::Modify(path, modifiers) => editor.modify_ex_filename(
                        path,
                        modifiers,
                        pending_input,
                        std::mem::take(&mut resolved),
                    ),
                    crate::shell::Expansion::Environment(path) => editor
                        .expand_ex_filename_environment(
                            path,
                            pending_input,
                            std::mem::take(&mut resolved),
                        ),
                };
                match effects {
                    Ok(effects) => {
                        if ready
                            && !remaining.is_empty()
                            && !editor.defer_shell_ex_text(crate::text_part(source, remaining))
                        {
                            input = remaining;
                            resolved.clear();
                            continue;
                        }
                        if silence != ExSilence::Inherit {
                            if ready {
                                editor.retain_silent_shell_io_messages(messages);
                            } else {
                                editor.retain_filename_messages(messages);
                            }
                        }
                        return Ok(effects);
                    }
                    Err(_) if suppress_file_errors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) if silence == ExSilence::Messages => {
                        return Err(report_command_error(editor, &mut messages, error));
                    }
                    Err(error) => return Err(error),
                }
            }
            if shell || quickfix_program {
                // Vim replaces `$*` in 'makeprg'/'grepprg' with the rest of
                // the whole line before it looks for `|`, so a bar can end
                // up inside or after the program's own arguments.
                let mut program_rest = None;
                let text = if quickfix_program {
                    let start = command.arguments.as_ptr() as usize - input.as_ptr() as usize;
                    let line = crate::text_part(source, &input[start..]);
                    let replaced = editor.quickfix_program_text(name != "make", line.as_str());
                    let (program, rest) = split_program_bar(&replaced);
                    program_rest = Some(rv_engine::ByteText::from(rest));
                    rv_engine::ByteText::from(program.as_str())
                } else {
                    crate::text_part(source, command.arguments)
                };
                let expansion = crate::shell::expand(editor, &text, &resolved);
                let expansion = match expansion {
                    Err(_) if suppress_shell_errors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    result => result.inspect_err(|error| {
                        crate::filename::report_expansion_error(editor, error)
                    })?,
                };
                let ready = matches!(&expansion, crate::shell::Expansion::Ready(..));
                let effects = match expansion {
                    crate::shell::Expansion::Ready(value, _) if quickfix_program => {
                        use rv_engine::quickfix::QuickfixProgram;
                        let program = match name {
                            "make" => QuickfixProgram::Make,
                            "grep" => QuickfixProgram::Grep,
                            _ => QuickfixProgram::GrepAdd,
                        };
                        editor.run_quickfix_tool(program, &value, command.force, silence)
                    }
                    crate::shell::Expansion::Ready(value, diagnostic) => {
                        if command.range == RangeSpec::Default {
                            editor.execute_shell_os_with_silence(&value, diagnostic, silence)
                        } else {
                            let range = file_range.expect("filter range");
                            editor.execute_filter_os_with_mark_policy(
                                &value,
                                range.first.max(1) - 1..range.last.max(1),
                                diagnostic,
                                silence,
                                command.keep_marks,
                            )
                        }
                    }
                    crate::shell::Expansion::Modify(path, modifiers) => editor.modify_ex_filename(
                        path,
                        modifiers,
                        pending_input,
                        std::mem::take(&mut resolved),
                    ),
                    crate::shell::Expansion::Environment(path) => editor
                        .expand_ex_filename_environment(
                            path,
                            pending_input,
                            std::mem::take(&mut resolved),
                        ),
                };
                return match effects {
                    Ok(effects) => {
                        let rest = program_rest
                            .clone()
                            .unwrap_or_else(|| crate::text_part(source, remaining));
                        if ready && !rest.is_empty() {
                            editor.defer_shell_ex_text(rest);
                        }
                        if silence != ExSilence::Inherit {
                            if !ready {
                                editor.retain_filename_messages(messages);
                            } else if command.range != RangeSpec::Default {
                                editor.retain_silent_shell_io_messages(messages);
                            }
                        }
                        Ok(effects)
                    }
                    Err(_) if suppress_shell_errors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) if silence == ExSilence::Messages => {
                        Err(report_command_error(editor, &mut messages, error))
                    }
                    Err(error) => Err(error),
                };
            }
            if name == "normal" {
                let result =
                    crate::address::resolve(editor, &command.range, source).and_then(|resolved| {
                        let lines = (command.range != RangeSpec::Default)
                            .then_some(resolved.first.max(1) - 1..resolved.last.max(1));
                        editor.execute_normal_with_silence(
                            &crate::text_part(source, command.arguments),
                            lines,
                            !command.force,
                            &crate::text_part(source, remaining),
                            silence,
                        )
                    });
                return match result {
                    Err(_) if silence == ExSilence::MessagesAndErrors => Ok(Vec::new()),
                    other => other,
                };
            }
            if matches!(name, "substitute" | "&" | "~") {
                editor.take_substitute_reports();
                if let Err(failure) = crate::substitute::execute(editor, &command, source, silence)
                {
                    use crate::substitute::Failure;
                    let (error, executed) = match failure {
                        Failure::InvalidCommand(error) => (error, false),
                        Failure::Execution(error) => (error, true),
                    };
                    if silence == ExSilence::MessagesAndErrors {
                        editor.clear_message();
                        editor.report_text_cursor_message_lines(messages.clone());
                        if executed {
                            input = remaining;
                            resolved.clear();
                            continue;
                        }
                        return Ok(Vec::new());
                    }
                    if messages.is_empty() {
                        return Err(error);
                    }
                    if editor.message() == Some(error.as_str())
                        && let Some(lines) = editor.text_cursor_message_lines()
                    {
                        messages.extend_from_slice(lines);
                    } else {
                        messages.push(command_error_line(editor, error));
                    }
                    editor.report_text_cursor_message_lines(messages);
                    return Err(editor
                        .message()
                        .expect("substitution error report")
                        .to_owned());
                }
                let reports = editor.take_substitute_reports();
                let printed = !reports.is_empty();
                if printed {
                    messages.extend(reports);
                    editor.report_text_cursor_message_lines(messages.clone());
                }
                if let Some(effect) =
                    editor.take_readonly_warning_effect_text(&crate::text_part(source, remaining))
                {
                    return Ok(vec![effect]);
                }
                if let Some(effects) = editor
                    .take_startup_substitute_load_text(&crate::text_part(source, remaining))?
                {
                    return Ok(effects);
                }
                if editor.substitution_is_waiting() {
                    editor.defer_substitute_text(&crate::text_part(source, remaining));
                    return Ok(vec![Effect::ContinueInput]);
                }
                if silence != ExSilence::Inherit
                    && editor.message().is_none()
                    && !messages.is_empty()
                {
                    editor.report_text_cursor_message_lines(messages.clone());
                }
                if printed && editor.defer_paged_ex_text(&crate::text_part(source, remaining)) {
                    return Ok(Vec::new());
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if is_mapping {
                let arguments = crate::text_part(source, command.arguments);
                let prior_messages = messages.len();
                if let Err(error) =
                    mapping::execute(editor, &command, &arguments, silence, &mut messages)
                    && silence != ExSilence::MessagesAndErrors
                {
                    if !messages.is_empty() {
                        return Err(report_command_error(editor, &mut messages, error));
                    }
                    mapping::report_error(editor, &error);
                    return Err(error);
                }
                if messages[prior_messages..]
                    .iter()
                    .any(rv_engine::MessageLine::is_ex_error)
                {
                    editor.report_text_cursor_message_lines(messages);
                    return Err(editor.message().expect("mapping diagnostic").to_owned());
                }
                if editor.defer_paged_ex_text(&crate::text_part(source, remaining)) {
                    return Ok(Vec::new());
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if name == "undolist" {
                if command.force || !command.arguments.is_empty() {
                    if silence == ExSilence::MessagesAndErrors {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    if silence == ExSilence::Messages {
                        let mut error = ByteText::from("E488: Trailing characters: ");
                        error.push_text(&crate::text_part(source, command.arguments));
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error,
                            &crate::text_part(source, input),
                        ));
                    }
                    return Err("undolistに!や引数は指定できません".into());
                }
                if silence != ExSilence::Inherit {
                    input = remaining;
                    resolved.clear();
                    continue;
                }
                return Ok(editor.execute_undolist_with_messages(
                    &crate::text_part(source, remaining),
                    messages,
                ));
            }
            if name == "undo" {
                if command.arguments.is_empty() && editor.ex_current_line() < 0 {
                    crate::address::resolve(editor, &command.range, source)?;
                }
                if command.force {
                    return Err("undoに!は指定できません".into());
                }
                let argument = if command.arguments.is_empty() {
                    None
                } else {
                    let bytes = crate::text_part(source, command.arguments).to_bytes();
                    let digits = bytes
                        .iter()
                        .take_while(|byte| byte.is_ascii_digit())
                        .count();
                    let whitespace = bytes[digits..]
                        .iter()
                        .take_while(|byte| matches!(byte, b' ' | b'\t'))
                        .count();
                    let tail = &bytes[digits + whitespace..];
                    if digits == 0 || !tail.is_empty() {
                        if silence == ExSilence::MessagesAndErrors {
                            input = remaining;
                            resolved.clear();
                            continue;
                        }
                        let mut error = ByteText::from("E488: Trailing characters: ");
                        error.push_text(&ByteText::from_bytes(tail));
                        let end = command.arguments.as_ptr() as usize - input.as_ptr() as usize
                            + command.arguments.len();
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error,
                            &crate::text_part(source, &input[..end]),
                        ));
                    }
                    Some(history_number(&bytes[..digits]))
                };
                let single_address = matches!(&command.range, RangeSpec::Addresses { addresses, .. } if addresses.len() == 1);
                let result = if single_address
                    || command.range == RangeSpec::Default && argument.is_some()
                {
                    let sequence = match argument {
                        Some(sequence) => sequence,
                        None => usize::try_from(
                            crate::address::evaluate(editor, &command.range, source)?.last,
                        )
                        .map_err(|_| "E16: Invalid range".to_owned())?,
                    };
                    editor
                        .with_ex_silence(silence, |editor| {
                            editor.execute_ex_absolute_undo(sequence)
                        })
                        .inspect_err(|_| {
                            if silence != ExSilence::MessagesAndErrors && !remaining.is_empty() {
                                editor.preserve_ex_command_register();
                            }
                        })
                } else {
                    editor.ensure_modifiable().map(|()| {
                        editor.with_ex_silence(silence, Editor::execute_ex_undo);
                    })
                };
                if let Err(error) = result {
                    match silence {
                        ExSilence::MessagesAndErrors => {}
                        ExSilence::Messages => {
                            return Err(report_command_error(editor, &mut messages, error));
                        }
                        ExSilence::Inherit => return Err(error),
                    }
                }
                if let Some(effect) =
                    editor.take_readonly_warning_effect_text(&crate::text_part(source, remaining))
                {
                    return Ok(vec![effect]);
                }
                if let Some(effect) =
                    editor.take_history_report_effect_text(&crate::text_part(source, remaining))
                {
                    return Ok(vec![effect]);
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if matches!(name, "earlier" | "later") {
                if command.force {
                    return Err("履歴移動の!は指定できません".into());
                }
                let count = match history_count(command.arguments) {
                    Ok(count) => count,
                    Err(_) if silence == ExSilence::MessagesAndErrors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) => {
                        if !remaining.is_empty() {
                            editor.preserve_ex_command_register();
                        }
                        if silence == ExSilence::Messages {
                            let mut diagnostic = ByteText::from("E475: Invalid argument: ");
                            diagnostic.push_text(&crate::text_part(source, command.arguments));
                            return Err(report_source_command_error(
                                editor,
                                &mut messages,
                                diagnostic,
                                &crate::text_part(source, input),
                            ));
                        }
                        return Err(error);
                    }
                };
                editor.with_ex_silence(silence, |editor| match count {
                    HistoryCount::Changes(count) => {
                        editor.execute_ex_history(name == "later", count)
                    }
                    HistoryCount::Files(count) => {
                        editor.execute_ex_file_history(name == "later", count)
                    }
                    HistoryCount::Seconds(seconds) => {
                        let step = if name == "earlier" {
                            seconds.wrapping_neg()
                        } else {
                            seconds
                        };
                        editor.execute_ex_time_history(step);
                    }
                });
                if let Some(effect) =
                    editor.take_readonly_warning_effect_text(&crate::text_part(source, remaining))
                {
                    return Ok(vec![effect]);
                }
                if let Some(effect) =
                    editor.take_history_report_effect_text(&crate::text_part(source, remaining))
                {
                    return Ok(vec![effect]);
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if matches!(name, "set" | "setlocal" | "setglobal") {
                if let Some(effects) = crate::options::execute_set(
                    editor,
                    &crate::text_part(source, command.arguments),
                    &crate::text_part(source, remaining),
                    &mut messages,
                    crate::options::SetMode {
                        name,
                        one_column: command.force,
                        silence,
                    },
                    std::mem::take(&mut continuing_set),
                )? {
                    return Ok(effects);
                }
                if editor.defer_paged_ex_text(&crate::text_part(source, remaining)) {
                    return Ok(Vec::new());
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if line_operator || line_transfer || put {
                let range = match crate::address::resolve(editor, &command.range, source) {
                    Ok(range) => range,
                    Err(_) if silence == ExSilence::MessagesAndErrors => return Ok(Vec::new()),
                    Err(error) if put => {
                        let error = match error.as_str() {
                            crate::LINE_OUT_OF_RANGE => "E16: Invalid range",
                            crate::BACKWARDS_RANGE => "E493: Backwards range given",
                            _ => return Err(report_command_error(editor, &mut messages, error)),
                        };
                        let input = (remaining.as_ptr() as usize)
                            .checked_sub(input.as_ptr() as usize)
                            .and_then(|end| end.checked_sub(1))
                            .and_then(|end| input.get(..end))
                            .unwrap_or(input)
                            .trim_end_matches([' ', '\t']);
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error.into(),
                            &crate::text_part(source, input),
                        ));
                    }
                    Err(error) => return Err(error),
                };
                let version = editor.buffer().version();
                let background =
                    if name != "yank" && !remaining.is_empty() && line_edit_background.is_none() {
                        editor.capture_ex_line_edit_background()
                    } else {
                        None
                    };
                let result = if line_operator {
                    let old_count = editor.buffer().line_count();
                    crate::line_operation::execute(editor, &command, range, silence).map(
                        |(redraw, yank_report)| {
                            redraw_after_delete |= redraw;
                            let removed = old_count.saturating_sub(editor.buffer().line_count());
                            if let Some(report) = editor.ex_delete_line_report(removed, silence) {
                                delete_report = Some(report.clone());
                                messages.push(report);
                                editor.report_text_cursor_message_lines(messages.clone());
                            }
                            if let Some(report) = yank_report {
                                messages.push(report);
                                if let [report] = messages.as_slice() {
                                    editor.show_yank_report(report.clone());
                                } else {
                                    editor.report_text_cursor_message_lines(messages.clone());
                                }
                            }
                        },
                    )
                } else if put {
                    let argument = command.arguments;
                    let register = argument
                        .chars()
                        .next()
                        .and_then(rv_engine::RegisterName::new);
                    let trailing = if register.is_some() {
                        &argument[1..]
                    } else {
                        argument
                    }
                    .trim_start_matches([' ', '\t']);
                    if !trailing.is_empty() {
                        if silence == ExSilence::MessagesAndErrors {
                            return Ok(Vec::new());
                        }
                        let mut error = ByteText::from("E488: Trailing characters: ");
                        error.push_text(&crate::text_part(source, trailing));
                        let end =
                            argument.as_ptr() as usize + argument.len() - input.as_ptr() as usize;
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error,
                            &crate::text_part(source, &input[..end]),
                        ));
                    }
                    let old_count = editor.buffer().line_count();
                    let result = if name == "iput" {
                        editor.execute_ex_indented_put(range.last, command.force, register, silence)
                    } else {
                        editor.execute_ex_put(range.last, command.force, register, silence)
                    };
                    if let Some(report) = editor.ex_put_report(
                        editor.buffer().line_count().saturating_sub(old_count),
                        silence,
                    ) {
                        messages.push(report);
                        editor.report_text_cursor_message_lines(messages.clone());
                    }
                    if let Err(error) = result
                        && silence != ExSilence::MessagesAndErrors
                    {
                        return Err(report_command_error(editor, &mut messages, error));
                    }
                    Ok(())
                } else {
                    crate::line_transfer::execute(
                        editor,
                        &command,
                        source,
                        range,
                        silence,
                        &mut messages,
                    )
                };
                if editor.buffer().version() != version && line_edit_background.is_none() {
                    line_edit_background = background;
                }
                if silence != ExSilence::MessagesAndErrors {
                    result?;
                }
                if let Some(effect) = editor.take_readonly_line_warning_effect(
                    &crate::text_part(source, remaining),
                    &messages,
                ) {
                    return Ok(vec![effect]);
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            let initial_buffer_line = if buffer_add && command.arguments.starts_with('+') {
                let end = crate::plus_command_word_end(command.arguments);
                let word = &command.arguments.as_bytes()[1..end];
                command.arguments = crate::plus_command_tail(command.arguments, end);
                (!word.is_empty() && word.iter().all(u8::is_ascii_digit))
                    .then(|| history_number(word).saturating_sub(1))
            } else {
                None
            };
            if argument_edit && command.arguments.starts_with("++") {
                if suppress_file_errors {
                    input = remaining;
                    resolved.clear();
                    continue;
                }
                return Err(report_command_error(
                    editor,
                    &mut messages,
                    "E474: Invalid argument".into(),
                ));
            }
            let plus_command =
                if (edit || create_window || buffer_switch) && command.arguments.starts_with('+') {
                    let end = crate::plus_command_word_end(command.arguments);
                    let word = crate::text_part(source, &command.arguments[1..end]);
                    command.arguments = crate::plus_command_tail(command.arguments, end);
                    let mut unquoted = ByteText::default();
                    let mut chars = word.as_str().char_indices();
                    while let Some((at, c)) = chars.next() {
                        let (at, c) = if c == '\\' {
                            chars.next().unwrap_or((at, c))
                        } else {
                            (at, c)
                        };
                        unquoted.push_text(&word.slice(at..at + c.len_utf8()));
                    }
                    Some(if unquoted.is_empty() {
                        "$".into()
                    } else {
                        unquoted
                    })
                } else {
                    None
                };
            let append = name == "write" && command.arguments.starts_with('>');
            if append {
                let Some(target) = command.arguments.strip_prefix(">>") else {
                    let error = "E494: Use w or w>>".to_owned();
                    return Err(report_command_error(editor, &mut messages, error));
                };
                command.arguments = target.trim_start_matches([' ', '\t']);
            }
            let mut filename_diagnostic = None;
            let argument_position = if replacement {
                Some(0)
            } else if argument_add {
                match buffers::argument_range(editor, &command.range, 0) {
                    Ok(range) => Some(*range.end()),
                    Err(_) if suppress_file_errors => {
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    Err(error) => return Err(report_command_error(editor, &mut messages, error)),
                }
            } else {
                None
            };
            let mut replacement_paths = None;
            let path = if matches!(name, "read" | "edit" | "write" | "wq")
                || create_window
                || add_file
            {
                let candidates = match name {
                    "edit" | "split" | "vsplit" | "tabnew" | "badd" | "balt" => {
                        editor.file_alias_candidates(false)
                    }
                    "write" | "wq" => editor.file_alias_candidates(true),
                    _ => Vec::new(),
                };
                let words = crate::text_part(source, command.arguments);
                let mut answers = resolved.iter();
                let path = if argument_position.is_some() {
                    argument_filenames(editor, &words, &mut answers, argument_edit)
                } else {
                    filename(
                        editor,
                        &words,
                        &mut answers,
                        |path| {
                            !candidates.is_empty()
                                && (editor.fileignorecase()
                                    || !editor.is_known_buffer_path(path, write))
                        },
                        name == "read",
                    )
                };
                let path = match path {
                    Err(_) if (edit || add_file) && suppress_file_errors => {
                        editor.clear_message();
                        editor.report_text_cursor_message_lines(messages.clone());
                        input = remaining;
                        resolved.clear();
                        continue;
                    }
                    result => result.inspect_err(|error| {
                        crate::filename::report_expansion_error(editor, error)
                    })?,
                };
                match path {
                    Filename::Ready(path, diagnostic) => {
                        filename_diagnostic = diagnostic;
                        path
                    }
                    Filename::Arguments(paths, diagnostic) => {
                        if replacement {
                            replacement_paths = Some(paths);
                        } else {
                            editor.add_arguments(
                                argument_position.expect("argument insertion position"),
                                paths,
                            );
                        }
                        filename_diagnostic = diagnostic;
                        None
                    }
                    path => {
                        let effects = match path {
                            Filename::Resolve(path) => editor.resolve_ex_filename_with_history(
                                path,
                                pending_input,
                                resolved,
                            ),
                            Filename::Match(path) => editor.match_ex_filename(
                                path,
                                pending_input,
                                resolved,
                                candidates,
                                edit || write || create_window || add_file,
                            ),
                            Filename::Expand(pattern) => {
                                editor.expand_ex_filename(pattern, pending_input, resolved)
                            }
                            Filename::Modify(path, modifiers) => {
                                editor.modify_ex_filename(path, modifiers, pending_input, resolved)
                            }
                            Filename::Environment(path) => {
                                editor.expand_ex_filename_environment(path, pending_input, resolved)
                            }
                            Filename::Ready(..) | Filename::Arguments(..) => unreachable!(),
                        }?;
                        if write
                            || (name == "read" || edit || create_window || add_file)
                                && silence != ExSilence::Inherit
                        {
                            editor.retain_filename_messages(messages);
                        }
                        if (edit || add_file) && silence != ExSilence::Inherit {
                            editor.retain_pending_edit_filename_silence(silence);
                        }
                        return Ok(effects);
                    }
                }
            } else {
                None
            };
            if buffer_add || name == "argadd" {
                if buffer_add {
                    if let Some(path) = path {
                        editor.add_file_buffer(path, initial_buffer_line, name == "balt");
                    } else if !suppress_file_errors {
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            "E471: Argument required".into(),
                            &crate::text_part(source, input),
                        ));
                    }
                }
                if let Some(diagnostic) = filename_diagnostic {
                    editor.report_ex_diagnostic(
                        diagnostic.message,
                        rv_engine::ExWarningPolicy::Continue,
                    );
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            let operation = match name {
                _ if replacement => FileCommand::ReplaceArguments {
                    paths: replacement_paths.expect("resolved argument list"),
                    split: name == "snext",
                    force: command.force,
                },
                "argedit" => FileCommand::Argument {
                    index: argument_position.expect("argument insertion position"),
                    force: command.force,
                },
                _ if buffer_switch => {
                    let arguments = crate::text_part(source, command.arguments);
                    let dequoted = crate::dequote_ex_argument(&arguments, false);
                    let arguments = dequoted.as_ref().unwrap_or(&arguments);
                    let navigation = command.command.navigation_name();
                    let operation = if argument_navigation {
                        buffers::argument_target(editor, navigation, &command.range, arguments).map(
                            |index| {
                                if name != navigation {
                                    FileCommand::SplitArgument { index }
                                } else {
                                    FileCommand::Argument {
                                        index,
                                        force: command.force,
                                    }
                                }
                            },
                        )
                    } else {
                        let target = if buffer_navigation {
                            buffers::step_target(editor, navigation, &command.range, arguments)
                        } else {
                            buffers::target(editor, &command.range, arguments)
                        };
                        target.map(|target| {
                            if name != navigation {
                                FileCommand::SplitBuffer { target }
                            } else {
                                FileCommand::SwitchBuffer {
                                    target,
                                    force: command.force,
                                }
                            }
                        })
                    };
                    match operation {
                        Ok(operation) => operation,
                        Err(_) if suppress_file_errors => {
                            editor.clear_message();
                            input = remaining;
                            resolved.clear();
                            continue;
                        }
                        Err(error) => {
                            return Err(report_source_command_error(
                                editor,
                                &mut messages,
                                error,
                                &crate::text_part(source, input),
                            ));
                        }
                    }
                }
                "tabnew" => FileCommand::TabNew {
                    position: window_count
                        .map(|count| usize::try_from(count).unwrap_or(usize::MAX)),
                    path,
                },
                "split" | "vsplit" => FileCommand::Split {
                    direction: if name == "split" {
                        rv_engine::SplitDirection::Horizontal
                    } else {
                        rv_engine::SplitDirection::Vertical
                    },
                    size: window_count
                        .filter(|&size| size != 0)
                        .map(|size| u16::try_from(size).unwrap_or(u16::MAX)),
                    path,
                },
                "read" => FileCommand::Read {
                    path,
                    after: file_range.expect("read range").last,
                },
                "edit" => FileCommand::Edit {
                    path,
                    force: command.force,
                },
                "write" | "wq" => {
                    let range = file_range.expect("write range");
                    let lines = range.first.max(1) - 1..range.last.max(1);
                    if append {
                        FileCommand::AppendRange {
                            path,
                            force: command.force,
                            lines,
                        }
                    } else {
                        FileCommand::WriteRange {
                            path,
                            force: command.force,
                            quit: name == "wq",
                            lines,
                        }
                    }
                }
                "quit" => {
                    let original = crate::text_part(source, command.arguments);
                    let unquoted = crate::dequote_ex_argument(&original, false);
                    let argument_text = unquoted.as_ref().unwrap_or(&original);
                    let arguments = argument_text.as_str();
                    let digits = arguments.bytes().take_while(u8::is_ascii_digit).count();
                    let trailing = arguments[digits..].trim_matches([' ', '\t']);
                    let error =
                        if digits > 0 && arguments[..digits].bytes().all(|byte| byte == b'0') {
                            Some(ByteText::from("E939: Positive count required"))
                        } else if !trailing.is_empty() && !trailing.starts_with(['|', '"']) {
                            let mut error = ByteText::from("E488: Trailing characters: ");
                            error.push_text(&crate::text_part(argument_text, trailing));
                            Some(error)
                        } else {
                            None
                        };
                    if let Some(error) = error {
                        if suppress_file_errors {
                            input = remaining;
                            resolved.clear();
                            continue;
                        }
                        let start = command.arguments.as_ptr() as usize - input.as_ptr() as usize;
                        let mut line = crate::text_part(source, &input[..start]);
                        line.push_text(argument_text);
                        return Err(report_source_command_error(
                            editor,
                            &mut messages,
                            error,
                            &line,
                        ));
                    }
                    let addressed_window = if digits != 0 {
                        Some(arguments[..digits].parse::<usize>().unwrap_or(usize::MAX))
                    } else if let RangeSpec::Addresses { addresses, .. } = &command.range {
                        addresses.last().and_then(|address| match address.base {
                            crate::AddressBase::Line(number) => usize::try_from(number).ok(),
                            _ => None,
                        })
                    } else {
                        None
                    };
                    if let Some(number) = addressed_window {
                        let windows = editor.window_areas();
                        let window =
                            windows[number.saturating_sub(1).min(windows.len() - 1)].window;
                        FileCommand::QuitWindow {
                            window,
                            force: command.force,
                        }
                    } else {
                        FileCommand::Quit {
                            force: command.force,
                        }
                    }
                }
                "recover" => {
                    if command.force || !command.arguments.is_empty() {
                        return Err("recoverの追加引数や強制指定には未対応です".into());
                    }
                    FileCommand::Recover
                }
                _ => return Err(format!("未実装のExコマンドです: {name}")),
            };
            let read_current_file = name == "read" && command.arguments == "%";
            let effects = match editor.execute_file_command_configured_with_silence(
                operation,
                file_options,
                silence,
            ) {
                Err(_) if suppress_file_errors => {
                    if edit || file_transition {
                        editor.clear_message();
                    }
                    editor.report_text_cursor_message_lines(messages.clone());
                    input = remaining;
                    resolved.clear();
                    continue;
                }
                Err(error) if edit || file_transition => {
                    if edit && !remaining.is_empty() && error.starts_with("E37:") {
                        editor.preserve_ex_command_register();
                    }
                    return Err(if silence == ExSilence::Messages {
                        report_command_error(editor, &mut messages, error)
                    } else {
                        error
                    });
                }
                result => result?,
            };
            if (edit || create_window || buffer_switch || name == "quit") && effects.is_empty() {
                if edit && let Some(diagnostic) = filename_diagnostic {
                    editor.report_ex_diagnostic(
                        diagnostic.message,
                        rv_engine::ExWarningPolicy::Continue,
                    );
                }
                if let Some(mut command) = plus_command {
                    if edit {
                        return Ok(editor.execute_loaded_edit_command(
                            &command,
                            crate::text_part(source, remaining),
                            silence,
                            messages,
                        ));
                    }
                    if !remaining.is_empty() {
                        command.push_text(&" | ".into());
                        command.push_text(&crate::text_part(source, remaining));
                    }
                    return self.execute_resolved_with_messages(
                        editor,
                        &command,
                        Vec::new(),
                        messages,
                        false,
                    );
                }
                input = remaining;
                resolved.clear();
                continue;
            }
            if let Some(request) = effects.iter().find_map(|effect| match effect {
                Effect::WarnReadonly { request } => Some(*request),
                _ => None,
            }) {
                if read_current_file {
                    editor.mark_current_file_read(request);
                }
                editor.defer_ex_after_readonly(
                    request,
                    crate::text_part(source, remaining),
                    filename_diagnostic,
                )?;
                return Ok(effects);
            }
            if let Some(request) = effects.iter().find_map(|effect| match effect {
                Effect::SaveFile { request, .. } | Effect::RecoverFile { request, .. } => {
                    Some(*request)
                }
                _ => None,
            }) {
                if edit || buffer_switch {
                    editor.defer_edit_after_autowrite(
                        request,
                        crate::text_part(source, remaining),
                        plus_command.clone(),
                    )?;
                    if silence != ExSilence::Inherit {
                        editor.retain_file_transition_messages(request, silence, messages.clone());
                    }
                } else {
                    editor.defer_ex_after_save(request, crate::text_part(source, remaining))?;
                    if write {
                        editor.retain_write_messages(request, std::mem::take(&mut messages));
                    } else if file_transition && silence != ExSilence::Inherit {
                        editor.retain_file_transition_messages(
                            request,
                            ExSilence::Inherit,
                            messages.clone(),
                        );
                    }
                }
            }
            if let Some(request) = effects.iter().find_map(|effect| match effect {
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    Some(*request)
                }
                _ => None,
            }) {
                let after = crate::text_part(source, remaining);
                if read_current_file {
                    editor.mark_current_file_read(request);
                }
                if let Some(command) = plus_command {
                    editor.defer_edit_command_after_load(request, command, after)?;
                } else if name == "read" && !messages.is_empty() {
                    editor.defer_read_after_ex_output(request, after, &messages)?;
                } else {
                    editor.defer_ex_after_load(request, after)?;
                }
                if (edit || buffer_switch) && silence != ExSilence::Inherit {
                    editor.retain_file_transition_messages(request, silence, messages.clone());
                }
            }
            if let Some(message) = filename_diagnostic {
                editor.report_ex_diagnostic(
                    message.message,
                    if name == "edit" {
                        rv_engine::ExWarningPolicy::Continue
                    } else {
                        rv_engine::ExWarningPolicy::Stop
                    },
                );
            }
            return Ok(effects);
        }
    }
}

fn execute_window_command(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
) -> Result<(), &'static str> {
    use rv_engine::WindowFocus;
    let arguments = command.arguments.trim_end_matches([' ', '\t']);
    let mut keys = arguments.chars();
    let key = keys.next().ok_or("E471: Argument required")?;
    if keys.next().is_some() {
        return Err("E474: Invalid argument");
    }
    let focus = WindowFocus::from_key(key);
    let reorder = rv_engine::WindowReorder::from_key(key);
    if focus.is_none() && reorder.is_none() && key != 'T' {
        return Err("E474: Invalid argument");
    }
    let count = if command.range == RangeSpec::Default {
        None
    } else {
        let numbered = matches!(focus, Some(WindowFocus::Next | WindowFocus::Reverse))
            || reorder == Some(rv_engine::WindowReorder::Exchange);
        let areas = editor.window_areas();
        let (mut current, last) = if numbered {
            let index = areas
                .iter()
                .position(|area| area.window == editor.active_window_id())
                .expect("active window");
            (index as i64 + 1, areas.len())
        } else {
            (editor.ex_current_line(), editor.buffer().line_count())
        };
        let range =
            crate::range::evaluate_range_addresses(&command.range, &mut current, last, |_, _| {
                Err("E16: Invalid range".into())
            })
            .map_err(|_| "E16: Invalid range")?;
        if range.first > range.last {
            return Err("E493: Backwards range given");
        }
        if range.first < 0 || (numbered && range.last > last as i64) {
            return Err("E16: Invalid range");
        }
        Some(u32::try_from(range.last.max(1)).unwrap_or(u32::MAX))
    };
    if key == 'T' {
        editor.move_window_to_tab(count, command.silence.with_parent(editor.ex_silence()));
    } else if let Some(action) = reorder {
        editor.reorder_window(action, count)?;
    } else if let Some(focus) = focus {
        editor.focus_window(focus, count);
    }
    Ok(())
}

fn silence_prefix(silence: ExSilence) -> &'static str {
    match silence {
        ExSilence::Inherit => "",
        ExSilence::Messages => "silent ",
        ExSilence::MessagesAndErrors => "silent! ",
    }
}

pub(super) fn search_wrap_message(forward: bool) -> &'static str {
    if forward {
        "search hit BOTTOM, continuing at TOP"
    } else {
        "search hit TOP, continuing at BOTTOM"
    }
}

fn command_error_line(editor: &Editor, error: String) -> rv_engine::MessageLine {
    if editor.message() == Some(error.as_str()) {
        rv_engine::MessageLine::new(
            editor.message_bytes().unwrap_or(error.as_bytes()).to_vec(),
            editor.presentation_message().unwrap_or(&error).to_owned(),
        )
    } else {
        error.into()
    }
}

fn report_source_command_error(
    editor: &mut Editor,
    messages: &mut Vec<rv_engine::MessageLine>,
    error: ByteText,
    input: &ByteText,
) -> String {
    if let Some(wrap) = editor
        .message()
        .filter(|message| message.starts_with("search hit "))
    {
        messages.push(rv_engine::MessageLine::new(
            editor.message_bytes().unwrap_or(wrap.as_bytes()).to_vec(),
            editor.presentation_message().unwrap_or(wrap).to_owned(),
        ));
    }
    let mut bytes = error.to_bytes();
    if !editor.global_is_active() && !editor.ex_range_confirmation_is_interactive() {
        bytes.extend_from_slice(b": ");
        bytes.extend(input.to_bytes());
    }
    let display = rv_engine::format_native_message(&bytes, false);
    messages.push(rv_engine::MessageLine::new(
        bytes,
        display.display().to_owned(),
    ));
    editor.report_text_cursor_message_lines(messages.clone());
    editor.message().expect("modifiable error").to_owned()
}

fn report_command_error(
    editor: &mut Editor,
    messages: &mut Vec<rv_engine::MessageLine>,
    error: String,
) -> String {
    let wrap = editor
        .message()
        .filter(|message| message.starts_with("search hit "))
        .map(str::to_owned);
    let mut prefix = wrap.into_iter().collect::<Vec<_>>();
    if error.starts_with("E486:")
        && editor.option("wrapscan") == Some(&rv_engine::OptionValue::Bool(true))
    {
        prefix.push(search_wrap_message(editor.search_forward()).to_owned());
    }
    let error = match error.as_str() {
        "マークがありません" => "E20: Mark not set".to_owned(),
        crate::LINE_OUT_OF_RANGE => "E16: Invalid range".to_owned(),
        _ => error,
    };
    let mut bytes = prefix.join("\n").into_bytes();
    if !bytes.is_empty() {
        bytes.push(b'\n');
    }
    let display = if editor.message() == Some(error.as_str()) {
        bytes.extend_from_slice(editor.message_bytes().unwrap_or(error.as_bytes()));
        editor.presentation_message().unwrap_or(&error).to_owned()
    } else {
        bytes.extend_from_slice(error.as_bytes());
        error
    };
    messages.push(rv_engine::MessageLine::new(bytes, display));
    editor.report_text_cursor_message_lines(messages.clone());
    editor
        .message()
        .expect("command validation error")
        .to_owned()
}

enum Filename {
    Arguments(Vec<PathBuf>, Option<rv_engine::FilenameDiagnostic>),
    Ready(Option<PathBuf>, Option<rv_engine::FilenameDiagnostic>),
    Match(PathBuf),
    Resolve(PathBuf),
    Modify(PathBuf, String),
    Environment(PathBuf),
    Expand(PathBuf),
}

fn vimgrep(
    editor: &mut Editor,
    command: &crate::ParsedCommand<'_>,
    source: &ByteText,
    remaining: &str,
) -> Result<Vec<Effect>, String> {
    use rv_engine::quickfix::{QuickfixUpdate, VimgrepPath};
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};

    let limit = match &command.range {
        RangeSpec::Default => 0,
        RangeSpec::Addresses { addresses, .. } => match addresses.as_slice() {
            [
                crate::Address {
                    base: crate::AddressBase::Line(count),
                    offset: 0,
                    ..
                },
            ] => *count,
            _ => return Err("E16: Invalid range".into()),
        },
        RangeSpec::Whole => return Err("E16: Invalid range".into()),
    };
    let arguments = command.arguments;
    let (pattern, files) = crate::vimgrep_arguments(arguments, editor.magic())
        .ok_or("E682: Invalid search pattern or delimiter")?;
    let flags = if pattern.start != 0 {
        &arguments[pattern.end + pattern.start..files]
    } else {
        ""
    };
    if flags.contains('f') {
        return Err("Fuzzy vimgrep matching is not supported".into());
    }
    let pattern = crate::text_part(source, &arguments[pattern]);
    let mut files = arguments[files..].trim_start_matches([' ', '\t']);
    if files.is_empty() {
        return Err("E683: File name missing or invalid pattern".into());
    }
    let mut paths = Vec::new();
    while !files.is_empty() {
        let end = crate::plus_command_word_end(files);
        let word = &files[..end];
        match word {
            "%" | "#" => {
                let path =
                    editor
                        .ex_filename(word.as_bytes()[0] as char)
                        .ok_or(if word == "%" {
                            crate::filename::UNNAMED_FILENAME
                        } else {
                            crate::filename::MISSING_ALTERNATE_FILENAME
                        })?;
                paths.push(VimgrepPath::File(path.to_path_buf()));
            }
            "##" => paths.extend(
                editor
                    .argument_list()
                    .iter()
                    .cloned()
                    .map(VimgrepPath::File),
            ),
            _ => {
                let text = crate::text_part(source, word);
                let text = crate::dequote_ex_argument(&text, false).unwrap_or(text);
                paths.push(VimgrepPath::Pattern(
                    OsString::from_vec(text.to_bytes()).into(),
                ));
            }
        }
        files = files[end..].trim_start_matches([' ', '\t']);
    }
    if paths.is_empty() {
        return Err(crate::filename::EMPTY_FILENAME.into());
    }
    let limit = if limit == 0 {
        usize::MAX
    } else {
        usize::try_from(limit).unwrap_or(usize::MAX)
    };
    let query = editor.vimgrep_query(pattern, paths, flags.contains('g'), limit)?;
    let name = command.command.name;
    let update = if name == "vimgrepadd" {
        QuickfixUpdate::Append
    } else {
        QuickfixUpdate::Replace
    };
    let bang = if command.force { "!" } else { "" };
    let effects = editor.start_vimgrep(
        format!(":{name}{bang} {arguments}"),
        query,
        !flags.contains('j'),
        command.force,
        update,
    )?;
    let request = editor.quickfix_read_request().expect("vimgrep request");
    editor.defer_ex_after_quickfix(request, crate::text_part(source, remaining))?;
    Ok(effects)
}

fn argument_filenames(
    editor: &Editor,
    source: &ByteText,
    resolved: &mut std::slice::Iter<'_, PathBuf>,
    edit: bool,
) -> Result<Filename, String> {
    let mut paths = Vec::new();
    let mut rest = source.as_str().trim_start_matches([' ', '\t']);
    if rest.is_empty() {
        if edit {
            return Err("E471: Argument required".into());
        }
        paths.push(editor.ex_filename('%').ok_or("E32: No file name")?.into());
    }
    let mut diagnostic = None;
    while !rest.is_empty() {
        let mut quoted = false;
        let mut chars = rest.char_indices();
        let mut end = rest.len();
        while let Some((at, c)) = chars.next() {
            match c {
                '\\' => {
                    chars.next();
                }
                '`' => quoted = !quoted,
                ' ' | '\t' if !quoted => {
                    end = at;
                    break;
                }
                _ => {}
            }
        }
        let word = &rest[..end];
        if word == "##" {
            if editor.argument_list().is_empty() {
                return Err(crate::filename::EMPTY_FILENAME.into());
            }
            paths.extend_from_slice(editor.argument_list());
        } else {
            match filename(
                editor,
                &crate::text_part(source, word),
                resolved,
                |_| false,
                false,
            )? {
                Filename::Ready(Some(path), warning) => {
                    paths.push(path);
                    diagnostic = warning.or(diagnostic);
                }
                pending => return Ok(pending),
            }
        }
        rest = rest[end..].trim_start_matches([' ', '\t']);
    }
    Ok(Filename::Arguments(paths, diagnostic))
}

fn filename(
    editor: &Editor,
    source: &ByteText,
    resolved: &mut std::slice::Iter<'_, PathBuf>,
    match_alias: impl Fn(&Path) -> bool,
    read: bool,
) -> Result<Filename, String> {
    use std::{
        ffi::OsString,
        os::unix::ffi::{OsStrExt, OsStringExt},
    };
    let unquoted = crate::dequote_ex_argument(source, true);
    let source = unquoted.as_ref().unwrap_or(source);
    let argument = source.as_str();
    let startup_read_name = if read && argument != "%" {
        editor.startup_read_argument_name()
    } else {
        None
    };
    let to_path = |text: &ByteText| PathBuf::from(OsString::from_vec(text.to_bytes()));
    let mut diagnostic = None;
    if argument.is_empty() {
        return Ok(Filename::Ready(None, None));
    }
    let mut path = ByteText::default();
    let mut expand_tilde = true;
    let mut needs_expansion = false;
    let mut pattern = ByteText::default();
    let mut chars = argument.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let variable = if c == '<' {
            crate::filename::variable_at(&argument[at..])
        } else {
            None
        };
        match c {
            '\\' => {
                let Some((escaped_at, escaped)) = chars.next() else {
                    path.push('\\');
                    pattern.push('\\');
                    break;
                };
                if path.is_empty() && escaped == '~' {
                    expand_tilde = false;
                }
                let literal = source.slice(escaped_at..escaped_at + escaped.len_utf8());
                path.push_text(&literal);
                // The command separator is already quoted at the Ex level.
                // Keeping that backslash in the glob would turn the pipe into alternation.
                if escaped != '|' {
                    pattern.push('\\');
                }
                pattern.push_text(&literal);
            }
            '%' | '#' | '<' if c != '<' || variable.is_some() => {
                let argument_list = argument[at..].starts_with("##");
                let oldfile = crate::filename::oldfile_reference(&argument[at..]);
                let (number, used) = if c == '#' {
                    crate::filename::filename_number(&argument[at + 1..])
                } else {
                    (0, 0)
                };
                for _ in 0..used {
                    chars.next();
                }
                let (value, unnamed) = if argument_list {
                    chars.next();
                    (crate::filename::argument_list(editor)?, false)
                } else if let Some((index, count)) = oldfile {
                    for _ in 1..count {
                        chars.next();
                    }
                    (
                        crate::filename::oldfile_name(editor, index)?.to_vec(),
                        false,
                    )
                } else if let Some(token) = variable {
                    for _ in token[1..].bytes() {
                        chars.next();
                    }
                    (crate::filename::expand_variable(editor, token)?, false)
                } else {
                    let (buffer, name) = if number == 0 {
                        let name = editor.ex_filename(c);
                        (
                            editor.ex_filename_buffer(c),
                            if c == '%' {
                                startup_read_name.or(name)
                            } else {
                                name
                            },
                        )
                    } else {
                        (
                            editor.buffer_id_by_number(number as u32),
                            editor.buffer_name_by_number(number as u32),
                        )
                    };
                    if buffer.is_none() {
                        return Err(crate::filename::MISSING_ALTERNATE_FILENAME.into());
                    }
                    (
                        name.map_or_else(Vec::new, |path| path.as_os_str().as_bytes().to_vec()),
                        name.is_none(),
                    )
                };
                let suffix_at = chars.peek().map_or(argument.len(), |(at, _)| *at);
                let suffix = &argument[suffix_at..];
                let (value, used) = if variable.is_some_and(crate::filename::is_cursor_text) {
                    (value, 0)
                } else if suffix.starts_with('<') {
                    if unnamed {
                        return Err(crate::filename::UNNAMED_FILENAME.into());
                    }
                    let value = crate::filename::without_extension(value);
                    if value.is_empty() {
                        return Err(crate::filename::EMPTY_FILENAME.into());
                    }
                    (value, 1)
                } else if argument_list {
                    (value, 0)
                } else {
                    match crate::filename::modify(
                        editor,
                        &value,
                        &source.slice(suffix_at..source.len()),
                        resolved,
                        unnamed,
                    )? {
                        crate::filename::Modified::Ready(value, used, message) => {
                            diagnostic = message.or(diagnostic);
                            (value, used)
                        }
                        crate::filename::Modified::Io(path, modifiers) => {
                            return Ok(
                                if modifiers == ":p"
                                    && !path.as_os_str().as_bytes().starts_with(b"~")
                                {
                                    Filename::Resolve(path)
                                } else {
                                    Filename::Modify(path, modifiers)
                                },
                            );
                        }
                    }
                };
                for _ in suffix[..used].chars() {
                    chars.next();
                }
                let value = match crate::filename::expand_replacement_environment(value, resolved) {
                    Ok(expanded) => expanded,
                    Err(path) => return Ok(Filename::Environment(path)),
                };
                if argument_list {
                    pattern.push_text(&ByteText::from_bytes(&value));
                    path.push_text(&ByteText::from_bytes(
                        &crate::filename::unquote_argument_list(value),
                    ));
                } else {
                    let value = ByteText::from_bytes(&value);
                    for (at, c) in value.as_str().char_indices() {
                        // The input enables globbing. Once enabled, wildcards
                        // from substituted filenames contribute to the pattern.
                        if "$`'\\|".contains(c) {
                            pattern.push('\\');
                        }
                        pattern.push_text(&value.slice(at..at + c.len_utf8()));
                    }
                    path.push_text(&value);
                }
            }
            c @ ('*' | '?' | '[' | '$' | '`' | '{' | '\'') => {
                needs_expansion = true;
                path.push(c);
                pattern.push(c);
            }

            _ => {
                needs_expansion |=
                    c == '~' && at == 0 && !matches!(argument.as_bytes().get(1), None | Some(b'/'));
                let literal = source.slice(at..at + c.len_utf8());
                path.push_text(&literal);
                pattern.push_text(&literal);
            }
        }
    }
    let ready = |value: PathBuf, diagnostic, resolved: &mut std::slice::Iter<'_, PathBuf>| {
        if match_alias(&value) {
            match resolved.next() {
                Some(path) => Filename::Ready(Some(path.clone()), diagnostic),
                None => Filename::Match(value),
            }
        } else {
            Filename::Ready(Some(value), diagnostic)
        }
    };
    if needs_expansion {
        return Ok(match resolved.next() {
            Some(value) => ready(value.clone(), diagnostic, resolved),
            None => Filename::Expand(to_path(&pattern)),
        });
    }
    if expand_tilde && (path.as_str() == "~" || path.as_str().starts_with("~/")) {
        return Ok(match resolved.next() {
            Some(value) => ready(value.clone(), diagnostic, resolved),
            None => Filename::Modify(to_path(&path), ":p".into()),
        });
    }
    Ok(ready(to_path(&path), diagnostic, resolved))
}

fn absolute_address(line: i64) -> String {
    if line < 0 {
        format!("0{line}")
    } else {
        line.to_string()
    }
}
fn numeric_range(first: i64, last: i64) -> RangeSpec<'static> {
    let address = |line: i64| crate::Address {
        base: crate::AddressBase::Line(line.max(0) as u64),
        offset: line.min(0),
        search_offset: None,
    };
    RangeSpec::Addresses {
        addresses: vec![address(first), address(last)],
        separators: vec![crate::Separator::Comma],
    }
}

/// Split a `:make`/`:grep` command line at its first `|` (Vim's
/// `separate_nextcmd()` for these commands: `\|` and `Ctrl-V |` stay as a
/// literal bar without the escape, `"` does not start a comment).
fn split_program_bar(text: &str) -> (String, &str) {
    let mut program = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '\u{16}' => {
                if let Some((_, next)) = chars.next() {
                    program.push(c);
                    program.push(next);
                }
            }
            '\\' if chars.peek().is_some_and(|&(_, next)| next == '|') => {
                chars.next();
                program.push('|');
            }
            '|' => return (program, &text[at + 1..]),
            _ => program.push(c),
        }
    }
    (program, "")
}
