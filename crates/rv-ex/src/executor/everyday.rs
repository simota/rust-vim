//! Execution of the everyday Ex commands implemented in
//! `rv_engine::ex_everyday`, plus the commands that are spelled in terms of
//! existing ones (`:xit`, `:update`, `:new`, ...).

use crate::{ParsedCommand, RangeSpec};
use rv_engine::{
    Alignment, ByteText, Editor, Effect, ExSilence, MessageLine, SortNumber, SortOptions,
};

pub(super) fn handles(name: &str) -> bool {
    matches!(
        name,
        "sort"
            | "join"
            | ">"
            | "<"
            | "left"
            | "center"
            | "right"
            | "retab"
            | "nohlsearch"
            | "Explorer"
            | "palette"
            | "colorscheme"
            | "highlight"
            | "registers"
            | "display"
            | "marks"
            | "mark"
            | "k"
            | "delmarks"
            | "ls"
            | "buffers"
            | "files"
            | "args"
            | "argdedupe"
            | "argdelete"
            | "bdelete"
            | "xit"
            | "exit"
            | "update"
            | "qall"
            | "quitall"
            | "close"
            | "only"
            | "new"
            | "vnew"
            | "tabs"
    ) || is_quickfix(name)
}

/// The quickfix commands handled here (`:make` and `:grep` run through
/// the shell path of the executor instead).
pub(super) fn is_quickfix(name: &str) -> bool {
    matches!(
        name,
        "cc" | "cabove"
            | "cbelow"
            | "cbefore"
            | "cafter"
            | "cnext"
            | "cNext"
            | "cprevious"
            | "cfirst"
            | "crewind"
            | "clast"
            | "cnfile"
            | "cNfile"
            | "cpfile"
            | "Cfilter"
            | "clist"
            | "cfile"
            | "caddfile"
            | "caddbuffer"
            | "cgetfile"
            | "cbuffer"
            | "cgetbuffer"
            | "copen"
            | "cclose"
            | "colder"
            | "cnewer"
            | "chistory"
            | "cbottom"
            | "cwindow"
            | "lspquickfix"
            | "lspquickfixadd"
    )
}

/// How many addresses the command was given (Vim's `addr_count`), before
/// the executor resolves them.
pub(super) fn address_count(range: &RangeSpec<'_>) -> usize {
    match range {
        RangeSpec::Default => 0,
        RangeSpec::Whole => 2,
        RangeSpec::Addresses { addresses, .. } => addresses.len(),
    }
}

/// What the executor loop does after one of these commands.
pub(super) enum Outcome {
    /// Run the remaining commands on the line.
    Continue,
    /// Stop with this result.
    Return(Result<Vec<Effect>, String>),
    /// Execute this text in place of the command and the rest of the line.
    Rewrite(ByteText),
}

struct Context<'a, 'b> {
    editor: &'a mut Editor,
    command: &'a ParsedCommand<'b>,
    input: &'b str,
    source: &'a ByteText,
    remaining: &'b str,
    messages: &'a mut Vec<MessageLine>,
    silence: ExSilence,
}

impl Context<'_, '_> {
    fn fail(&mut self, error: impl Into<String>) -> Outcome {
        if self.silence == ExSilence::MessagesAndErrors {
            self.editor.clear_message();
            return Outcome::Continue;
        }
        Outcome::Return(Err(super::report_command_error(
            self.editor,
            self.messages,
            error.into(),
        )))
    }

    fn finish(&mut self, result: Result<(), String>) -> Outcome {
        match result {
            Ok(()) => Outcome::Continue,
            Err(error) => self.fail(error),
        }
    }

    fn arguments(&self) -> &str {
        self.command.arguments
    }

    fn quickfix_title(&self) -> String {
        let end = self.command.arguments.as_ptr() as usize - self.input.as_ptr() as usize
            + self.command.arguments.len();
        format!(":{}", self.input[..end].trim())
    }

    fn no_arguments(&mut self) -> Option<Outcome> {
        if self.arguments().trim().is_empty() {
            None
        } else {
            let error = format!("E488: Trailing characters: {}", self.arguments().trim());
            Some(self.fail(error))
        }
    }

    /// 1-based inclusive lines of the evaluated range.
    fn lines(&self, whole_by_default: bool) -> (usize, usize) {
        let count = self.editor.buffer().line_count();
        let current = self.editor.cursor().0 + 1;
        match &self.command.range {
            RangeSpec::Default if whole_by_default => (1, count),
            RangeSpec::Default => (current, current),
            RangeSpec::Whole => (1, count),
            RangeSpec::Addresses { addresses, .. } => {
                let line = |address: &crate::Address| match address.base {
                    crate::AddressBase::Line(line) => {
                        (line as i64 + address.offset).clamp(1, count as i64) as usize
                    }
                    _ => current,
                };
                let first = addresses.first().map_or(current, line);
                let last = addresses.last().map_or(current, line);
                (first.min(last), first.max(last))
            }
        }
    }

    /// The text that selected this command up to its name: modifiers and range.
    fn prefix(&self) -> &str {
        let start = self.command.arguments.as_ptr() as usize - self.input.as_ptr() as usize;
        let head = self.input[..start].trim_end_matches([' ', '\t']);
        let head = head.strip_suffix('!').unwrap_or(head);
        head.trim_end_matches(|c: char| c.is_ascii_alphabetic())
    }

    /// `replacement` followed by the rest of the command line.
    fn rewrite(&self, replacement: &str, keep_arguments: bool) -> Outcome {
        let mut text = ByteText::from(self.prefix());
        text.push_text(&replacement.into());
        if keep_arguments && !self.arguments().is_empty() {
            text.push(' ');
            text.push_text(&crate::text_part(self.source, self.arguments()));
        }
        if !self.remaining.is_empty() {
            let separator = if self.command.terminator == Some('\n') {
                "\n"
            } else {
                " | "
            };
            text.push_text(&separator.into());
            text.push_text(&crate::text_part(self.source, self.remaining));
        }
        Outcome::Rewrite(text)
    }

    fn bang(&self) -> &'static str {
        if self.command.force { "!" } else { "" }
    }

    /// A count argument: `:join 3`, `:> 2`.
    fn count(&mut self, text: &str) -> Result<Option<usize>, String> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(None);
        }
        let digits = text.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return Err(format!("E488: Trailing characters: {text}"));
        }
        if !text[digits..].trim().is_empty() {
            return Err(format!(
                "E488: Trailing characters: {}",
                text[digits..].trim()
            ));
        }
        match text[..digits].parse::<usize>() {
            Ok(0) => Err("E939: Positive count required".into()),
            Ok(count) => Ok(Some(count)),
            Err(_) => Ok(Some(usize::MAX)),
        }
    }

    /// The result of a command that may start I/O: the rest of the line
    /// runs when it finishes.
    fn effects(&mut self, result: Result<Vec<Effect>, String>) -> Outcome {
        let effects = match result {
            Ok(effects) => effects,
            Err(error) => return self.fail(error),
        };
        if effects.is_empty() {
            return Outcome::Continue;
        }
        let rest = crate::text_part(self.source, self.remaining);
        let deferred = effects.iter().find_map(|effect| match effect {
            Effect::ReadQuickfix { request, .. } => Some((*request, 0)),
            Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                Some((*request, 1))
            }
            Effect::SaveFile { request, .. } => Some((*request, 2)),
            _ => None,
        });
        let result = match deferred {
            Some((request, 0)) => self.editor.defer_ex_after_quickfix(request, rest),
            Some((request, 1)) => self.editor.defer_ex_after_load(request, rest),
            Some((request, _)) => self.editor.defer_ex_after_save(request, rest),
            None => Ok(()),
        };
        match result {
            Ok(()) => Outcome::Return(Ok(effects)),
            Err(error) => Outcome::Return(Err(error)),
        }
    }

    /// The number a quickfix command was given, as a count argument or as
    /// its last address (`:3cc`, `:cc 3`); `None` when there is neither.
    fn quickfix_number(&mut self, address_count: usize) -> Result<Option<usize>, String> {
        let arguments = self.arguments().to_owned();
        if let Some(count) = self.count(&arguments)? {
            return Ok(Some(count));
        }
        if address_count == 0 {
            return Ok(None);
        }
        let RangeSpec::Addresses { addresses, .. } = &self.command.range else {
            return Ok(None);
        };
        let Some(address) = addresses.last() else {
            return Ok(None);
        };
        let base = match address.base {
            crate::AddressBase::Line(number) => i64::try_from(number).unwrap_or(i64::MAX),
            crate::AddressBase::Current => self.editor.quickfix_index() as i64,
            crate::AddressBase::Last => self.editor.quickfix_len() as i64,
            _ => return Err("E16: Invalid range".into()),
        };
        let number = base.saturating_add(address.offset);
        if number < 0 {
            return Err("E16: Invalid range".into());
        }
        Ok(Some(number as usize))
    }

    fn quickfix_numeric_count(&mut self, address_count: usize) -> Result<Option<usize>, String> {
        match &self.command.range {
            RangeSpec::Whole => Err("E16: Invalid range".into()),
            RangeSpec::Addresses { addresses, .. }
                if addresses
                    .iter()
                    .any(|a| !matches!(a.base, crate::AddressBase::Line(_))) =>
            {
                Err("E16: Invalid range".into())
            }
            _ => self
                .quickfix_number(address_count)
                .map(|count| count.map(|n| n.max(1))),
        }
    }

    fn show_listing(&mut self) -> Outcome {
        if self
            .editor
            .defer_paged_ex_text(&crate::text_part(self.source, self.remaining))
        {
            return Outcome::Return(Ok(Vec::new()));
        }
        Outcome::Continue
    }
}

fn sort_options(
    arguments: &str,
    force: bool,
) -> Result<(SortOptions, Option<(usize, usize)>), String> {
    let mut options = SortOptions {
        reverse: force,
        ..SortOptions::default()
    };
    let mut pattern = None;
    let mut chars = arguments.char_indices();
    while let Some((at, c)) = chars.next() {
        let number = match c {
            ' ' | '\t' => continue,
            '"' => break,
            'i' => {
                options.ignore_case = true;
                continue;
            }
            'r' => {
                options.use_match = true;
                continue;
            }
            'u' => {
                options.unique = true;
                continue;
            }
            'n' => SortNumber::Decimal,
            'x' => SortNumber::Hex,
            'o' => SortNumber::Octal,
            'b' => SortNumber::Binary,
            'f' => SortNumber::Float,
            c if c.is_ascii_alphabetic() => {
                return Err(format!("E474: Invalid argument: {}", &arguments[at..]));
            }
            delimiter if pattern.is_none() => {
                let start = at + delimiter.len_utf8();
                let mut end = None;
                while let Some((at, c)) = chars.next() {
                    if c == '\\' {
                        chars.next();
                    } else if c == delimiter {
                        end = Some(at);
                        break;
                    }
                }
                let Some(end) = end else {
                    return Err("E682: Invalid search pattern or delimiter".into());
                };
                pattern = Some((start, end));
                continue;
            }
            _ => return Err(format!("E488: Trailing characters: {}", &arguments[at..])),
        };
        if options.number.is_some_and(|previous| previous != number) {
            return Err("E474: Invalid argument".into());
        }
        options.number = Some(number);
    }
    Ok((options, pattern))
}

/// Where in the command line the command sits.
pub(super) struct Invocation<'a> {
    /// Addresses given before evaluation (Vim's `addr_count`).
    pub(super) address_count: usize,
    /// This command's text, from modifiers and range on.
    pub(super) input: &'a str,
    /// The commands after it on the line.
    pub(super) remaining: &'a str,
    pub(super) silence: ExSilence,
}

pub(super) fn execute(
    editor: &mut Editor,
    command: &ParsedCommand<'_>,
    invocation: Invocation<'_>,
    source: &ByteText,
    messages: &mut Vec<MessageLine>,
) -> Outcome {
    let Invocation {
        address_count,
        input,
        remaining,
        silence,
    } = invocation;
    let mut context = Context {
        editor,
        command,
        input,
        source,
        remaining,
        messages,
        silence,
    };
    let context = &mut context;
    let force = command.force;
    match command.command.name {
        name if is_quickfix(name) => quickfix(context, name, address_count),
        "sort" => {
            let (mut options, pattern) = match sort_options(context.arguments(), force) {
                Ok(parsed) => parsed,
                Err(error) => return context.fail(error),
            };
            if let Some((start, end)) = pattern {
                options.pattern = Some(crate::text_part(
                    context.source,
                    &context.arguments()[start..end],
                ));
            }
            let (first, last) = context.lines(true);
            let result = context.editor.sort_lines(first - 1, last - 1, &options);
            context.finish(result)
        }
        "join" => {
            let (mut first, mut last) = context.lines(false);
            let count = match context.count(command.arguments) {
                Ok(count) => count,
                Err(error) => return context.fail(error),
            };
            let line_count = context.editor.buffer().line_count();
            if let Some(count) = count {
                first = last;
                last = last.saturating_add(count - 1).min(line_count);
            }
            if first == last {
                // `:2,2join` and `:5join 1` do nothing; `:join` and `:join 1`
                // take the next line too (Vim counts the count as an address).
                if address_count + usize::from(count.is_some()) < 2 && last < line_count {
                    last += 1;
                }
            }
            let result = context.editor.join_lines(first - 1, last - 1, !force);
            context.finish(result)
        }
        ">" | "<" => {
            let symbol = command.command.name.chars().next().expect("shift symbol");
            let repeated = command
                .arguments
                .chars()
                .take_while(|&c| c == symbol || c == ' ' || c == '\t')
                .filter(|&c| c == symbol)
                .count();
            let rest_at = command
                .arguments
                .char_indices()
                .find(|&(_, c)| c != symbol && c != ' ' && c != '\t')
                .map_or(command.arguments.len(), |(at, _)| at);
            let (mut first, mut last) = context.lines(false);
            match context.count(&command.arguments[rest_at..]) {
                Ok(Some(count)) => {
                    first = last;
                    last = last
                        .saturating_add(count - 1)
                        .min(context.editor.buffer().line_count());
                }
                Ok(None) => {}
                Err(error) => return context.fail(error),
            }
            let amount = u32::try_from(repeated + 1).unwrap_or(u32::MAX);
            let result = context
                .editor
                .shift_lines_ex(first - 1, last - 1, symbol == '<', amount);
            context.finish(result)
        }
        name @ ("left" | "center" | "right") => {
            let alignment = match name {
                "left" => Alignment::Left,
                "center" => Alignment::Center,
                _ => Alignment::Right,
            };
            let argument = command.arguments.trim();
            let width = if argument.is_empty() {
                None
            } else if let Ok(width) = argument.parse::<u16>() {
                Some(width)
            } else {
                return context.fail(format!("E475: Invalid argument: {argument}"));
            };
            let (first, last) = context.lines(false);
            let result = context
                .editor
                .align_lines(first - 1, last - 1, alignment, width);
            context.finish(result)
        }
        "retab" => {
            let argument = command.arguments.trim();
            let tabstop = if argument.is_empty() {
                None
            } else {
                match argument.parse::<usize>() {
                    Ok(value) if value <= 9999 => Some(value),
                    _ => return context.fail(format!("E475: Invalid argument: {argument}")),
                }
            };
            let (first, last) = context.lines(true);
            let result = context
                .editor
                .retab_lines(first - 1, last - 1, tabstop, force);
            context.finish(result)
        }
        "nohlsearch" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            context.editor.suppress_search_highlights();
            Outcome::Continue
        }
        "Explorer" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            let effects = context.editor.toggle_file_tree();
            context.effects(Ok(effects))
        }
        "palette" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            context
                .editor
                .open_command_palette(crate::COMMANDS.iter().map(|c| c.name));
            Outcome::Continue
        }
        "colorscheme" => {
            let name = command.arguments.trim();
            if name.is_empty() {
                if silence == ExSilence::Inherit {
                    context
                        .editor
                        .report_message(context.editor.syntax_colors().scheme().into());
                }
            } else if let Err(error) = context.editor.set_colorscheme(name) {
                return context.fail(error);
            }
            Outcome::Continue
        }
        "highlight" => {
            let show = silence == ExSilence::Inherit;
            match context
                .editor
                .highlight(command.arguments, force, show, context.messages)
            {
                Ok(true) if show => context.show_listing(),
                Ok(_) => Outcome::Continue,
                Err(error) => context.fail(error),
            }
        }
        "registers" | "display" => {
            if silence != ExSilence::Inherit {
                return Outcome::Continue;
            }
            let names: String = command
                .arguments
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            context.editor.show_registers(&names, context.messages);
            context.show_listing()
        }
        "marks" => {
            if silence != ExSilence::Inherit {
                return Outcome::Continue;
            }
            let names: String = command
                .arguments
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            match context.editor.show_marks(&names, context.messages) {
                Ok(()) => context.show_listing(),
                Err(error) => context.fail(error),
            }
        }
        "delmarks" => {
            let result = context.editor.delete_marks(command.arguments, force);
            context.finish(result)
        }
        "mark" | "k" => {
            let (_, last) = context.lines(false);
            let result = context.editor.set_line_mark(command.arguments, last - 1);
            context.finish(result)
        }
        "ls" | "buffers" | "files" => {
            if silence != ExSilence::Inherit {
                return Outcome::Continue;
            }
            context
                .editor
                .show_buffers_filtered(force, command.arguments, context.messages);
            context.show_listing()
        }
        "args" | "tabs" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            if silence == ExSilence::Inherit {
                if command.command.name == "tabs" {
                    context.editor.show_tabs(context.messages);
                } else {
                    context.editor.show_arguments(context.messages);
                }
            }
            context.show_listing()
        }
        "argdedupe" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            context.editor.deduplicate_arguments();
            Outcome::Continue
        }
        "argdelete" => {
            let mut args = command.arguments.trim_start_matches([' ', '\t']);
            if !args.is_empty() {
                if command.range != RangeSpec::Default {
                    return context.fail("E474: Invalid argument");
                }
                let mut patterns = Vec::new();
                while !args.is_empty() {
                    let end = crate::plus_command_word_end(args);
                    let word = crate::text_part(source, &args[..end]);
                    patterns.push(crate::dequote_ex_argument(&word, false).unwrap_or(word));
                    args = args[end..].trim_start_matches(|c: char| c.is_ascii_whitespace());
                }
                let result = context.editor.delete_argument_patterns(&patterns);
                return context.finish(result);
            }
            match super::buffers::argument_range(context.editor, &command.range, 1) {
                Ok(range) => {
                    context
                        .editor
                        .delete_arguments(*range.start() - 1..*range.end());
                    Outcome::Continue
                }
                Err(error) => context.fail(error),
            }
        }
        "bdelete" => {
            let arguments = crate::text_part(context.source, command.arguments);
            let target = match super::buffers::target(context.editor, &command.range, &arguments) {
                Ok(target) => target,
                Err(error) => {
                    let error = error.as_str().to_owned();
                    return context.fail(error);
                }
            };
            let result = context.editor.delete_buffer(target, force);
            context.effects(result)
        }
        "xit" | "exit" => {
            if context.editor.is_modified() {
                context.rewrite(&format!("wq{}", context.bang()), true)
            } else {
                context.rewrite(&format!("quit{}", context.bang()), false)
            }
        }
        "update" => {
            if context.editor.is_modified() {
                context.rewrite(&format!("write{}", context.bang()), true)
            } else {
                Outcome::Continue
            }
        }
        "qall" | "quitall" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            match context.editor.quit_all(force) {
                Ok(effects) => Outcome::Return(Ok(effects)),
                Err(error) => context.fail(error),
            }
        }
        "close" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            match context.editor.close_window(force) {
                Ok(effects) if effects.is_empty() => Outcome::Continue,
                Ok(effects) => Outcome::Return(Ok(effects)),
                Err(error) => context.fail(error),
            }
        }
        "only" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            let result = context.editor.only_window(force);
            context.finish(result)
        }
        "new" | "vnew" => {
            let split = if command.command.name == "new" {
                "split"
            } else {
                "vsplit"
            };
            if command.arguments.trim().is_empty() {
                context.rewrite(&format!("{split} | enew"), false)
            } else {
                context.rewrite(split, true)
            }
        }
        name => unreachable!("not an everyday command: {name}"),
    }
}

fn quickfix(context: &mut Context<'_, '_>, name: &str, address_count: usize) -> Outcome {
    use rv_engine::quickfix::{QuickfixMove, QuickfixSource, QuickfixUpdate};
    let update = match name {
        "caddfile" | "caddbuffer" | "lspquickfixadd" => QuickfixUpdate::Append,
        _ => QuickfixUpdate::Replace,
    };
    let force = context.command.force;
    match name {
        "lspquickfix" | "lspquickfixadd" => {
            let argument = context.arguments();
            let severity = if argument.is_empty() {
                rv_engine::DiagnosticSeverity::Hint
            } else if let Some(severity) = crate::LSP_DIAGNOSTIC_SEVERITIES
                .into_iter()
                .find(|severity| severity.label() == argument)
            {
                severity
            } else {
                return context.fail(format!("E474: Invalid argument: {argument}"));
            };
            let bang = context.bang();
            let title = format!(":{name}{bang} {argument}").trim_end().to_owned();
            let result = context.editor.lsp_quickfix(force, severity, update, title);
            if result == Ok(0) && context.silence == ExSilence::Inherit {
                context
                    .editor
                    .report_text_cursor_message("LSP: 診断はありません".into());
            }
            context.finish(result.map(|_| ()))
        }
        "cc" | "crewind" | "cfirst" | "clast" => {
            let number = match context.quickfix_number(address_count) {
                Ok(number) => number,
                Err(error) => return context.fail(error),
            };
            let number = number.unwrap_or(match name {
                "cc" => 0,
                "crewind" | "cfirst" => 1,
                _ => 32767,
            });
            let result = context
                .editor
                .quickfix_jump(QuickfixMove::Number(number), force);
            context.effects(result)
        }
        "cabove" | "cbelow" | "cbefore" | "cafter" => {
            use rv_engine::quickfix::QuickfixDirection;
            let count = match context.quickfix_numeric_count(address_count) {
                Ok(count) => count.unwrap_or(1),
                Err(error) => return context.fail(error),
            };
            let direction = match name {
                "cabove" => QuickfixDirection::Above,
                "cbelow" => QuickfixDirection::Below,
                "cbefore" => QuickfixDirection::Before,
                _ => QuickfixDirection::After,
            };
            let result = context.editor.quickfix_from_cursor(direction, count);
            context.effects(result)
        }
        "cnext" | "cNext" | "cprevious" | "cnfile" | "cNfile" | "cpfile" => {
            let count = match context.quickfix_number(address_count) {
                Ok(count) => count.unwrap_or(1),
                Err(error) => return context.fail(error),
            };
            let movement = match name {
                "cnext" => QuickfixMove::Next,
                "cNext" | "cprevious" => QuickfixMove::Previous,
                "cnfile" => QuickfixMove::NextFile,
                _ => QuickfixMove::PreviousFile,
            };
            let result = context.editor.quickfix_step(movement, count, force);
            context.effects(result)
        }
        "colder" | "cnewer" | "chistory" => {
            let count = match context.quickfix_numeric_count(address_count) {
                Ok(count) => count,
                Err(error) => return context.fail(error),
            };
            if name == "chistory" && count.is_none() {
                if context.silence == ExSilence::Inherit {
                    context.editor.list_quickfix_history(context.messages);
                    return context.show_listing();
                }
                return Outcome::Continue;
            }
            let result = if name == "chistory" {
                context.editor.select_quickfix_history(count.unwrap_or(1))
            } else {
                context
                    .editor
                    .step_quickfix_history(name == "cnewer", count.unwrap_or(1))
            };
            match result {
                Ok(message) => {
                    if context.silence == ExSilence::Inherit {
                        context.editor.report_text_cursor_message_lines(vec![
                            rv_engine::format_native_message(message.as_bytes(), false),
                        ]);
                    }
                    Outcome::Continue
                }
                Err(error) => context.fail(error),
            }
        }
        "cbottom" => {
            if let Some(outcome) = context.no_arguments() {
                return outcome;
            }
            context.editor.quickfix_bottom();
            Outcome::Continue
        }
        "copen" | "cwindow" | "cclose" => {
            let height = match context.quickfix_number(address_count) {
                Ok(height) => height,
                Err(error) => return context.fail(error),
            };
            let result = match name {
                "copen" => context.editor.open_quickfix_window(height),
                "cwindow" => context.editor.quickfix_cwindow(height),
                _ => context.editor.close_quickfix_window(),
            };
            context.effects(result)
        }
        "Cfilter" => {
            let argument = crate::text_part(context.source, context.arguments());
            let result = context.editor.filter_quickfix(argument, force);
            context.finish(result)
        }
        "clist" => {
            if context.silence != ExSilence::Inherit {
                return Outcome::Continue;
            }
            let arguments = context.arguments().to_owned();
            match context
                .editor
                .list_quickfix(&arguments, force, context.messages)
            {
                Ok(()) => context.show_listing(),
                Err(error) => context.fail(error),
            }
        }
        "cfile" | "cgetfile" | "caddfile" => {
            let argument = context.arguments().trim_matches([' ', '\t']).to_owned();
            if !argument.is_empty() {
                let value = rv_engine::OptionValue::Str(argument.clone().into());
                if let Err(error) = context.editor.set_option("errorfile", value) {
                    return context.fail(error);
                }
            }
            let path = match context.editor.option("errorfile") {
                Some(rv_engine::OptionValue::Str(value)) => std::path::PathBuf::from(value.clone()),
                _ => std::path::PathBuf::from("errors.err"),
            };
            let result = context.editor.read_named_quickfix(
                context.quickfix_title(),
                QuickfixSource::File {
                    path,
                    remove: false,
                },
                "errorformat",
                name == "cfile",
                force,
                update,
            );
            context.effects(result)
        }
        _ => {
            // :cbuffer, :cgetbuffer and :caddbuffer
            let arguments = context.arguments().trim().to_owned();
            let buffer = if arguments.is_empty() {
                context.editor.ex_filename_buffer('%')
            } else {
                match arguments.parse::<u32>() {
                    Ok(number) => context.editor.buffer_id_by_number(number),
                    Err(_) => {
                        return context.fail("E474: Invalid argument");
                    }
                }
            };
            let Some(buffer) = buffer else {
                return context.fail("E474: Invalid argument");
            };
            let (first, last) = if context.command.range == RangeSpec::Default {
                (1, context.editor.quickfix_buffer_line_count(buffer))
            } else {
                match crate::address::resolve(
                    context.editor,
                    &context.command.range,
                    context.source,
                ) {
                    Ok(range) => (range.first, range.last),
                    Err(error) => return context.fail(error),
                }
            };
            let lines = match context.editor.quickfix_buffer_lines(buffer, first, last) {
                Ok(lines) => lines,
                Err(error) => return context.fail(error),
            };
            let mut title = context.quickfix_title();
            if let Some(path) = context
                .editor
                .buffer_number(buffer)
                .and_then(|n| context.editor.buffer_name_by_number(n))
            {
                title.push_str(&format!(" ({})", path.display()));
            }
            let result = context.editor.read_named_quickfix(
                title,
                QuickfixSource::Lines(lines),
                "errorformat",
                name == "cbuffer",
                force,
                update,
            );
            context.effects(result)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sort_flags_and_pattern() {
        let (options, pattern) = sort_options(" n u /\\d\\+/ ", true).unwrap();
        assert!(options.reverse && options.unique);
        assert_eq!(options.number, Some(SortNumber::Decimal));
        assert_eq!(pattern, Some((6, 10)));
        assert!(sort_options("q", false).is_err());
        assert!(sort_options("n x", false).is_err());
        assert!(sort_options("/abc", false).is_err());
        let (options, pattern) = sort_options("ir /x/ \" comment", false).unwrap();
        assert!(options.ignore_case && options.use_match);
        assert_eq!(pattern, Some((4, 5)));
    }
}

#[cfg(test)]
mod colorscheme_tests {
    use rv_core::HighlightKind;
    use rv_engine::{CommandLineCompletion, Editor, ExHandler, SyntaxColors};
    use std::rc::Rc;

    #[test]
    fn colorscheme_supports_query_completion_errors_and_overrides() {
        let mut e = Editor::default().with_ex_handler(Rc::new(crate::Executor));
        let generation = e.screen_redraw_generation();
        e.execute_ex("colorscheme default");
        assert_ne!(e.screen_redraw_generation(), generation);
        assert_eq!(e.syntax_colors().scheme(), "sumi");
        e.execute_ex("colo");
        assert_eq!(e.message(), Some("sumi"));
        let before = e.syntax_colors().clone();
        e.execute_ex("colo missing");
        assert!(e.message().unwrap().contains("E185"));
        assert_eq!(e.syntax_colors(), &before);
        e.execute_ex("colo nord | hi Keyword ctermfg=123");
        assert_eq!(e.syntax_colors().scheme(), "nord");
        assert_eq!(
            e.syntax_colors().style(HighlightKind::Keyword).foreground,
            Some(123)
        );
        e.execute_ex("hi clear");
        assert_eq!(
            e.syntax_colors().style(HighlightKind::Keyword).foreground,
            Some(110)
        );
        let CommandLineCompletion::Matches { start, matches } =
            crate::Executor.complete_command_line(&e, "colo solarized-")
        else {
            panic!("expected schemes")
        };
        assert_eq!(start, 5);
        assert_eq!(
            matches.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            ["solarized-dark", "solarized-light"]
        );
    }

    #[test]
    fn colorscheme_cycle_visits_each_builtin_and_restores_classic() {
        let mut e = Editor::default().with_ex_handler(Rc::new(crate::Executor));
        let original = e.syntax_colors().clone();
        for scheme in SyntaxColors::schemes() {
            assert_eq!(e.syntax_colors().next_scheme(), scheme);
            e.execute_ex(&format!("silent colorscheme {scheme}"));
            assert_eq!(e.syntax_colors().scheme(), scheme);
            assert_eq!(
                e.syntax_colors().style(HighlightKind::Number),
                e.syntax_colors().style(HighlightKind::Constant)
            );
        }
        assert_eq!(e.syntax_colors(), &original);
    }
}
