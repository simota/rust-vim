use crate::{
    Command, Editor, Effect, Key, Mode, Parse, emacs_keys::EmacsKey,
    history_output::FileReportDisplay,
};
use unicode_segmentation::UnicodeSegmentation;

mod command_line_emacs;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CommandLineRegisterPaste {
    Typed,
    Literal,
}

fn command_register_text(text: &rv_core::ByteText) -> rv_core::ByteText {
    if !text.has_raw_bytes() {
        return text.clone();
    }
    let mut normalized = rv_core::ByteText::default();
    let mut at = 0;
    while at < text.len() {
        if let Some((value, length)) = text.raw_utf8_at(at) {
            let value = if value == 10 { 0 } else { value };
            normalized.push_text(
                &rv_core::ByteText::from_native_codepoint(value)
                    .expect("native register character"),
            );
            at += length;
        } else {
            let c = text.as_str()[at..].chars().next().unwrap();
            normalized.push(c);
            at += c.len_utf8();
        }
    }
    normalized
}

fn command_register_lines(text: rv_core::ByteText) -> rv_core::ByteText {
    if !text.contains('\n') {
        return text;
    }
    let mut result = rv_core::ByteText::default();
    for (index, line) in text.split('\n').enumerate() {
        if index != 0 {
            result.push('\r');
        }
        result.push_text(&line);
    }
    result
}

fn command_register_keys(text: &rv_core::ByteText) -> Vec<QueuedKey> {
    let mut units = crate::ex_normal::native_characters(text).peekable();
    let mut keys = Vec::new();
    let queued = |key| QueuedKey {
        key,
        source: KeySource::RegisterPaste,
        remap: false,
    };
    while let Some(mut unit) = units.next() {
        let quoted = unit.value() == 22 && units.peek().is_some();
        if quoted {
            unit = units.next().expect("quoted register character");
        }
        if quoted
            || matches!(unit.value(), 3 | 10 | 12 | 13 | 27)
            || unit.value() == 28 && units.peek().is_some_and(|next| next.value() == 14)
        {
            keys.push(queued(Key::Char('\x16')));
        }
        keys.push(queued(Key::from_native(unit)));
    }
    keys
}

fn command_boundaries(text: &rv_core::ByteText) -> Vec<usize> {
    if !text.has_raw_bytes() {
        return text
            .as_str()
            .grapheme_indices(true)
            .map(|(at, _)| at)
            .collect();
    }
    let mut boundaries = Vec::new();
    let mut at = 0;
    while at < text.len() {
        boundaries.push(at);
        if let Some((_, length)) = text.raw_utf8_at(at) {
            at += length;
            while at < text.len() && text.raw_byte_at(at).is_none() {
                let c = text.as_str()[at..].chars().next().unwrap();
                if !rv_core::is_composing(c) {
                    break;
                }
                at += c.len_utf8();
            }
        } else if text.raw_byte_at(at).is_some() {
            at += text.as_str()[at..].chars().next().unwrap().len_utf8();
        } else {
            let rest = &text.as_str()[at..];
            let end = rest
                .char_indices()
                .find(|(offset, _)| text.raw_byte_at(at + offset).is_some())
                .map_or(rest.len(), |(offset, _)| offset);
            at += rest[..end].graphemes(true).next().unwrap().len();
        }
    }
    boundaries
}

fn command_word_start(text: &rv_core::ByteText, cursor: usize) -> usize {
    let mut units = command_boundaries(text)
        .into_iter()
        .rev()
        .filter(|&at| at < cursor)
        .map(|at| {
            let character = text.raw_utf8_at(at).map_or_else(
                || text.as_str()[at..].chars().next(),
                |(value, _)| char::from_u32(value),
            );
            (at, character)
        })
        .skip_while(|(_, c)| c.is_some_and(|c| c.is_ascii_whitespace()));
    let Some((start, first)) = units.next() else {
        return 0;
    };
    let class = |c: Option<char>| c.map_or(2, crate::word_class);
    let wanted = class(first);
    units
        .take_while(|(_, c)| class(*c) == wanted)
        .last()
        .map_or(start, |(at, _)| at)
}
const INPUT_QUANTUM: usize = 256;
const CLEAN_INTERRUPT_HINT: &str = "Type  :qa  and press <Enter> to exit Vim";
const MODIFIED_INTERRUPT_HINT: &str =
    "Type  :qa!  and press <Enter> to abandon all changes and exit Vim";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeySource {
    Typed,
    Mapped,
    Macro,
    Script,
    RegisterPaste,
}
impl KeySource {
    pub(super) fn is_internal(self) -> bool {
        matches!(self, Self::Script | Self::RegisterPaste)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QueuedKey {
    pub key: Key,
    pub source: KeySource,
    pub remap: bool,
}
impl QueuedKey {
    pub fn typed(key: Key) -> Self {
        Self {
            key,
            source: KeySource::Typed,
            remap: true,
        }
    }
}
#[derive(Clone, Debug)]
pub enum InputBufferEvent {
    TerminalConsumed {
        id: u64,
        count: usize,
    },
    MergeModifier {
        input: QueuedKey,
        key: Key,
    },
    SplitTerminal(Vec<Key>),
    NormalizeTerminal {
        count: usize,
        key: Key,
    },
    Consume(QueuedKey),
    Mapping {
        prefix: Vec<QueuedKey>,
        replacement: Vec<Key>,
    },
    Macro {
        keys: Vec<Key>,
        count: u32,
    },
    DiscardGenerated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalAcknowledgement {
    Consume,
    Ignore,
    Replay,
}
impl Key {
    pub fn external_acknowledgement(self) -> ExternalAcknowledgement {
        match self {
            Key::Enter | Key::Char('\r' | '\n' | ' ' | '\x03') => ExternalAcknowledgement::Consume,
            Key::Char('b' | 'k' | 'u' | 'g')
            | Key::Up
            | Key::Special {
                name: [b'k', b'P'],
                modifiers: 0,
            } => ExternalAcknowledgement::Ignore,
            _ => ExternalAcknowledgement::Replay,
        }
    }
}
impl Editor {
    pub fn input_buffer_needs_key(&self) -> bool {
        if self.message_acknowledgement.is_some()
            || self
                .history_output
                .as_ref()
                .is_some_and(|output| output.more())
            || self.pending_substitute.is_some()
            || self.range_confirmation_is_pending()
        {
            return true;
        }
        if self.pending_readonly.is_some()
            || self.pending_shell.is_some()
            || self.pending_load.is_some()
            || self.quickfix.read_pending()
            || self.pending_save.is_some()
            || self.pending_clipboard.is_some()
            || self.pending_ex.is_some()
            || self.pending_filename_completion.is_some()
            || self.pending_history_output.is_some()
        {
            return false;
        }
        self.input.is_empty()
            || self.mapping_is_waiting()
            || self.input.terminal_is_pending(false, false)
    }
    pub fn observe_input_buffer(&mut self) {
        self.input_buffer_events = Some(Vec::new());
    }
    pub fn take_input_buffer_events(&mut self) -> Option<Vec<InputBufferEvent>> {
        self.input_buffer_events.as_mut().map(std::mem::take)
    }
    pub(super) fn input_buffer_event(&mut self, event: InputBufferEvent) {
        if (self.normal_frames.is_empty()
            || matches!(event, InputBufferEvent::TerminalConsumed { .. }))
            && let Some(events) = self.input_buffer_events.as_mut()
        {
            events.push(event);
        }
    }
    pub fn normal_interrupt_hint_visible(&self) -> bool {
        matches!(
            self.message.as_deref(),
            Some(CLEAN_INTERRUPT_HINT | MODIFIED_INTERRUPT_HINT)
        )
    }
    fn normal_interrupt_hint(&self) -> Option<&'static str> {
        (self.mode == Mode::Normal
            && self.command_line.is_none()
            && self.search_input.is_none()
            && self.parser.is_idle()
            && !self.record_register_pending
            && self.pending_readonly.is_none()
            && self.pending_shell.is_none()
            && self.pending_load.is_none()
            && self.pending_save.is_none()
            && self.pending_clipboard.is_none()
            && self.pending_ex.is_none()
            && self.pending_filename_completion.is_none()
            && self.pending_substitute.is_none()
            && self.pending_history_output.is_none())
        .then(|| {
            if self.any_buffer_is_modified() {
                MODIFIED_INTERRUPT_HINT
            } else {
                CLEAN_INTERRUPT_HINT
            }
        })
    }
    fn show_normal_interrupt_hint(&mut self, hint: &str) {
        let width = self.message_footer_columns();
        let room = width.saturating_sub(1);
        if hint.len() <= usize::from(room) {
            self.report_message(hint.into());
            return;
        }
        let display = if self.short_message(b'T') {
            match room {
                0 => hint.to_owned(),
                1 | 2 => "...".into(),
                _ => crate::native_message::truncate_native_message(
                    hint.as_bytes(),
                    usize::from(room),
                    self.ambiwidth(),
                )
                .as_str()
                .to_owned(),
            }
        } else {
            hint.to_owned()
        };
        let wait = display.len() >= usize::from(width);
        let line = crate::MessageLine::new(hint.as_bytes().to_vec(), display);
        if wait {
            self.show_message_output_lines(vec![line]);
            self.mark_history_interrupted();
        } else {
            self.report_text_cursor_message_lines(vec![line]);
        }
    }
    fn interrupt_keeps_command_echo(&self) -> bool {
        self.mode == Mode::Normal
            && self.command_line.is_none()
            && (!self.parser.is_idle() || self.record_register_pending)
    }
    pub fn prepend_keys(&mut self, keys: Vec<QueuedKey>) {
        self.input.prepend_with_silence(keys, 1, self.input_silent);
    }
    pub(super) fn flush_generated_input(&mut self) {
        self.cancel_mapping();
        self.input.discard_generated();
        self.input_buffer_event(InputBufferEvent::DiscardGenerated);
    }
    /// Return physical terminal input to the caller for an external acknowledgement.
    pub fn reclaim_terminal_input(&mut self) -> usize {
        self.cancel_mapping();
        self.input.reclaim_terminal()
    }
    pub fn external_acknowledgement(&self, key: Key) -> ExternalAcknowledgement {
        match key.external_acknowledgement() {
            ExternalAcknowledgement::Ignore if !self.message_paging_enabled() => {
                ExternalAcknowledgement::Replay
            }
            response => response,
        }
    }
    /// Acknowledge an external command without remapping or recording its response.
    pub fn acknowledge_generated_input(&mut self) -> bool {
        while let Some(input) = self.input.front_key() {
            if input.source == KeySource::Typed {
                return false;
            }
            match self.external_acknowledgement(input.key) {
                ExternalAcknowledgement::Replay => {
                    // Preserve the original remap and silence flags when replaying.
                    return true;
                }
                response => {
                    self.input.pop_front();
                    self.input_buffer_event(InputBufferEvent::Consume(input));
                    if response == ExternalAcknowledgement::Consume {
                        return true;
                    }
                }
            }
        }
        false
    }
    pub fn queued_keys(&self) -> impl Iterator<Item = &QueuedKey> {
        self.input.iter()
    }
    pub fn input_context(&self) -> Option<QueuedKey> {
        self.current_input
    }
    pub(super) fn drain_input(&mut self) -> Vec<Effect> {
        let mut effects = self.finish_substitute_operator();
        self.activate_history_report();
        let mut consumed = 0;
        while consumed < INPUT_QUANTUM
            && !self.history_report_blocks_input()
            && self.pending_readonly.is_none()
            && self.pending_shell.is_none()
            && self.pending_load.is_none()
            && !self.quickfix.read_pending()
            && self.pending_clipboard.is_none()
            && self.pending_ex.is_none()
            && self.pending_filename_completion.is_none()
            && self.pending_history_output.is_none()
        {
            consumed += 1;
            self.sync_undo_time();
            self.activate_history_report();
            let confirming =
                self.pending_substitute.is_some() || self.range_confirmation_is_pending();
            let reporting = self.history_output.is_some()
                && !self
                    .input
                    .iter()
                    .next()
                    .is_some_and(|input| self.normal_history_input(*input));
            let paging = self
                .history_output
                .as_ref()
                .is_some_and(|output| output.more());
            if paging && !self.input.has_message_response() {
                break;
            }
            if self
                .pending_substitute
                .as_ref()
                .is_some_and(|task| task.scroll.is_some())
            {
                break;
            }
            if !confirming
                && !paging
                && let Some(action) = self.input.take_action()
            {
                let next = match action {
                    crate::input_queue::InputAction::NormalEnd => self.finish_normal(),
                    crate::input_queue::InputAction::GlobalStep => self.advance_global(),
                    crate::input_queue::InputAction::ExBatch(batch) => self.advance_ex_batch(batch),
                    crate::input_queue::InputAction::ExContinuation {
                        command,
                        input,
                        output,
                    } => {
                        self.current_input = input;
                        if command.is_empty() {
                            Vec::new()
                        } else if let Some(output) =
                            output.filter(|report| !report.lines.is_empty())
                        {
                            self.execute_ex_after_file_output(&command, *output, true)
                        } else {
                            self.execute_ex_text_retaining_output(&command)
                        }
                    }
                };
                let quit = next.contains(&Effect::Quit);
                effects.extend(next);
                if quit {
                    self.input.clear();
                    self.cancel_normal();
                    self.cancel_global();
                    break;
                }
                continue;
            }
            if !confirming && !paging && self.input.prepare_front() {
                continue;
            }
            let raw_insert_escape = self.insert_treats_escape_as_key()
                && !reporting
                && self.message_acknowledgement.is_none()
                && self
                    .input
                    .front_key()
                    .is_some_and(|input| input.key == Key::Escape);
            if (self.command_line_literal || self.insert_literal.is_some() || raw_insert_escape)
                && !confirming
                && !paging
            {
                self.input.literal_terminal_front();
            }
            if self.input.terminal_needs_reparse(confirming, paging) {
                break;
            }
            let mut mapping_timed_out = false;
            if !confirming && !reporting {
                match self.prepare_mapping() {
                    crate::mapping::MappingStep::Expanded => continue,
                    crate::mapping::MappingStep::Waiting(next) => {
                        if !self.insert_key_has_lookahead {
                            self.terminal_insert_run = 0;
                        }
                        effects.extend(next);
                        break;
                    }
                    crate::mapping::MappingStep::Literal => {}
                    crate::mapping::MappingStep::TimedOut => mapping_timed_out = true,
                }
            }
            if !mapping_timed_out
                && let Some((count, key)) = self.input.convert_terminal_front(confirming, paging)
            {
                self.input_buffer_event(InputBufferEvent::NormalizeTerminal { count, key });
                continue;
            }
            if !mapping_timed_out
                && !confirming
                && !reporting
                && !self.command_line_literal
                && !self
                    .input
                    .front_key()
                    .is_some_and(|input| self.emacs_keeps_meta(input.key))
            {
                let remap = !matches!(self.option("remap"), Some(crate::OptionValue::Bool(false)));
                if let Some((input, key)) = self.input.merge_modifier_front(remap) {
                    self.input_buffer_event(InputBufferEvent::MergeModifier { input, key });
                    continue;
                }
            }
            if !mapping_timed_out && self.input.terminal_is_pending(confirming, paging) {
                break;
            }
            let next_input = if confirming {
                self.input.pop_substitute_response()
            } else if paging {
                self.input.pop_message_response()
            } else {
                self.input.pop_front_context()
            };
            let Some((input, silent)) = next_input else {
                break;
            };
            if !input.source.is_internal() {
                self.input_buffer_event(InputBufferEvent::Consume(input));
            }
            self.input_silent = silent;
            let recorded_start = self.pending_record_start.take();
            self.current_record_start = recorded_start;
            self.note_input_source(input);
            self.mapping_depth = 0;
            self.current_input = Some(input);
            let mut next = if self.range_confirmation_is_pending() {
                self.answer_range_confirmation(input.key)
            } else if confirming {
                if input.source == KeySource::Typed && input.key == Key::Char('\x03') {
                    self.interrupt_input()
                } else {
                    self.answer_substitute(input.key)
                }
            } else {
                self.consume_key(input.key)
            };
            next.extend(self.finish_substitute_operator());
            next.extend(self.take_startup_load_effects());
            let mut clipboard = self.clipboard_write_effects();
            clipboard.append(&mut next);
            let next = clipboard;
            let quit = next.contains(&Effect::Quit);
            effects.extend(next);
            if quit {
                self.cancel_normal();
                self.cancel_global();
                self.input.clear();
                break;
            }
            // Replayed Normal commands must see the restored body viewport.
            if self.history_restore_needs_preparation() || self.completion_cancellation_pending() {
                break;
            }
            if input.source == KeySource::Typed
                && input.key == Key::Char('\x03')
                && self.normal_interrupt_hint_visible()
            {
                break;
            }
        }
        if self.input.is_empty()
            && !self.history_report_blocks_input()
            && self.pending_readonly.is_none()
            && self.pending_clipboard.is_none()
            && self.pending_ex.is_none()
            && self.pending_filename_completion.is_none()
            && self.pending_history_output.is_none()
        {
            self.macro_active = false;
        }
        let runnable = if self.range_confirmation_is_pending() {
            self.input.has_substitute_response()
        } else if let Some(task) = self.pending_substitute.as_ref() {
            task.scroll.is_none() && self.input.has_substitute_response()
        } else if self
            .history_output
            .as_ref()
            .is_some_and(|output| output.more())
        {
            self.input.has_message_response()
        } else {
            !self.mapping_is_waiting() && !self.input.is_empty()
        };
        if runnable
            && !self.input.terminal_is_pending(
                self.pending_substitute.is_some() || self.range_confirmation_is_pending(),
                self.history_output
                    .as_ref()
                    .is_some_and(|output| output.more()),
            )
            && !self.history_report_blocks_input()
            && self.pending_readonly.is_none()
            && self.pending_shell.is_none()
            && self.pending_load.is_none()
            && self.pending_clipboard.is_none()
            && self.pending_ex.is_none()
            && self.pending_filename_completion.is_none()
            && self.pending_history_output.is_none()
            && !self.input_scheduled
        {
            self.input_scheduled = true;
            effects.push(Effect::ContinueInput);
        }
        for (id, count) in self.input.take_terminal_consumed() {
            self.input_buffer_event(InputBufferEvent::TerminalConsumed { id, count });
        }
        self.activate_history_report();
        effects
    }
    pub(crate) fn note_input_source(&mut self, input: QueuedKey) {
        if self.mode != Mode::Insert
            && input.source == KeySource::Typed
            && self.history_output.is_none()
        {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].close_undo_group();
        }
        if input.source == KeySource::Typed {
            self.command_history.typed();
            self.macro_active = false;
            if self.message_acknowledgement.is_none() && self.history_output.is_none() {
                self.record_typed_key(input.key);
            }
        }
    }
    pub(super) fn interrupt_key(&mut self) -> Vec<Effect> {
        let rows = self.command_line_display_rows();
        let file_report = self.retained_file_report_output.take();
        self.command_history.typed();
        self.remember_command_history(true);
        let hint = self.normal_interrupt_hint();
        let echo = if self.interrupt_keeps_command_echo() {
            self.command_line_echo.take()
        } else {
            None
        };
        let effects = self.interrupt_input();
        if let Some(hint) = hint {
            if let Some((output, FileReportDisplay::Confirmed)) = file_report {
                self.interrupt_retained_file_report(output, hint);
            } else {
                self.show_normal_interrupt_hint(hint);
            }
        } else if let Some((output, FileReportDisplay::DirectInput)) = file_report {
            self.retained_file_report_output = Some((
                output,
                FileReportDisplay::AfterDirectInput { rows, column: 0 },
            ));
        } else if let Some(echo) = echo
            && self.message.is_none()
        {
            self.command_line_echo = Some(echo);
        }
        effects
    }
    pub(super) fn interrupt_input(&mut self) -> Vec<Effect> {
        self.pending_ctrl_x = None;
        self.command_palette = None;
        self.focus_tree(false);
        self.retained_file_report_output = None;
        self.pending_range_confirmation = None;
        if let Some(request) = self.pending_readonly.as_ref().map(|task| task.request) {
            return self.finish_readonly_warning(request, true);
        }
        self.cancel_filter_preparation();
        self.clear_history_report();
        self.cancel_mapping();
        self.input_silent = false;
        let quiet_substitution = self.substitution_prompt_is_silent();
        if !quiet_substitution {
            self.message = None;
        }
        if self.command_line.is_none() {
            // Vim's main loop reads the interrupt again while flushing got_int.
            self.record_typed_key(Key::Char('\x03'));
        }
        if self.mode != Mode::Insert {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].close_undo_group();
        }
        let interrupted_substitute = self.cancel_substitute_confirmation();
        self.cancel_normal();
        self.cancel_global();
        self.input.clear();
        self.pending_escape = None;
        self.pending_clipboard = None;
        self.cancel_history_command();
        self.history_output = None;
        if self.command_line.is_some() {
            self.cancel_completion_input();
        }
        if !self.completion_cancellation_pending() && !self.completion_listing_dismissed() {
            self.command_completion_output = None;
        }
        let mut effects = self.cancel_ex_io();
        effects.extend(self.cancel_vimgrep());
        effects.extend(self.cancel_lsp_commands());
        effects.extend(self.cancel_filename_completion());
        self.macro_active = false;
        self.record_register_pending = false;
        self.restore_search_origin();
        self.command_line = None;
        if !quiet_substitution || interrupted_substitute.is_some() {
            self.command_line_echo = None;
        }
        self.command_line_register = None;
        self.command_line_literal = false;
        self.command_line_literal_number = Default::default();
        self.command_line_wild_escape = false;
        self.discard_command_completion();
        self.search_input = None;
        self.parser.reset();
        if matches!(self.mode, Mode::Visual { .. }) {
            self.leave_visual();
        }
        if self.mode == Mode::Insert {
            self.insert_count = 1;
            self.insert_key(Key::Escape);
        }
        self.pending_change = None;
        if let Some((message, print)) = interrupted_substitute {
            if print {
                self.report_text_cursor_lines(vec![message, String::new()]);
                self.activate_text_cursor_lines();
                self.mark_history_interrupted();
            } else {
                self.report_text_cursor_message(message);
            }
        }
        effects
    }
    fn acknowledge_message(&mut self, key: Key) -> Vec<Effect> {
        if matches!(key, Key::Char('b' | 'k' | 'u' | 'g')) {
            return Vec::new();
        }
        let acknowledgement = self
            .message_acknowledgement
            .take()
            .expect("waiting for acknowledgement");
        if acknowledgement == crate::MessageAcknowledgement::Quit {
            self.input.clear();
            return vec![Effect::Quit];
        }
        self.clear_history_report();
        self.readonly_message_preview = None;
        self.readonly_read_report = None;
        self.message = None;
        if matches!(key, Key::Enter | Key::Char('\r' | '\n' | ' ' | '\x03')) {
            return Vec::new();
        }
        if self
            .current_input
            .is_some_and(|input| input.source == KeySource::Typed)
        {
            self.record_typed_key(key);
        }
        self.consume_key(key)
    }
    fn cancel_file_report_input(&mut self, column: u16) {
        let rows = self.command_line_display_rows();
        self.retained_file_report_output =
            self.retained_file_report_output
                .take()
                .and_then(|(output, display)| {
                    (display == FileReportDisplay::DirectInput)
                        .then_some((output, FileReportDisplay::AfterDirectInput { rows, column }))
                });
    }
    pub fn ctrl_x_timer_is_waiting(&self, id: crate::TimerId) -> bool {
        self.pending_ctrl_x == Some(id)
    }

    pub(super) fn decrement_after_ctrl_x(&mut self) -> Vec<Effect> {
        self.execute_normal_command(Command::Increment {
            subtract: true,
            count: None,
        })
    }

    pub(super) fn consume_key(&mut self, key: Key) -> Vec<Effect> {
        if self.pending_ctrl_x.take().is_some() {
            match key {
                Key::Escape | Key::Char('\x03') => return Vec::new(),
                Key::Left | Key::Right | Key::Up | Key::Down => {
                    self.parser.push(Key::Char('\x17'));
                }
                _ => {
                    let mut effects = self.decrement_after_ctrl_x();
                    effects.extend(self.consume_key(key));
                    return effects;
                }
            }
        }
        if let Some(effects) = self.answer_file_change(key) {
            return effects;
        }
        let key = match key {
            Key::Native(value) if value.has_noncanonical_encoding() => {
                if let Some(character) = value.as_char() {
                    Key::received_character(character, 0)
                } else {
                    Key::Native(rv_core::NativeCodepoint::new(value.value()).expect("native key"))
                }
            }
            _ => key,
        };
        if self.tree_focused() {
            if (key == Key::Char(':') && self.file_tree().unwrap().query().is_none())
                || key == Key::from_terminal_code(*b"k2", 0)
            {
                self.focus_tree(false);
            } else if key == Key::from_terminal_code(*b"k3", 0) {
                return self.toggle_file_tree();
            } else {
                return self.file_tree_key(key);
            }
        }
        if self.command_palette.is_some() {
            return self.palette_key(key);
        }
        if self.command_line.is_none()
            && let Some((_, display)) = self.retained_file_report_output.as_mut()
        {
            match (key, *display) {
                (Key::Char(':' | '\x03'), FileReportDisplay::Confirmed)
                | (Key::Char(':' | '/' | '?'), FileReportDisplay::DirectInput) => {}
                (Key::Char('/' | '?'), FileReportDisplay::Confirmed) => {
                    *display = FileReportDisplay::ConfirmedSearch;
                }
                (
                    Key::Char(':' | '/' | '?'),
                    FileReportDisplay::AfterDirectInput { .. }
                    | FileReportDisplay::AfterDirectOutput,
                ) => {
                    *display = FileReportDisplay::Confirmed;
                }
                _ => {
                    if matches!(display, FileReportDisplay::AfterDirectInput { .. }) {
                        self.command_line_echo = None;
                    }
                    self.retained_file_report_output = None;
                }
            }
        }
        self.insert_escape_preview = false;
        let direct_zero = matches!(key, Key::Native(value) if value.value() == 0)
            && self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed && !input.remap);
        let key = if direct_zero { Key::Char('\0') } else { key };
        let received_key = key;
        if self.consume_completion_page_key(key) {
            return Vec::new();
        }
        let continuing_completion_acknowledgement = self.continues_completion_acknowledgement();
        if self.command_line.is_none()
            && !(matches!(key, Key::Char(':' | '/' | '?')) && continuing_completion_acknowledgement)
            && (key != Key::Char('\x0c')
                || continuing_completion_acknowledgement
                || self
                    .command_completion_output
                    .as_ref()
                    .is_some_and(crate::HistoryOutput::is_completion_listing))
        {
            self.command_completion_output = None;
        }
        if self.history_output.is_some()
            && !self
                .current_input
                .is_some_and(|input| self.normal_history_input(input))
        {
            return self.consume_history_output_key(key);
        }
        if self.message_acknowledgement.is_some() {
            return self.acknowledge_message(key);
        }
        if self.command_line.is_none()
            && self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed)
        {
            self.ex_scrollback_fragment = None;
        }
        let retain_silent_filter_echo = self.retain_silent_filter_echo
            && self.filter_message_is_ephemeral()
            && !matches!(key, Key::Char(':' | '\x0c'));
        self.retain_silent_filter_echo = retain_silent_filter_echo;
        let starts_prompt = self.mode != Mode::Insert && matches!(key, Key::Char(':' | '/' | '?'));
        let quickfix_enter = self.command_line.is_none()
            && matches!(key, Key::Enter | Key::Char('\r'))
            && self.mode == Mode::Normal
            && self.parser.mapping_allowed()
            && !self.parser.operator_pending()
            && self.is_quickfix_buffer(self.windows[self.active_window].buffer);
        let retain_text_footer = (!self.show_mode() || quickfix_enter)
            && self.command_line.is_none()
            && !self.record_register_pending
            && self.recording.is_none()
            && !starts_prompt
            && !matches!(key, Key::Char('\x03' | '\x0c'))
            && !self.normal_interrupt_hint_visible()
            && self.text_cursor_message_visible();
        if retain_text_footer && let Some(message) = self.text_cursor_message.as_mut() {
            message.keep_cursor = true;
        }
        if !(retain_silent_filter_echo
            || retain_text_footer
            || self.retain_history_message()
            || self.edit_file_report_visible() && self.input.has_ex_continuation())
        {
            self.clear_history_report();
            if self.message.as_deref() != Some(crate::READONLY_WARNING) {
                self.message = None;
            }
        }
        if key == Key::Char('\x03') && !self.command_line_literal && self.insert_literal.is_none() {
            if self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed)
                && self.physical_ctrl_c_interrupts()
            {
                return self.interrupt_key();
            } else {
                self.cancel_file_report_input(0);
                let hint = self.normal_interrupt_hint();
                let keep_echo = self.interrupt_keeps_command_echo();
                if self.mode == Mode::Insert {
                    self.insert_key(Key::Escape);
                } else {
                    self.remember_command_history(
                        self.current_input
                            .is_some_and(|input| input.source == KeySource::Typed),
                    );
                    if matches!(self.mode, Mode::Visual { .. }) {
                        self.leave_visual();
                    }
                    self.restore_search_origin();
                    self.command_line = None;
                    if !keep_echo {
                        self.command_line_echo = None;
                    }
                    self.search_input = None;
                    self.parser.reset();
                }
                if let Some(hint) = hint {
                    self.show_normal_interrupt_hint(hint);
                }
            }
            return Vec::new();
        }
        if self.record_register_pending {
            self.start_recording(key);
            return Vec::new();
        }
        if self.mode == Mode::Insert {
            let lines = retain_text_footer.then(|| self.buffer().line_count());
            let key = if key == Key::Char('\n') {
                Key::Enter
            } else {
                key
            };
            let effects = self.insert_lsp_key(key).unwrap_or_else(|| {
                self.insert_key(key);
                Vec::new()
            });
            if lines.is_some_and(|before| before != self.buffer().line_count())
                && self.text_cursor_message_visible()
            {
                self.clear_retained_text_footer();
            }
            return effects;
        }
        let key = match self.command_line_emacs_key(key) {
            Some(EmacsKey::LineStart) => Key::from_terminal_code(*b"kh", 0),
            Some(EmacsKey::LineEnd) => Key::from_terminal_code(*b"@7", 0),
            Some(EmacsKey::CharForward) => Key::Right,
            Some(EmacsKey::CharBackward) => Key::Left,
            Some(edit) => return self.edit_command_line_emacs(edit),
            None => key,
        };
        if self.mode == Mode::Normal && self.command_line.is_none() && key == Key::Char('\x0c') {
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
            self.unreported_move = None;
            if self.message.as_deref() == Some(crate::READONLY_WARNING) {
                self.message = None;
            }
            self.command_line_echo = None;
        }
        let command_ctrl_a_modifiers = if self.command_line.is_some() {
            match key {
                Key::Modified {
                    character: '\x01',
                    modifiers,
                } => modifiers,
                Key::Control('\x01') => 4,
                Key::Alt('\x01') => 8,
                _ => 0,
            }
        } else {
            0
        };
        let completion_code = if direct_zero { 0 } else { key.native_code() };
        let wildchar = match self.option("wildchar") {
            Some(crate::OptionValue::Int(value)) => *value,
            _ => 9,
        };
        let wildcharm = match self.option("wildcharm") {
            Some(crate::OptionValue::Int(value)) => *value,
            _ => 0,
        };
        let typed = self
            .current_input
            .is_some_and(|input| input.source == KeySource::Typed);
        let finish = matches!(completion_code, 10 | 13)
            || matches!(
                key,
                Key::Special {
                    name: [b'K', b'A'],
                    modifiers: 0
                }
            )
            || (key == Key::Escape && !typed);
        let wild = self.command_line.is_some()
            && !finish
            && self.search_input.is_none()
            && !self.command_line_literal
            && ((completion_code == wildchar && typed && !self.command_line_wild_escape)
                || (completion_code == wildcharm && (wildcharm != 0 || direct_zero)));
        let backtab_key = key == Key::from_terminal_code(*b"kB", 0)
            || matches!(key, Key::Modified { character: '\t', modifiers } if modifiers & 2 != 0);
        let key = if self.command_line.is_some() {
            match key {
                Key::Modified {
                    character: '\t',
                    modifiers,
                } if modifiers & 2 != 0 => Key::from_terminal_code(*b"kB", modifiers & !2),
                Key::Char('\r')
                | Key::Special {
                    name: [b'K', b'A'],
                    modifiers: 0,
                } => Key::Enter,
                Key::Control(c) | Key::Modified { character: c, .. } => Key::Char(c),
                Key::Alt(c) => Key::Char(if c.is_ascii() {
                    char::from(c as u8 | 0x80)
                } else {
                    c
                }),
                key => key,
            }
        } else {
            key
        };
        self.begin_command_line_key(Some(key));
        let backtab = self.command_line.is_some()
            && !self.command_line_literal
            && backtab_key
            && !wild
            && completion_code != wildchar
            && (self.command_completion.is_some()
                || self
                    .current_input
                    .is_some_and(|input| input.source == KeySource::Typed));
        if self.command_line.is_some()
            && !self.command_line_literal
            && matches!(key, Key::Up | Key::Down)
            && let Some(effects) = self.complete_menu_directory(key)
        {
            return effects;
        }
        let menu_arrow =
            self.completion_menu_accepts_arrows() && matches!(key, Key::Left | Key::Right);
        let cycle_control = self.command_completion.is_some()
            && !self.command_line_literal
            && (menu_arrow || matches!(key, Key::Char('\x0e' | '\x10')));
        use crate::command_line_completion::CompletionKey;
        let direct_completion = if self.command_line.is_some()
            && self.search_input.is_none()
            && !self.command_line_literal
            && !wild
        {
            match key {
                Key::Char('\x0c') => Some(CompletionKey::Longest),
                Key::Char('\x01') if command_ctrl_a_modifiers == 0 => Some(CompletionKey::All),
                _ => None,
            }
        } else {
            None
        };
        if (!wild && !backtab && !cycle_control && direct_completion.is_none())
            || self.command_line_literal
        {
            self.discard_command_completion();
        }
        if self.command_line.is_some() && self.command_line_literal {
            return self.consume_command_line_literal(received_key);
        }
        if self.command_line.is_some()
            && let Some(paste) = self.command_line_register.take()
        {
            if paste == CommandLineRegisterPaste::Typed && matches!(key, Key::Char('\x12' | '\x0f'))
            {
                self.command_line_register = Some(CommandLineRegisterPaste::Literal);
                return Vec::new();
            }
            self.remove_command_line_register_echo();
            if key != Key::Escape
                && let Key::Char(c) = key
            {
                let text = crate::RegisterName::new(c)
                    .and_then(|name| self.register(name))
                    .map(|r| {
                        let text = match paste {
                            CommandLineRegisterPaste::Literal => r.into_owned().text,
                            CommandLineRegisterPaste::Typed => command_register_text(&r.text),
                        };
                        command_register_lines(text)
                    });
                if let Some(text) = text {
                    if paste == CommandLineRegisterPaste::Typed {
                        self.prepend_keys(command_register_keys(&text));
                    } else {
                        let command = self.command_line.as_mut().expect("register input");
                        let start = self
                            .command_line_cursor
                            .unwrap_or(command.len())
                            .min(command.len());
                        let tail = start == command.len();
                        command.insert_text(start, &text);
                        if self.command_line_cursor.is_some() {
                            self.command_line_cursor = Some(start + text.len());
                        }
                        if tail {
                            self.append_command_line_echo(start);
                        } else {
                            self.redraw_command_line_echo();
                        }
                        self.sync_command_line_cursor();
                    }
                }
            }
            // Vim redraws the whole command to clear the register prompt.
            self.command_line_draw_start = 0;
            return Vec::new();
        }
        let mut literal_tab = key == Key::Char('\t')
            && self.command_line().is_some_and(|command| {
                !wild
                    || (command.ends_with('\\')
                        && self
                            .ex_handler
                            .as_ref()
                            .is_none_or(|handler| handler.accepts_quoted_tab(command)))
            });
        if literal_tab {
            self.discard_command_completion();
        }
        let mut completion_literal = false;
        if self.search_input.is_some() && key == Key::Char('\x0c') {
            if self.complete_search_character() {
                self.command_line_typed |= typed;
                return Vec::new();
            }
            completion_literal = true;
        }
        let list = key == Key::Char('\x04') && self.command_line.is_some() && !wild;
        if ((wild && !literal_tab)
            || backtab
            || cycle_control
            || list
            || direct_completion.is_some())
            && self.search_input.is_none()
        {
            let completion_key = if wild {
                CompletionKey::Wild
            } else if list {
                CompletionKey::List
            } else if let Some(key) = direct_completion {
                key
            } else if backtab || matches!(key, Key::Char('\x10') | Key::Left) {
                CompletionKey::Previous
            } else {
                CompletionKey::Next
            };
            if let Some(effects) = self.complete_command_line(completion_key) {
                self.command_line_wild_escape = key == Key::Escape;
                return effects;
            }
            completion_literal = true;
            literal_tab |= key == Key::Char('\t');
        }
        if list && self.search_input.is_some() {
            completion_literal = true;
        }
        if self.command_line.is_some() && matches!(key, Key::Char('\x16' | '\x11')) {
            self.command_line_literal = true;
            self.command_line_literal_number =
                crate::command_line_literal::LiteralNumber::start(received_key);
            self.command_line_literal_echo();
            return Vec::new();
        }
        let key = if self.command_line.is_some()
            && key == Key::Escape
            && self
                .current_input
                .is_some_and(|input| input.source != KeySource::Typed)
        {
            Key::Enter
        } else {
            key
        };
        if self.command_line.is_some() && key == Key::Char('\x12') {
            self.command_line_register_echo();
        }
        if self.command_line.is_some() {
            if self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed)
            {
                self.command_line_typed = true;
            }
            if matches!(key, Key::Up | Key::Down | Key::Char('\x10' | '\x0e')) {
                self.browse_command_history(key);
                return Vec::new();
            }
            if matches!(key, Key::Enter | Key::Escape | Key::Char('\n')) {
                self.remember_command_history(false);
            }
        }
        let mut command_cursor = self
            .command_line
            .as_ref()
            .map(|command| {
                self.command_line_cursor
                    .unwrap_or(command.len())
                    .min(command.len())
            })
            .unwrap_or(0);
        let mut cursor_changed = self.command_line_cursor.is_some();
        let mut echo_append = None;
        let mut echo_rewrite = None;
        let mut echo_redraw = false;
        let mut echo_redraw_start = 0;
        let completion_input_overlay = self.completion_input_overlay();
        let register_key = self
            .current_input
            .is_some_and(|input| input.source == KeySource::RegisterPaste);
        if let Some(command) = self.command_line.as_mut() {
            if self
                .current_input
                .is_some_and(|input| input.source == KeySource::Typed)
            {
                self.command_line_typed = true;
            }
            match key {
                key if key == Key::Char('\x02')
                    || key.line_edge().is_some_and(|edge| !edge.end) =>
                {
                    command_cursor = 0;
                    cursor_changed = true;
                }
                key if key == Key::Char('\x05') || key.line_edge().is_some_and(|edge| edge.end) => {
                    command_cursor = command.len();
                    cursor_changed = true;
                }
                Key::Left => {
                    command_cursor = command_boundaries(command)
                        .into_iter()
                        .take_while(|&byte| byte < command_cursor)
                        .last()
                        .unwrap_or(0);
                    cursor_changed = true;
                }
                Key::Right => {
                    command_cursor = command_boundaries(command)
                        .into_iter()
                        .find(|&byte| byte > command_cursor)
                        .unwrap_or(command.len());
                    cursor_changed = true;
                }
                Key::Escape => {
                    self.cancel_file_report_input(0);
                    self.cancel_completion_input();
                    self.restore_search_origin();
                    self.command_line = None;
                    self.command_line_echo = None;
                    if self.search_input.take().is_some() {
                        self.pending_change = None;
                    }
                }
                Key::Enter | Key::Char('\n') => {
                    let file_report = self.retained_file_report_output.take();
                    let scroll = self.command_line_display_rows().saturating_sub(1);
                    self.restore_search_origin();
                    let wrapped_echo = if scroll != 0 && self.search_input.is_none() {
                        self.capture_wrapped_listing_echo()
                    } else {
                        None
                    };
                    let search_echo = (scroll > 0
                        && self.search_input.is_some()
                        && file_report.is_none()
                        && !self.input_silent)
                        .then(|| {
                            if self.short_message(b'S') {
                                Vec::new()
                            } else {
                                self.wrapped_search_echo(scroll)
                            }
                        });
                    self.complete_command_line_echo();
                    let command = self.command_line.take().expect("command line");
                    let direct_echo = file_report.as_ref().and_then(|(_, display)| {
                        (*display == FileReportDisplay::DirectInput)
                            .then(|| self.completed_command_line_echo().cloned())
                            .flatten()
                    });
                    if let Some((
                        output,
                        display @ (FileReportDisplay::DirectInput
                        | FileReportDisplay::ConfirmedSearch),
                    )) = file_report.as_ref()
                    {
                        self.start_file_report_continuation(
                            output,
                            (*display == FileReportDisplay::ConfirmedSearch).then_some(scroll + 1),
                        );
                    }
                    if let Some(input) = self.search_input.take() {
                        let wrapped_search =
                            self.complete_search_input(&command, input, search_echo);
                        self.finish_completion_acknowledgement(true);
                        if !wrapped_search
                            && !matches!(file_report, Some((_, FileReportDisplay::ConfirmedSearch)))
                        {
                            self.finish_wrapped_command_line(scroll);
                        }
                        return Vec::new();
                    }
                    let start =
                        command.len() - command.as_str().trim_start_matches([' ', '\t']).len();
                    let normal_depth = self.normal_frames.len();
                    let effects = self.execute_ex_text(&command.slice(start..command.len()));
                    self.finish_completion_acknowledgement(false);
                    self.finish_wrapped_command_line(scroll);
                    if self.substitution_prompt_is_silent() && wrapped_echo.is_some() {
                        self.command_line_echo = wrapped_echo;
                    } else if let Some(echo) = wrapped_echo {
                        self.keep_wrapped_normal_echo(normal_depth, echo, scroll);
                    }
                    if let Some((output, display)) = file_report
                        && self.message.is_none()
                        && self.history_output.is_none()
                        && effects
                            .iter()
                            .all(|effect| matches!(effect, Effect::ContinueInput))
                    {
                        if display == FileReportDisplay::DirectInput {
                            self.command_line_echo = direct_echo;
                            self.retained_file_report_output = Some((
                                output,
                                FileReportDisplay::AfterDirectInput {
                                    rows: scroll + 1,
                                    column: 0,
                                },
                            ));
                        } else {
                            self.clear_completed_command_line_echo();
                        }
                    }
                    if !command.is_empty()
                        && self.command_line_typed
                        && !self.preserve_ex_command_register
                    {
                        self.last_command = Some(command);
                    }
                    return effects;
                }
                Key::Char('\x12') => {
                    self.command_line_register = Some(CommandLineRegisterPaste::Typed);
                }
                Key::Backspace | Key::Char('\x08' | '\x7f')
                    if !register_key || key != Key::Char('\x7f') =>
                {
                    if command.is_empty() {
                        self.cancel_file_report_input(1);
                        self.restore_search_origin();
                        self.command_line = None;
                        self.command_line_echo = None;
                        self.search_input = None;
                        self.pending_change = None;
                    } else if self.command_line_cursor.is_none() {
                        let start = command_boundaries(command)
                            .into_iter()
                            .next_back()
                            .unwrap_or(0);
                        command.truncate(start);
                        command_cursor = command.len();
                        echo_redraw = true;
                    } else if command_cursor > 0 {
                        let start = command_boundaries(command)
                            .into_iter()
                            .take_while(|&byte| byte < command_cursor)
                            .last()
                            .unwrap_or(0);
                        command.replace_range(start..command_cursor, &"".into());
                        command_cursor = start;
                        echo_redraw = true;
                    }
                }
                Key::Char('\x15' | '\x17') => {
                    let start = if key == Key::Char('\x15') {
                        0
                    } else {
                        command_word_start(command, command_cursor)
                    };
                    command.replace_range(start..command_cursor, &rv_core::ByteText::default());
                    command_cursor = start;
                    echo_redraw = true;
                }
                Key::Char('\x01') => {
                    let text = if command_ctrl_a_modifiers == 0 {
                        "\x01".to_owned()
                    } else {
                        let modifiers = command_ctrl_a_modifiers | 4;
                        let mut name = String::from("<");
                        for (mask, prefix) in [(8, "M-"), (16, "T-"), (4, "C-"), (2, "S-")] {
                            if modifiers & mask != 0 {
                                name.push_str(prefix);
                            }
                        }
                        match modifiers & 96 {
                            32 => name.push_str("2-"),
                            64 => name.push_str("3-"),
                            96 => name.push_str("4-"),
                            _ => {}
                        }
                        name.push_str("A>");
                        name
                    };
                    if command.has_raw_bytes() || completion_input_overlay {
                        echo_rewrite = Some(command_cursor);
                    } else if command_cursor == command.len() {
                        echo_append = Some(command_cursor);
                    } else {
                        echo_redraw = true;
                        echo_redraw_start = command_cursor;
                    }
                    command.insert_str(command_cursor, &text);
                    command_cursor += text.len();
                }
                Key::Special { name, modifiers }
                    if completion_literal || completion_code == wildchar =>
                {
                    if let Some(text) = self.ex_handler.as_ref().and_then(|handler| {
                        handler.command_line_special_key(
                            -(i32::from(name[0]) + 256 * i32::from(name[1])),
                            modifiers,
                        )
                    }) {
                        command.replace_range(command_cursor..command_cursor, &text);
                        echo_redraw_start = command_cursor;
                        command_cursor += text.len();
                        echo_redraw = true;
                    }
                }
                Key::Native(value) => {
                    let text = rv_core::ByteText::from(value);
                    echo_rewrite = Some(command_cursor);
                    command.insert_text(command_cursor, &text);
                    command_cursor += text.len();
                }
                Key::Char(c)
                    if !c.is_ascii_control()
                        || literal_tab
                        || completion_literal
                        || c == '\0'
                        || register_key =>
                {
                    let c = if c == '\0' { '\n' } else { c };
                    if command.has_raw_bytes() || completion_input_overlay {
                        echo_rewrite = Some(command_cursor);
                    } else if command_cursor == command.len() {
                        echo_append = Some(command_cursor);
                    } else {
                        echo_redraw = true;
                        echo_redraw_start = command_cursor;
                    }
                    command.insert(command_cursor, c);
                    command_cursor += c.len_utf8();
                }
                _ => {}
            }
        } else {
            if key == Key::Escape
                && matches!(self.mode, Mode::Visual { .. })
                && self.parser.mapping_allowed()
            {
                self.leave_visual();
                return Vec::new();
            }
            if quickfix_enter {
                return self.quickfix_window_enter();
            }
            if self.mode == Mode::Normal
                && self.parser.is_idle()
                && key == Key::from_terminal_code(*b"k2", 0)
                && self.ex_handler.is_some()
            {
                return self.execute_ex("palette");
            }
            if self.mode == Mode::Normal
                && self.parser.is_idle()
                && key == Key::from_terminal_code(*b"k3", 0)
            {
                return self.toggle_file_tree();
            }
            // Wait for a decoded arrow only when another pane is visible.
            // A count (including 1) still requests an immediate decrement.
            if key == Key::Char('\x18')
                && self.mode == Mode::Normal
                && self.parser.is_idle()
                && self.ctrl_o_restart.is_none()
                && self
                    .current_input
                    .is_some_and(|input| input.source == KeySource::Typed)
                && (self.file_tree_width() > 0 || !matches!(self.layout(), crate::Layout::Leaf(_)))
            {
                self.next_timer = self.next_timer.checked_add(1).expect("timer ID overflow");
                let id = crate::TimerId(self.next_timer);
                self.pending_ctrl_x = Some(id);
                return vec![Effect::SetTimer {
                    id,
                    after: self.timeoutlen,
                }];
            }
            let normal_ex_redraw = key == Key::Char('Q')
                && self.mode == Mode::Normal
                && self.parser.mapping_allowed()
                && !self.parser.operator_pending()
                && self.input.normal_end_next()
                && self
                    .current_input
                    .is_some_and(|input| self.normal_history_input(input));
            let parsed = if matches!(self.mode, Mode::Visual { .. }) {
                self.parser.push_visual(key)
            } else {
                self.parser.push(key)
            };
            let Parse::Done(command) = parsed else {
                if parsed == Parse::Invalid {
                    if normal_ex_redraw {
                        // Nativeの末尾QはEx modeから直ちに戻り、CLEARで一覧を消す。
                        self.clear_history_output();
                    }
                    if key != Key::Escape {
                        self.flush_generated_input();
                    }
                    self.check_pcmark();
                }
                return Vec::new();
            };
            self.ctrl_o_command_done |= self.ctrl_o_restart.is_some();
            let effects = self.execute_normal_command(command);
            if self.ctrl_o_restart.is_some() {
                self.resume_insert_after_ctrl_o();
            }
            return effects;
        }
        if cursor_changed && self.command_line.is_some() {
            self.command_line_cursor = Some(command_cursor);
        }
        if let Some(start) = echo_append {
            self.append_command_line_echo(start);
        }
        if let Some(start) = echo_rewrite {
            self.rewrite_raw_command_line_echo(start);
        }
        if echo_redraw {
            self.redraw_command_line_echo_from(echo_redraw_start);
        }
        self.sync_command_line_cursor();
        Vec::new()
    }
    /// The per-key state every command-line key resets before it acts;
    /// `history_key` is `None` for a key that leaves the text unchanged.
    fn begin_command_line_key(&mut self, history_key: Option<Key>) {
        self.command_line_wild_escape = false;
        self.prepare_command_line_echo();
        if let Some(key) = history_key
            && self.command_line.is_some()
            && !self.command_line_literal
        {
            self.command_history.edit(key);
        }
    }
    pub(super) fn start_ex_prompt(&mut self, range: &str) {
        self.search_input = None;
        self.command_line_cursor = None;
        self.command_line = Some(range.into());
        self.begin_command_history();
        self.start_command_line_echo();
        self.command_line_typed = false;
        self.command_line_register = None;
        self.command_line_literal = false;
        self.command_line_literal_number = Default::default();
        self.command_completion = None;
        self.listed_filename_start = None;
    }

    fn clear_retained_text_footer(&mut self) {
        self.clear_message();
        self.command_line_redraw_generation = self.command_line_redraw_generation.wrapping_add(1);
    }

    pub(super) fn execute_normal_command(&mut self, command: Command) -> Vec<Effect> {
        let old_line_count = self.buffer().line_count();
        let footer = (!self.show_mode() && self.text_cursor_message_visible())
            .then(|| self.message.clone())
            .flatten();
        if matches!(
            command,
            Command::EnterInsert { .. }
                | Command::Undo { .. }
                | Command::Redo { .. }
                | Command::Repeat { .. }
        ) && self.reject_unmodifiable()
        {
            self.cancel_change();
            return Vec::new();
        }
        if matches!(command, Command::Put { .. } | Command::PutAndAdvance { .. })
            && self.reject_unmodifiable_put()
        {
            return Vec::new();
        }
        if let Some(effects) = self.defer_normal_readonly(command) {
            return effects;
        }
        self.begin_change(command);
        match command {
            Command::SelectVisualObject { object, count } => {
                self.select_visual_object(object, count.unwrap_or(1))
            }
            Command::EnterVisual { linewise, count } => self.enter_visual(linewise, count),
            Command::OperateVisual {
                op,
                register,
                count,
            } => {
                if op.is_shift() {
                    self.shift_amount = count.unwrap_or(1).max(1);
                }
                self.operate_visual(op, register)
            }
            Command::Increment { subtract, count } => {
                self.increment_number(subtract, count.unwrap_or(1))
            }
            Command::PreviousTab => {
                if let Some(index) = self.previous_tab_index() {
                    self.select_tab(index).expect("existing tab");
                }
            }
            Command::NavigateTabs { forward, count } => {
                // Out-of-range Normal-mode tab numbers leave focus in place.
                let _ = self.navigate_tabs(forward, count.map(|n| n as usize));
            }
            Command::Reselect => self.reselect_previous_visual(),
            Command::InsertAtLastInsert { count } => self.insert_at_last_insert(count),
            Command::VisualOtherEnd => self.visual_other_end(),
            Command::SetMark { name } => {
                self.set_mark(name, self.windows[self.active_window].cursor);
            }
            Command::SwapCase { count } => self.swap_case_chars(count.unwrap_or(1)),
            Command::Join { spaces, .. } if matches!(self.mode, Mode::Visual { .. }) => {
                self.visual_join(spaces)
            }
            Command::Join { spaces, count } => self.join_normal(spaces, count),
            Command::Replace { replacement, .. } if matches!(self.mode, Mode::Visual { .. }) => {
                self.visual_replace(replacement)
            }
            Command::Replace { replacement, count } => {
                self.replace_char(replacement, count.unwrap_or(1))
            }
            Command::Record => self.toggle_recording(),
            Command::ExecuteRegister { register, count } => {
                return self.execute_register(register, count.unwrap_or(1));
            }
            Command::NextLine { count } => {
                let before = self.cursor().0;
                self.execute_motion(crate::Motion::Down, count);
                if self.cursor().0 != before {
                    self.execute_motion(crate::Motion::FirstNonBlank, None);
                }
                self.last_motion_kind = crate::MotionKind::Linewise;
            }
            Command::Move { motion, count } => {
                self.last_motion_kind = motion.kind();
                if let crate::Motion::Mark { name, linewise } = motion {
                    let effects = self.jump_to_mark(name, linewise);
                    self.check_pcmark();
                    self.finish_change();
                    return effects;
                }
                self.execute_motion(motion, count);
            }
            Command::WindowToTab { count } => self.move_window_to_tab(count, self.ex_silence()),
            Command::ReorderWindow { action, count } => {
                if let Err(error) = self.reorder_window(action, count) {
                    self.message = Some(error.into());
                }
            }
            Command::FocusWindow { focus, count } => {
                if !self.focus_window(focus, count) {
                    self.flush_generated_input();
                }
            }
            Command::JumpHistory { forward, count } => {
                let effects = self.navigate_jumps(forward, count.unwrap_or(1));
                self.check_pcmark();
                self.finish_change();
                return effects;
            }
            Command::DeleteChar { register, count } => {
                self.delete_char(count.unwrap_or(1), register)
            }
            Command::Operate {
                op,
                target: crate::Target::Line,
                register,
                count,
            } => self.operate_lines(op, count.unwrap_or(1), register),
            Command::Operate {
                op,
                target: crate::Target::Motion(motion),
                register,
                count,
            } => self.operate_motion(op, motion, count, register),
            Command::Operate {
                op,
                target: crate::Target::TextObject(object),
                register,
                count,
            } => self.operate_object(op, object, count.unwrap_or(1), register),
            Command::Operate {
                target: crate::Target::RepeatSubstitute { force },
                ..
            } => return self.start_substitute_operator(command, force),
            Command::Put {
                register, count, ..
            }
            | Command::PutAndAdvance {
                register, count, ..
            } if matches!(self.mode, Mode::Visual { .. }) => self.visual_put(
                register,
                count.unwrap_or(1),
                matches!(command, Command::PutAndAdvance { .. }),
            ),
            Command::Put {
                before,
                register,
                count,
            }
            | Command::PutAndAdvance {
                before,
                register,
                count,
            } => {
                let advance = matches!(command, Command::PutAndAdvance { .. });
                if let Some(clipboard) = register.and_then(crate::Clipboard::from_register) {
                    self.check_pcmark();
                    self.finish_change();
                    return self.read_clipboard(clipboard, before, count.unwrap_or(1), advance);
                }
                self.put(before, count.unwrap_or(1), register, advance);
            }
            Command::EnterInsert { entry, count } => {
                self.enter_insert(entry.key());
                self.insert_count = count.unwrap_or(1);
            }
            Command::Repeat { count } => self.repeat_change(count),
            Command::RepeatSubstitute { count } => {
                let range = match count {
                    Some(1) => ".".to_owned(),
                    Some(count) => format!(".,.+{}", count - 1),
                    None => String::new(),
                };
                self.start_ex_prompt(&range);
                self.command_line_typed = self
                    .current_input
                    .is_some_and(|input| input.source == KeySource::Typed);
                self.prepend_keys(
                    [Key::Char('s'), Key::Enter]
                        .into_iter()
                        .map(|key| QueuedKey {
                            key,
                            source: KeySource::Script,
                            remap: false,
                        })
                        .collect(),
                );
            }
            Command::RepeatSubstituteAll => return self.execute_ex("%s//~/&"),
            Command::LowercaseVisual { .. } => self.lowercase_visual(),
            Command::Undo { count } => self.undo_changes(false, count.unwrap_or(1), false),
            Command::HalfPageDown { count } => self.half_page_down(count),
            Command::HalfPageUp { count } => self.half_page_up(count),
            Command::ScrollLines { up, count } => self.scroll_lines(up, count),
            Command::ScrollPage { forward, count } => {
                if !self.scroll_page(forward, count) {
                    self.flush_generated_input();
                }
            }
            Command::ScrollCursor { scroll, count } => self.scroll_cursor(scroll, count),
            Command::SearchIdent {
                forward,
                whole,
                op,
                register,
                count,
            } => self.search_ident(forward, whole, op, register, count),
            Command::Redo { count } => self.undo_changes(true, count.unwrap_or(1), false),
            Command::EarlierChange { count } => self.move_history(false, count.unwrap_or(1)),
            Command::LaterChange { count } => self.move_history(true, count.unwrap_or(1)),
            Command::StartSearch {
                forward,
                op,
                register,
                count,
            } => {
                self.search_input = Some(crate::search::SearchInput {
                    forward,
                    op,
                    register,
                    count,
                    origin: self.windows[self.active_window].cursor,
                    ex_line_context: self.windows[self.active_window].ex_line_context,
                    topline: self.windows[self.active_window].topline,
                    top_screen_row: self.windows[self.active_window].top_screen_row,
                    desired_column: self.windows[self.active_window].desired_column,
                    after_completion_acknowledgement: self.continues_completion_acknowledgement()
                        || self
                            .retained_file_report_output
                            .as_ref()
                            .is_some_and(|(_, display)| {
                                matches!(
                                    display,
                                    FileReportDisplay::DirectInput
                                        | FileReportDisplay::ConfirmedSearch
                                )
                            }),
                    preview_started: false,
                    on_scrolled_screen: false,
                    last_preview_end: None,
                });
                self.command_line_cursor = None;
                self.command_line = Some("".into());
                self.begin_command_history();
                self.start_command_line_echo();
                self.command_line_typed = false;
                self.command_line_register = None;
                self.command_line_literal = false;
                self.command_line_literal_number = Default::default();
                self.command_completion = None;
                self.listed_filename_start = None;
            }
            Command::StartEx => {
                let range = if let Some(start) = self.visual_operator_start() {
                    // Vim runs Visual ":" as the OP_COLON operator, which
                    // leaves the cursor on oap->start before the command line
                    // opens, without the Normal-mode column adjustment: a
                    // cursor past the end of a line stays there.
                    self.leave_visual();
                    self.set_cursor(start);
                    "'<,'>"
                } else {
                    ""
                };
                self.start_ex_prompt(range);
            }
        }
        let line_count = self.buffer().line_count();
        let joined_through_last_line =
            matches!(command, Command::Join { .. }) && self.cursor().0 + 1 == line_count;
        if !matches!(command, Command::Put { .. } | Command::PutAndAdvance { .. })
            && !joined_through_last_line
            && old_line_count != line_count
        {
            self.command_line_echo = None;
            if footer.is_some() && self.message == footer {
                self.clear_retained_text_footer();
            }
        }
        if let Some(effect) = self.take_readonly_warning_effect("") {
            return vec![effect];
        }
        self.check_pcmark();
        self.finish_change();
        self.take_history_report_effect("").into_iter().collect()
    }
}
