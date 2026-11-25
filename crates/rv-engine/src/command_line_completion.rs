use crate::{Editor, Effect, RequestId};
use rv_core::ByteText;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CommandLineCompletion {
    Unavailable,
    Literal,
    LiteralWithDiagnostic(String),
    Diagnostic(String),
    InputDiagnostic(String),
    Files {
        start: usize,
        pattern: ByteText,
    },
    ShellFiles {
        start: usize,
        pattern: ByteText,
        executables: bool,
    },
    EnvironmentNames {
        start: usize,
        pattern: ByteText,
    },
    Matches {
        start: usize,
        matches: Vec<ByteText>,
    },
    BufferNames {
        start: usize,
        matches: Vec<(crate::BufferId, ByteText)>,
    },
    WithTerminalCode {
        name: [u8; 2],
        bytes: Vec<u8>,
        completion: Box<CommandLineCompletion>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameCompletionExpression {
    pub value: ByteText,
    pub used: usize,
    pub unnamed: bool,
    pub allow_modifiers: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilenameCompletionKind {
    Files,
    ShellCommand,
    ShellArgument,
    Environment,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilenameCompletionContext {
    pub identifiers: crate::IdentifierCharacters,
    pub filename_characters: crate::FilenameCharacters,
    pub kind: FilenameCompletionKind,
    pub search_path: Option<std::ffi::OsString>,
    pub current_file: Option<std::path::PathBuf>,
    pub alternate_file: Option<std::path::PathBuf>,
    pub shell: std::path::PathBuf,
    pub command_flag: std::ffi::OsString,
    pub shell_xquote: std::ffi::OsString,
    pub shell_xescape: std::ffi::OsString,
    pub suffixes: std::ffi::OsString,
    pub wildignore: std::ffi::OsString,
    pub wildignorecase: bool,
    pub fileignorecase: bool,
    pub expression: Option<FilenameCompletionExpression>,
    pub home_directory: Option<std::path::PathBuf>,
    pub ignore_case: bool,
}

pub struct CommandCompletionMenu<'a> {
    pub matches: &'a [ByteText],
    pub selected: Option<usize>,
    pub show_tail: bool,
    pub first_visible: usize,
    file_labels: bool,
}

impl CommandCompletionMenu<'_> {
    pub fn label(&self, index: usize) -> crate::MessageLine {
        let candidate = &self.matches[index];
        let bytes = if self.file_labels {
            filename_list_label(candidate, self.show_tail).to_bytes()
        } else {
            candidate.to_bytes()
        };
        crate::format_native_message(&bytes, false)
    }
}

pub(super) struct RetainedCompletionMenu {
    matches: Vec<ByteText>,
    selected: Option<usize>,
    show_tail: bool,
    first_visible: usize,
    file_labels: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CompletionKey {
    List,
    Wild,
    Longest,
    All,
    Next,
    Previous,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct WildStage {
    full: bool,
    longest: bool,
    list: bool,
    lastused: bool,
}

pub(super) fn parse_wildmode(value: &std::ffi::OsStr) -> Option<[WildStage; 4]> {
    let mut stages = [WildStage::default(); 4];
    let mut parts = value.to_str()?.split(',').peekable();
    let mut stage = 0;
    while let Some(part) = parts.next() {
        let flags = stages.get_mut(stage)?;
        if part.is_empty() {
            if parts.peek().is_some() {
                return None;
            }
        } else {
            for flag in part.strip_suffix(':').unwrap_or(part).split(':') {
                match flag {
                    "full" => flags.full = true,
                    "longest" => flags.longest = true,
                    "list" => flags.list = true,
                    "lastused" => flags.lastused = true,
                    _ => return None,
                }
            }
        }
        stage += 1;
    }
    let last = stages[stage - 1];
    stages[stage..].fill(last);
    Some(stages)
}

pub(super) struct PendingFilenameCompletion {
    // #TODO(agent): UNVERIFIED Native pending-I/O interrupt timing and remaining input-source intersections.
    request: RequestId,
    command: ByteText,
    cursor: usize,
    start: usize,
    key: CompletionKey,
    stages: [WildStage; 4],
    kind: FilenameCompletionKind,
}

pub(super) struct Cycle {
    start: usize,
    end: usize,
    original: ByteText,
    matches: Vec<ByteText>,
    index: usize,
    stage: usize,
    stages: [WildStage; 4],
    listed: bool,
    menu: bool,
    menu_visible: bool,
    first_visible: usize,
    listed_in_menu: bool,
    kind: Option<FilenameCompletionKind>,
}

impl Cycle {
    fn menu(&self) -> CommandCompletionMenu<'_> {
        let file_labels = self.kind.is_some_and(file_menu_kind);
        CommandCompletionMenu {
            matches: &self.matches,
            selected: (self.index < self.matches.len()).then_some(self.index),
            show_tail: file_labels && completion_uses_path_tail(&self.original),
            first_visible: self.first_visible,
            file_labels,
        }
    }

    fn scroll_menu_to_selection(&mut self, columns: u16, ambiwidth: crate::Ambiwidth) {
        let menu = self.menu();
        let index = menu.selected.unwrap_or(0);
        if index == 0 {
            self.first_visible = 0;
            return;
        }
        let width = |i| ambiwidth.width(menu.label(i).display());
        let columns = usize::from(columns);
        let mut first = self.first_visible;
        let mut used = width(index) + 3;
        let mut add_left = index < first;
        if add_left {
            first = index;
        } else {
            used += (first..index).map(|i| width(i) + 2).sum::<usize>();
            if first > 0 {
                used += 2;
            }
            if used > columns {
                first = index;
                used = 2;
                add_left = (index..menu.matches.len()).all(|i| {
                    used += width(i) + 2;
                    used < columns
                });
            }
        }
        if add_left {
            while first > 0 {
                used += width(first - 1) + 2;
                if used >= columns {
                    break;
                }
                first -= 1;
            }
        }
        self.first_visible = first;
    }

    fn longest_match(&self, ignorecase: bool) -> ByteText {
        let first = &self.matches[0];
        let mut end = 0;
        while end < first.len() {
            let len = first.raw_utf8_at(end).map_or_else(
                || first.as_str()[end..].chars().next().unwrap().len_utf8(),
                |(_, len)| len,
            );
            let next = end + len;
            let unit = &first.as_str()[end..next];
            if !self.matches.iter().skip(1).all(|candidate| {
                let exact = candidate.as_str().get(end..next) == Some(unit)
                    && unit
                        .char_indices()
                        .all(|(i, _)| first.raw_byte_at(end + i) == candidate.raw_byte_at(end + i));
                exact
                    || (ignorecase
                        && candidate.as_str().get(end..next).is_some()
                        && crate::filename_bytes_eq_ignore_case(
                            &first.slice(end..next).to_bytes(),
                            &candidate.slice(end..next).to_bytes(),
                        ))
            }) {
                break;
            }
            end = next;
        }
        first.slice(0..end)
    }

    fn select(&mut self, backwards: bool) -> ByteText {
        let count = self.matches.len() + 1;
        let offset = if backwards { count - 1 } else { 1 };
        self.index = (self.index + offset) % count;
        self.matches
            .get(self.index)
            .unwrap_or(&self.original)
            .clone()
    }
}

fn file_menu_kind(kind: FilenameCompletionKind) -> bool {
    matches!(
        kind,
        FilenameCompletionKind::Files
            | FilenameCompletionKind::ShellCommand
            | FilenameCompletionKind::ShellArgument
    )
}

fn completion_uses_path_tail(pattern: &ByteText) -> bool {
    let Some((parent, _)) = pattern.as_str().rsplit_once('/') else {
        return false;
    };
    let mut bytes = parent.bytes();
    while let Some(byte) = bytes.next() {
        match byte {
            b'\\' => {
                bytes.next();
            }
            b'*' | b'?' | b'[' => return false,
            _ => {}
        }
    }
    true
}

fn filename_tail(candidate: &ByteText) -> ByteText {
    let start = candidate
        .as_str()
        .trim_end_matches('/')
        .rfind('/')
        .map_or(0, |index| index + 1);
    candidate.slice(start..candidate.len())
}

fn filename_list_label(candidate: &ByteText, show_tail: bool) -> ByteText {
    let bytes = if show_tail {
        filename_tail(candidate).to_bytes()
    } else {
        candidate.to_bytes()
    };
    let mut unescaped = Vec::with_capacity(bytes.len());
    let mut input = bytes.iter().copied();
    while let Some(byte) = input.next() {
        unescaped.push(if byte == b'\\' {
            input.next().unwrap_or(byte)
        } else {
            byte
        });
    }
    ByteText::from_bytes(&unescaped)
}

fn parent_menu_pattern(current: &ByteText) -> ByteText {
    let path = current.as_str();
    let mut separators = path
        .strip_suffix('/')
        .unwrap_or(path)
        .rmatch_indices('/')
        .map(|(index, _)| index)
        .filter(|&index| index > 0);
    let prefix = match (separators.next(), separators.next()) {
        (None, _) => 0,
        (Some(_), Some(parent)) if path[parent..].starts_with("/../") => parent + 4,
        (Some(_), Some(parent)) => return current.slice(0..parent + 1),
        (Some(_), None) if path.starts_with("../") => 3,
        (Some(_), None) => return ByteText::default(),
    };
    let mut replacement = current.slice(0..prefix);
    replacement.push_text(&"../".into());
    replacement
}

fn child_menu_pattern(current: &ByteText) -> Option<ByteText> {
    let path = current.as_str();
    if path
        .strip_suffix('/')
        .is_some_and(|stem| !stem.ends_with(".."))
    {
        return Some(current.clone());
    }
    if !path.starts_with("../") {
        return None;
    }
    let (parent, _) = path.rsplit_once('/')?;
    let prefix = parent.strip_suffix("..")?;
    (prefix.is_empty() || prefix.ends_with('/')).then(|| current.slice(0..prefix.len()))
}

impl Editor {
    pub fn filter_completion_candidates(
        &self,
        pattern: &str,
        candidates: Vec<String>,
    ) -> Result<Vec<String>, String> {
        self.filter_completion_text_candidates(
            pattern,
            candidates.into_iter().map(Into::into).collect(),
        )
        .map(|matches| {
            matches
                .into_iter()
                .map(|text| text.as_str().to_owned())
                .collect()
        })
    }
    pub fn filter_completion_text_candidates(
        &self,
        pattern: &str,
        candidates: Vec<ByteText>,
    ) -> Result<Vec<ByteText>, String> {
        let enabled = |name| self.option(name) == Some(&crate::OptionValue::Bool(true));
        let regex = rv_regex::Regex::compile_string(
            pattern,
            rv_regex::CompileOptions {
                ignore_case: enabled("ignorecase"),
                smart_case: enabled("smartcase"),
                ..Default::default()
            },
        )
        .map_err(|error| {
            error
                .native_message()
                .map(str::to_owned)
                .unwrap_or_else(|| error.to_string())
        })?;
        candidates
            .into_iter()
            .filter_map(|candidate| {
                let snapshot =
                    rv_core::Buffer::with_empty_buffer(candidate.clone(), candidate.is_empty())
                        .snapshot();
                match regex.find(&snapshot, 0, None) {
                    Ok(Some(_)) => Some(Ok(candidate)),
                    Ok(None) => None,
                    Err(error) => Some(Err(error.to_string())),
                }
            })
            .collect()
    }

    pub(super) fn complete_command_line(&mut self, key: CompletionKey) -> Option<Vec<Effect>> {
        let command = self.command_line.as_ref()?;
        let cursor = self
            .command_line_cursor
            .unwrap_or(command.len())
            .min(command.len());
        if let Some(cycle) = self.command_completion.take() {
            self.apply_completion_cycle(cycle, key, false);
            return Some(Vec::new());
        }
        self.listed_filename_start = None;
        let crate::OptionValue::Str(wildmode) = self.option("wildmode").expect("wildmode option")
        else {
            unreachable!("wildmode type");
        };
        let stages = parse_wildmode(wildmode).expect("validated wildmode");
        let Some(handler) = self.ex_handler.clone() else {
            return Some(Vec::new());
        };
        let prefix = command.slice(0..cursor);
        let mut completion =
            handler.complete_interactive_command_line(self, &prefix, key == CompletionKey::List);
        while let CommandLineCompletion::WithTerminalCode {
            name,
            bytes,
            completion: next,
        } = completion
        {
            self.set_terminal_code(name, bytes);
            completion = *next;
        }
        match completion {
            completion @ (CommandLineCompletion::Files { .. }
            | CommandLineCompletion::ShellFiles { .. }
            | CommandLineCompletion::EnvironmentNames { .. }) => {
                let (start, pattern, kind) = match completion {
                    CommandLineCompletion::Files { start, pattern } => {
                        (start, pattern, FilenameCompletionKind::Files)
                    }
                    CommandLineCompletion::ShellFiles {
                        start,
                        pattern,
                        executables,
                    } => (
                        start,
                        pattern,
                        if executables {
                            FilenameCompletionKind::ShellCommand
                        } else {
                            FilenameCompletionKind::ShellArgument
                        },
                    ),
                    CommandLineCompletion::EnvironmentNames { start, pattern } => {
                        (start, pattern, FilenameCompletionKind::Environment)
                    }
                    _ => unreachable!("filename completion branch"),
                };
                let command = self.command_line.as_ref()?;
                if start > cursor || !command.as_str().is_char_boundary(start) {
                    return Some(Vec::new());
                }
                let command = command.clone();
                self.next_request = self
                    .next_request
                    .checked_add(1)
                    .expect("request ID overflow");
                let request = RequestId(self.next_request);
                let context = Box::new(FilenameCompletionContext {
                    identifiers: self.identifier_characters(),
                    filename_characters: self.filename_characters(),
                    kind,
                    search_path: None,
                    expression: handler.completion_filename_expression(self, &pattern),
                    home_directory: self.home_directory.clone(),
                    ignore_case: matches!(
                        self.option("ignorecase"),
                        Some(crate::OptionValue::Bool(true))
                    ),
                    current_file: self.ex_filename('%').map(std::path::Path::to_path_buf),
                    alternate_file: self.ex_filename('#').map(std::path::Path::to_path_buf),
                    shell: self.shell(),
                    command_flag: self.shell_command_flag(),
                    shell_xquote: self.shell_xquote(),
                    shell_xescape: self.shell_xescape(),
                    fileignorecase: self.fileignorecase(),
                    wildignorecase: matches!(
                        self.option("wildignorecase"),
                        Some(crate::OptionValue::Bool(true))
                    ),
                    wildignore: match self.option("wildignore").expect("wildignore option") {
                        crate::OptionValue::Str(value) => value.clone(),
                        _ => unreachable!("wildignore option type"),
                    },
                    suffixes: match self.option("suffixes").expect("suffixes option") {
                        crate::OptionValue::Str(value) => value.clone(),
                        _ => unreachable!("suffixes option type"),
                    },
                });
                self.pending_filename_completion = Some(PendingFilenameCompletion {
                    request,
                    command,
                    cursor,
                    start,
                    key,
                    stages,
                    kind,
                });
                Some(vec![Effect::CompleteFilename {
                    request,
                    pattern,
                    context,
                }])
            }
            CommandLineCompletion::Unavailable => {
                if key == CompletionKey::List {
                    self.show_completion_candidates(&[]);
                }
                self.reprint_raw_command_line_echo();
                Some(Vec::new())
            }
            CommandLineCompletion::Literal => None,
            CommandLineCompletion::LiteralWithDiagnostic(message) => {
                self.show_completion_diagnostic(message);
                None
            }
            CommandLineCompletion::Diagnostic(message) => {
                self.show_completion_diagnostic(message);
                Some(Vec::new())
            }
            CommandLineCompletion::InputDiagnostic(message) => {
                self.show_completion_input_diagnostic(message);
                None
            }
            CommandLineCompletion::BufferNames { start, mut matches } => {
                if key == CompletionKey::Wild && stages[0].lastused {
                    self.sort_buffers_by_last_use(&mut matches);
                }
                let matches = matches.into_iter().map(|(_, name)| name).collect();
                self.apply_completion_candidates(
                    start,
                    cursor,
                    matches,
                    key,
                    stages,
                    Some(FilenameCompletionKind::Files),
                );
                Some(Vec::new())
            }
            CommandLineCompletion::Matches { start, matches } => {
                self.apply_completion_candidates(start, cursor, matches, key, stages, None);
                Some(Vec::new())
            }
            CommandLineCompletion::WithTerminalCode { .. } => unreachable!("installed above"),
        }
    }
    fn apply_completion_candidates(
        &mut self,
        start: usize,
        end: usize,
        matches: Vec<ByteText>,
        key: CompletionKey,
        stages: [WildStage; 4],
        kind: Option<FilenameCompletionKind>,
    ) {
        let Some(command) = self.command_line.as_ref() else {
            return;
        };
        if start > end
            || end > command.len()
            || !command.as_str().is_char_boundary(start)
            || !command.as_str().is_char_boundary(end)
        {
            return;
        }
        let original = command.slice(start..end);
        if key == CompletionKey::List {
            if kind.is_some_and(file_menu_kind) {
                self.listed_filename_start = Some(start);
                let show_tail = completion_uses_path_tail(&original);
                let labels: Vec<_> = matches
                    .iter()
                    .map(|m| filename_list_label(m, show_tail))
                    .collect();
                self.show_completion_candidates(&labels);
            } else {
                self.show_completion_candidates(&matches);
            }
            return;
        }
        if matches.is_empty() {
            self.scroll_for_completion_placeholder();
            return;
        }
        let cycle = Cycle {
            start,
            end,
            original,
            index: matches.len(),
            matches,
            stage: 0,
            stages,
            listed: false,
            menu: false,
            menu_visible: false,
            first_visible: 0,
            listed_in_menu: false,
            kind,
        };
        self.apply_completion_cycle(cycle, key, true);
    }

    fn apply_completion_cycle(&mut self, mut cycle: Cycle, key: CompletionKey, first: bool) {
        if key == CompletionKey::All {
            let mut replacement = ByteText::default();
            for (index, candidate) in cycle.matches.iter().enumerate() {
                if index != 0 {
                    replacement.push(' ');
                }
                replacement.push_text(candidate);
            }
            self.replace_completion(&mut cycle, &replacement);
            if cycle.menu {
                let menu = cycle.menu();
                self.retained_completion_menu = Some(RetainedCompletionMenu {
                    selected: menu.selected,
                    show_tail: menu.show_tail,
                    first_visible: menu.first_visible,
                    file_labels: menu.file_labels,
                    matches: cycle.matches,
                });
            }
            return;
        }
        let completion_input = (cycle.matches.len() > 1
            || self
                .command_completion_output()
                .is_some_and(crate::HistoryOutput::is_completion_listing))
        .then(|| self.completion_input_snapshot())
        .flatten();
        let draw_before = self.completion_draw_generation;
        let menu_already_visible = cycle.menu;
        let wildmenu = self.option("wildmenu") == Some(&crate::OptionValue::Bool(true));
        let first_longest = first
            && key == CompletionKey::Wild
            && cycle.matches.len() > 1
            && cycle.stages[0].longest;
        let longest_changed = first_longest && self.apply_longest_completion(&mut cycle);
        let skipped_longest = first_longest
            && !longest_changed
            && cycle.stages[0]
                == (WildStage {
                    longest: true,
                    ..WildStage::default()
                });
        if skipped_longest {
            // Vim consumes an unchanged plain longest stage during the first Tab.
            cycle.stage = 1;
        }
        let stage = cycle.stages[cycle.stage];
        let full_stage = key == CompletionKey::Wild && stage.full;
        let list_in_menu = first && full_stage && !stage.list && cycle.matches.len() > 1;
        let navigate = matches!(key, CompletionKey::Next | CompletionKey::Previous);
        let initial_match = if first
            && cycle.matches.len() > 1
            && (key == CompletionKey::Previous
                || key == CompletionKey::Wild
                    && !cycle.stages[0].longest
                    && (stage.list || wildmenu && stage.full))
        {
            self.scroll_for_initial_completion_match(cycle.start..cycle.end, &cycle.matches[0])
        } else {
            None
        };
        if wildmenu
            && cycle.matches.len() > 1
            && (list_in_menu || full_stage && !stage.longest || navigate)
        {
            if !menu_already_visible && self.command_line_rows > 1 {
                if self.command_completion_output.is_none() {
                    self.command_line_rows -= 1;
                    self.completion_body_scroll += 1;
                } else if self
                    .command_completion_output()
                    .is_some_and(crate::HistoryOutput::is_completion_listing)
                {
                    // The view already scrolls the listing by one row to make room.
                    self.command_line_rows -= 1;
                }
            }
            cycle.menu = true;
            cycle.listed_in_menu |= list_in_menu;
            self.retained_completion_menu = None;
        }
        let mut selected = false;
        if key == CompletionKey::Longest {
            self.apply_longest_completion(&mut cycle);
        } else if cycle.matches.len() == 1 || key != CompletionKey::Wild {
            let replacement = cycle.select(matches!(key, CompletionKey::Previous));
            self.replace_completion(&mut cycle, &replacement);
            selected = true;
        } else {
            cycle.stage = (cycle.stage + 1).min(cycle.stages.len() - 1);
            if stage.list && !cycle.listed && !menu_already_visible {
                if cycle.kind.is_some_and(file_menu_kind)
                    && completion_uses_path_tail(&cycle.original)
                {
                    let labels: Vec<_> = cycle.matches.iter().map(filename_tail).collect();
                    self.show_completion_candidates(&labels);
                } else {
                    self.show_completion_candidates(&cycle.matches);
                }
                if let Some(output) = self.command_completion_output.as_mut() {
                    use crate::CompletionListContinuation;
                    output.completion_list_continuation = if stage.longest {
                        CompletionListContinuation::Longest {
                            before_listing: first_longest,
                        }
                    } else if full_stage {
                        CompletionListContinuation::Match
                    } else {
                        CompletionListContinuation::None
                    };
                }
                if let Some((input, _)) = &completion_input
                    && input.len() == self.command_line_prompt().len() + cycle.end
                    && let Some(preview) = initial_match
                    && !preview.has_raw_bytes()
                    && preview
                        .as_str()
                        .bytes()
                        .all(|byte| matches!(byte, b' '..=b'~'))
                {
                    let preview = [self.command_line_prompt(), preview.as_str()].concat();
                    if let Some(output) = self.command_completion_output.as_mut() {
                        output.completion_preview = Some(preview);
                    }
                }
                cycle.listed = true;
            }
            if stage.longest && (!first_longest || stage.list || wildmenu && stage.full) {
                self.apply_longest_completion(&mut cycle);
            }
            let select_match = if skipped_longest {
                stage.full && (stage.list || wildmenu)
            } else {
                stage.full || first && !stage.list
            };
            if !stage.longest && select_match {
                let replacement = cycle.select(false);
                self.replace_completion(&mut cycle, &replacement);
                selected = true;
            }
        }
        if draw_before != self.completion_draw_generation {
            self.completion_input = completion_input
                .map(|(text, rows)| (text, rows, cycle.menu && list_in_menu && !first_longest));
        }
        if cycle.matches.len() > 1 {
            if cycle.menu && (selected || !menu_already_visible) {
                cycle.menu_visible = true;
                cycle.scroll_menu_to_selection(self.cols, self.ambiwidth());
            }
            if cycle.menu && !menu_already_visible {
                self.reserve_wildmenu_status_line();
            }
            self.command_completion = Some(cycle);
        }
    }

    fn reserve_wildmenu_status_line(&mut self) {
        use crate::OptionValue::Int;
        if self.input_silent
            || self.wildmenu_saved_laststatus.is_some()
            || self.completion_body_scroll != 0
            || usize::from(self.rows) <= self.command_line_display_rows()
            || self.command_completion_output().is_some()
        {
            return;
        }
        if let Some(&Int(value)) = self.option("laststatus")
            && value != 2
        {
            self.wildmenu_saved_laststatus = Some(value);
            self.set_option("laststatus", Int(2))
                .expect("laststatus type");
        }
    }

    pub(super) fn discard_command_completion(&mut self) {
        self.completion_input = None;
        if let Some(cycle) = self.command_completion.take()
            && self.option("wildmenu") == Some(&crate::OptionValue::Bool(true))
        {
            if self.wildmenu_saved_laststatus.is_some() {
                // Restoring a temporarily added status line redraws the editor body.
                self.reset_command_line_layout();
            } else {
                self.command_line_rows += std::mem::take(&mut self.completion_body_scroll);
                if cycle.menu
                    && self
                        .command_completion_output()
                        .is_some_and(crate::HistoryOutput::is_completion_listing)
                {
                    // The list remains scrolled when the menu row becomes command space.
                    self.command_line_rows += 1;
                }
            }
            self.restore_wildmenu_status_line();
        }
    }

    fn restore_wildmenu_status_line(&mut self) {
        if let Some(value) = self.wildmenu_saved_laststatus.take() {
            self.set_option("laststatus", crate::OptionValue::Int(value))
                .expect("laststatus type");
            self.retained_completion_menu = None;
        }
    }

    fn apply_longest_completion(&mut self, cycle: &mut Cycle) -> bool {
        let ignorecase = self.fileignorecase() && cycle.kind.is_some_and(file_menu_kind);
        let replacement = cycle.longest_match(ignorecase);
        cycle.index = cycle.matches.len();
        let pattern = self
            .command_line
            .as_ref()
            .expect("command completion")
            .slice(cycle.start..cycle.end)
            .to_bytes();
        let minimum = pattern
            .iter()
            .position(|byte| matches!(byte, b'*' | b'?'))
            .unwrap_or(pattern.len());
        let replacement_len = replacement.to_bytes().len();
        if replacement_len >= minimum {
            self.replace_completion(cycle, &replacement);
            return replacement_len != pattern.len();
        }
        self.scroll_for_completion_placeholder();
        self.completion_draw_generation = self.completion_draw_generation.wrapping_add(1);
        false
    }

    fn replace_completion(&mut self, cycle: &mut Cycle, replacement: &ByteText) {
        self.scroll_for_completion_placeholder();
        if self.replace_completion_span(cycle.start..cycle.end, replacement) {
            cycle.end = cycle.start + replacement.len();
            self.completion_draw_generation = self.completion_draw_generation.wrapping_add(1);
        }
    }

    fn completion_input_snapshot(&self) -> Option<(String, u16)> {
        self.command_line.as_ref().and_then(|command| {
            let text = command.as_str();
            (self.command_line_echo.is_none()
                && !command.has_raw_bytes()
                && text.bytes().all(|byte| matches!(byte, b' '..=b'~'))
                && self.command_line_cursor_column() == text.len() + 1
                && text.len() + 1 < usize::from(self.cols) * usize::from(self.rows))
            .then(|| {
                (
                    [self.command_line_prompt(), text].concat(),
                    self.command_line_display_rows() as u16,
                )
            })
        })
    }

    pub fn completion_generation(&self) -> Option<u64> {
        (self.command_completion.is_some() || self.completion_input.is_some())
            .then_some(self.completion_draw_generation)
    }

    pub fn completion_input(&self) -> Option<(&str, u16, bool)> {
        self.completion_input
            .as_ref()
            .map(|(command, rows, opens_menu)| (command.as_str(), *rows, *opens_menu))
    }

    pub fn filename_listing_pending(&self) -> bool {
        self.pending_filename_completion
            .as_ref()
            .is_some_and(|pending| pending.key == CompletionKey::List)
    }

    fn replace_completion_span(
        &mut self,
        span: std::ops::Range<usize>,
        replacement: &ByteText,
    ) -> bool {
        if replacement.has_raw_bytes()
            || self
                .command_line
                .as_ref()
                .is_some_and(|command| command.has_raw_bytes())
        {
            self.prepare_raw_completion_echo();
        }
        let command = self.command_line.as_mut().expect("command completion");
        if command.as_str().get(span.clone()).is_none() {
            return false;
        }
        self.command_line_cursor = Some(span.start + replacement.len());
        command.replace_range(span, replacement);
        self.redraw_command_line_echo();
        self.sync_command_line_cursor();
        true
    }
    pub fn command_completion_menu(&self) -> Option<CommandCompletionMenu<'_>> {
        self.command_line.as_ref()?;
        if let Some(cycle) = self
            .command_completion
            .as_ref()
            .filter(|cycle| cycle.menu_visible)
        {
            return Some(cycle.menu());
        }
        self.retained_completion_menu
            .as_ref()
            .map(|menu| CommandCompletionMenu {
                matches: &menu.matches,
                selected: menu.selected,
                show_tail: menu.show_tail,
                first_visible: menu.first_visible,
                file_labels: menu.file_labels,
            })
    }
    /// A menu painted on a real status line can survive a command-line scroll.
    pub fn completion_menu_uses_existing_status_line(&self) -> bool {
        self.status_line_rows() != 0
            && self.wildmenu_saved_laststatus.is_none()
            && self.completion_body_scroll == 0
            && self.command_completion_output().is_none()
    }

    pub(super) fn hide_completion_menu_for_resize(&mut self) {
        if let Some(cycle) = self.command_completion.as_mut() {
            cycle.menu_visible = false;
        }
    }
    pub(super) fn completion_menu_accepts_arrows(&self) -> bool {
        self.option("wildmenu") == Some(&crate::OptionValue::Bool(true))
            && self
                .command_completion
                .as_ref()
                .is_some_and(|cycle| cycle.listed || cycle.listed_in_menu)
    }

    pub(super) fn complete_menu_directory(&mut self, key: crate::Key) -> Option<Vec<Effect>> {
        if self.option("wildmenu") != Some(&crate::OptionValue::Bool(true)) {
            return None;
        }
        let command = self.command_line.as_ref()?;
        let span = if let Some(cycle) = self.command_completion.as_ref() {
            if !cycle.kind.is_some_and(file_menu_kind) {
                return None;
            }
            cycle.start..cycle.end
        } else {
            self.listed_filename_start?..self.command_line_cursor.unwrap_or(command.len())
        };
        command.as_str().get(span.clone())?;
        let current = command.slice(span.clone());
        let replacement = match key {
            crate::Key::Down => child_menu_pattern(&current)?,
            crate::Key::Up => parent_menu_pattern(&current),
            _ => return None,
        };
        let cycle = self.command_completion.take();
        let listed_filename_start = self.listed_filename_start;
        let start = span.start;
        self.replace_completion_span(span, &replacement);
        let previous_output = self
            .command_completion_output
            .take_if(|output| !output.is_completion_listing());
        let effects = self.complete_command_line(CompletionKey::Wild);
        if effects.is_none() {
            self.replace_completion_span(start..start + replacement.len(), &current);
            self.command_completion = cycle;
            self.listed_filename_start = listed_filename_start;
            if previous_output.is_some() {
                self.command_completion_output = previous_output;
            }
        } else if self
            .command_completion
            .as_ref()
            .is_none_or(|next| !next.menu)
        {
            self.restore_wildmenu_status_line();
        }
        effects
    }

    pub(super) fn finish_command_line_filename_completion(
        &mut self,
        request: RequestId,
        result: Result<Vec<ByteText>, rv_core::IoError>,
        diagnostics: Vec<String>,
    ) -> Vec<Effect> {
        if self
            .pending_filename_completion
            .as_ref()
            .is_none_or(|pending| pending.request != request)
        {
            return Vec::new();
        }
        let pending = self
            .pending_filename_completion
            .take()
            .expect("matching filename completion");
        if self.command_line.as_ref().is_some_and(|command| {
            *command == pending.command
                && self.command_line_cursor.unwrap_or(command.len()) == pending.cursor
        }) {
            match result {
                Ok(matches) => {
                    self.show_completion_diagnostics(diagnostics);
                    if matches.is_empty() {
                        self.reprint_raw_command_line_echo();
                    }
                    self.apply_completion_candidates(
                        pending.start,
                        pending.cursor,
                        matches,
                        pending.key,
                        pending.stages,
                        Some(pending.kind),
                    );
                }
                Err(error) => self.show_completion_diagnostic(error.0),
            }
        }
        self.drain_input()
    }
    pub(super) fn cancel_filename_completion(&mut self) -> Vec<Effect> {
        self.pending_filename_completion
            .take()
            .map_or_else(Vec::new, |pending| {
                vec![Effect::CancelFilename {
                    request: pending.request,
                }]
            })
    }
}
