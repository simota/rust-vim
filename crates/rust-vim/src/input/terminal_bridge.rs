use super::*;
use rv_engine::{Event, InputBufferEvent, Key, TerminalCandidate, TerminalInputPiece};
use std::collections::BTreeMap;

#[derive(Default)]
pub(super) struct TerminalBridge {
    pub(super) forwarded: BTreeMap<u64, Forwarded>,
    pub(super) pending: Option<u64>,
    pub(super) events: VecDeque<(Event, usize)>,
    next: u64,
}
pub(super) struct Forwarded {
    raw: Vec<u8>,
    lengths: Vec<usize>,
}
fn raw_keys(bytes: &[u8], pending: bool) -> (Vec<Key>, Vec<usize>, usize) {
    let mut keys = Vec::new();
    let mut lengths = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let tail = &bytes[at..];
        let character = match std::str::from_utf8(tail) {
            Ok(text) => Some(text.chars().next().unwrap()),
            Err(error) if error.valid_up_to() > 0 => Some(
                std::str::from_utf8(&tail[..error.valid_up_to()])
                    .unwrap()
                    .chars()
                    .next()
                    .unwrap(),
            ),
            Err(error) if error.error_len().is_none() && pending => break,
            _ => None,
        };
        let (c, length) = character.map_or((char::from(tail[0]), 1), |c| (c, c.len_utf8()));
        keys.push(match c {
            '\x1b' => Key::Escape,
            '\r' => Key::Enter,
            c => Key::Char(c),
        });
        lengths.push(length);
        at += length;
    }
    (keys, lengths, at)
}
impl InputState {
    fn terminal_id(&mut self) -> u64 {
        self.bridge.next = self
            .bridge
            .next
            .checked_add(1)
            .expect("terminal token overflow");
        self.bridge.next
    }
    fn terminal_piece(&mut self, raw: Vec<u8>, candidate: TerminalCandidate) -> TerminalInputPiece {
        let id = self.terminal_id();
        let (keys, lengths, _) = raw_keys(&raw, false);
        self.bridge.forwarded.insert(id, Forwarded { raw, lengths });
        TerminalInputPiece {
            id,
            raw: keys,
            candidate,
        }
    }
    fn candidate(decoded: &DecodedInput, raw: &[u8]) -> TerminalCandidate {
        let key = crate::app::decoded_key(decoded.clone()).expect("decoded terminal key");
        let (keys, _, _) = raw_keys(raw, false);
        if !matches!(decoded, DecodedInput::RawTermcode { .. }) && keys.as_slice() == [key] {
            TerminalCandidate::Literal
        } else {
            TerminalCandidate::Complete(key)
        }
    }
    fn terminal_pieces(&mut self, minimum: usize) -> (Vec<TerminalInputPiece>, Vec<u8>) {
        let mut pieces = Vec::new();
        let mut bytes = Vec::new();
        while bytes.len() < minimum && !self.ready.is_empty() {
            let raw = self.ready_raw.front().unwrap().clone();
            assert!(!raw.is_empty(), "virtual key inside retained physical span");
            let decoded = self.pop_native().unwrap().0;
            let candidate = Self::candidate(&decoded, &raw);
            bytes.extend_from_slice(&raw);
            pieces.push(self.terminal_piece(raw, candidate));
        }
        if bytes.len() < minimum {
            let pending: Vec<u8> = self.undecoded.iter().copied().collect();
            let (_, _, length) = raw_keys(&pending, true);
            assert!(
                bytes.len() + length >= minimum,
                "retained input lost a raw boundary"
            );
            let raw = pending[..length].to_vec();
            bytes.extend_from_slice(&raw);
            let piece = self.terminal_piece(raw, TerminalCandidate::Pending);
            self.bridge.pending = Some(piece.id);
            pieces.push(piece);
        }
        (pieces, bytes)
    }
    fn raw_stream(&self) -> Vec<u8> {
        self.ready_raw
            .iter()
            .flatten()
            .copied()
            .chain(self.undecoded.iter().copied())
            .collect()
    }
    fn first_raw_byte(&self) -> Option<u8> {
        self.ready_raw
            .iter()
            .find_map(|bytes| bytes.first())
            .or_else(|| self.undecoded.front())
            .copied()
    }
    fn replay_terminal_bytes(&mut self, bytes: Vec<u8>) {
        self.decoder.clear_pending();
        self.ready.clear();
        self.ready_widths.clear();
        self.ready_raw.clear();
        self.undecoded.clear();
        self.push(&bytes);
        self.deadline = None;
        self.escape_preview_timer = None;
        self.escape_preview_visible = false;
        self.timer_dirty = true;
    }
    pub(super) fn borrowed_terminal_width(&self) -> usize {
        self.bridge
            .pending
            .and_then(|id| self.bridge.forwarded.get(&id))
            .map_or(0, |entry| InputDecoder::native_bytes_len(&entry.raw))
    }
    pub fn apply_terminal_events(&mut self, events: &[InputBufferEvent]) {
        let mut counts = BTreeMap::<u64, usize>::new();
        for event in events {
            if let InputBufferEvent::TerminalConsumed { id, count } = event {
                *counts.entry(*id).or_default() += count;
            }
        }
        if counts.is_empty() {
            return;
        }
        let pending = self.bridge.pending;
        let mut stream = self.raw_stream();
        let mut first_partial = None;
        for (id, count) in counts {
            let Some(entry) = self.bridge.forwarded.get_mut(&id) else {
                continue;
            };
            assert!(
                count <= entry.lengths.len(),
                "terminal consumption exceeds its span"
            );
            let length = entry.lengths[..count].iter().sum::<usize>();
            if pending == Some(id) {
                assert!(stream.starts_with(&entry.raw[..length]));
                stream.drain(..length);
            }
            entry.raw.drain(..length);
            entry.lengths.drain(..count);
            if entry.raw.is_empty() {
                self.bridge.forwarded.remove(&id);
                if self.bridge.pending == Some(id) {
                    self.bridge.pending = None;
                }
            } else {
                first_partial = Some(first_partial.map_or(id, |first: u64| first.min(id)));
            }
        }
        if let Some(first) = first_partial {
            let ids: Vec<u64> = self
                .bridge
                .forwarded
                .range(first..)
                .map(|(id, _)| *id)
                .collect();
            let mut bytes = Vec::new();
            let mut retained = 0;
            for id in &ids {
                let entry = self.bridge.forwarded.get(id).unwrap();
                retained += entry.raw.len();
                if pending != Some(*id) {
                    bytes.extend_from_slice(&entry.raw);
                }
            }
            bytes.extend(stream);
            for id in &ids {
                self.bridge.forwarded.remove(id);
            }
            self.bridge.pending = None;
            self.replay_terminal_bytes(bytes);
            let (pieces, bytes) = self.terminal_pieces(retained);
            let extra = &bytes[retained..];
            let width = InputDecoder::native_bytes_len(extra);
            self.bridge.events.push_back((
                Event::ReparseTerminalSpan {
                    ids,
                    raw: raw_keys(extra, false).0,
                    pieces,
                },
                width,
            ));
        } else if pending.is_some() && self.bridge.pending.is_none() {
            self.replay_terminal_bytes(stream);
        }
    }
    pub(crate) fn reclaim_terminal_bytes(&mut self) {
        let mut bytes = Vec::new();
        for (id, entry) in &self.bridge.forwarded {
            if self.bridge.pending != Some(*id) {
                bytes.extend_from_slice(&entry.raw);
            }
        }
        bytes.extend(self.raw_stream());
        self.bridge.forwarded.clear();
        self.bridge.pending = None;
        self.bridge.events.clear();
        self.replay_terminal_bytes(bytes);
    }
    pub(crate) fn buffer_literal_protocol(&mut self, typeahead: &mut VecDeque<u8>) {
        if !(self.literal_terminal_input || self.accepts_terminal_insert_quote)
            || !self.bridge.forwarded.is_empty()
            || !matches!(
                self.first_raw_byte().or_else(|| typeahead.front().copied()),
                Some(27 | 155 | 194)
            )
        {
            return;
        }
        let mut bytes = self.raw_stream();
        let buffered = bytes.len();
        bytes.extend(typeahead.iter().copied());
        if let Some((count, _)) = self.literal_protocol_candidate(&bytes) {
            let extra = count.saturating_sub(buffered);
            if extra > 0 {
                let bytes: Vec<_> = typeahead.drain(..extra).collect();
                self.push(&bytes);
            }
        }
    }
    fn literal_protocol_candidate(&self, bytes: &[u8]) -> Option<(usize, TerminalCandidate)> {
        let (count, code, modifiers) = rv_engine::literal_terminal_sequence(bytes)?;
        if self.literal_terminal_input {
            return Some((count, TerminalCandidate::Literal));
        }
        if self.accepts_terminal_insert_quote
            && matches!(code, 17 | 22)
            && matches!(modifiers, 0 | 2)
        {
            return Some((
                count,
                TerminalCandidate::Complete(Key::received_character(
                    char::from(code as u8),
                    modifiers,
                )),
            ));
        }
        None
    }
    pub fn pop_event(&mut self) -> Option<Event> {
        self.pop_event_native().map(|(event, _)| event)
    }
    pub(crate) fn pop_event_native(&mut self) -> Option<(Event, usize)> {
        if let Some(event) = self.bridge.events.pop_front() {
            return Some(event);
        }
        if self.ready.is_empty() && self.decoder.has_partial_startup_cursor_report() {
            return None;
        }
        if self.raw_literal_terminal_input
            && matches!(self.ready.front(), Some(DecodedInput::KittyKey(_)))
        {
            self.replay_terminal_bytes(self.raw_stream());
        }
        if self.ready_raw.front().is_some_and(Vec::is_empty) {
            let (decoded, width) = self.pop_native().unwrap();
            return crate::app::decoded_event(decoded).map(|event| (event, width));
        }
        if (self.literal_terminal_input || self.accepts_terminal_insert_quote)
            && self.bridge.forwarded.is_empty()
            && matches!(self.first_raw_byte(), Some(27 | 155 | 194))
        {
            let bytes = self.raw_stream();
            if let Some((count, candidate)) = self.literal_protocol_candidate(&bytes) {
                let raw = bytes[..count].to_vec();
                self.replay_terminal_bytes(bytes[count..].to_vec());
                let width = InputDecoder::native_bytes_len(&raw);
                let piece = self.terminal_piece(raw, candidate);
                return Some((
                    Event::TerminalFragment {
                        id: piece.id,
                        raw: piece.raw,
                        candidate: piece.candidate,
                    },
                    width,
                ));
            }
        }
        if let Some(id) = self.bridge.pending {
            let old = self.bridge.forwarded.get(&id).unwrap().raw.len();
            if !self.ready.is_empty() {
                self.bridge.forwarded.remove(&id);
                self.bridge.pending = None;
                let (pieces, bytes) = self.terminal_pieces(old);
                let extra = &bytes[old..];
                return Some((
                    Event::ReparseTerminalSpan {
                        ids: vec![id],
                        raw: raw_keys(extra, false).0,
                        pieces,
                    },
                    InputDecoder::native_bytes_len(extra),
                ));
            }
            let bytes: Vec<u8> = self.undecoded.iter().copied().collect();
            let (_, lengths, length) = raw_keys(&bytes, true);
            if length > old {
                let extra = &bytes[old..length];
                self.bridge.forwarded.insert(
                    id,
                    Forwarded {
                        raw: bytes[..length].to_vec(),
                        lengths,
                    },
                );
                return Some((
                    Event::TerminalFragment {
                        id,
                        raw: raw_keys(extra, false).0,
                        candidate: TerminalCandidate::Pending,
                    },
                    InputDecoder::native_bytes_len(extra),
                ));
            }
            return None;
        }
        if let Some(decoded) = self.ready.front() {
            if !self.bridge.forwarded.is_empty()
                || matches!(decoded, DecodedInput::RawTermcode { .. })
            {
                let raw = self.ready_raw.front().unwrap().clone();
                let decoded = self.pop_native().unwrap().0;
                let candidate = Self::candidate(&decoded, &raw);
                let width = InputDecoder::native_bytes_len(&raw);
                let piece = self.terminal_piece(raw, candidate);
                return Some((
                    Event::TerminalFragment {
                        id: piece.id,
                        raw: piece.raw,
                        candidate: piece.candidate,
                    },
                    width,
                ));
            }
            while let Some((decoded, width)) = self.pop_native() {
                if let Some(event) = crate::app::decoded_event(decoded) {
                    return Some((event, width));
                }
            }
        }
        if self.decoder.needs_timeout() {
            let bytes: Vec<u8> = self.undecoded.iter().copied().collect();
            let (keys, lengths, length) = raw_keys(&bytes, true);
            if length > 0 {
                let id = self.terminal_id();
                let width = InputDecoder::native_bytes_len(&bytes[..length]);
                self.bridge.forwarded.insert(
                    id,
                    Forwarded {
                        raw: bytes[..length].to_vec(),
                        lengths,
                    },
                );
                self.bridge.pending = Some(id);
                return Some((
                    Event::TerminalFragment {
                        id,
                        raw: keys,
                        candidate: TerminalCandidate::Pending,
                    },
                    width,
                ));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;
    fn editor(commands: &[&str]) -> Editor {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        configure_terminal_profile(&mut editor);
        for command in commands {
            editor.execute_ex(command);
        }
        editor.observe_input_buffer();
        editor
    }
    fn pump(input: &mut InputState, editor: &mut Editor, widths: &mut typeahead::Typeahead) {
        for _ in 0..100 {
            input.refresh(editor);
            if let Some(events) = editor.take_input_buffer_events() {
                input.apply_terminal_events(&events);
                widths.observe(events, input.native_pending_len());
            }
            let Some((event, width)) = input.pop_event_native() else {
                return;
            };
            widths.delivered(width);
            editor.handle(event);
        }
        panic!("terminal bridge failed to settle");
    }
    #[test]
    fn startup_cursor_report_does_not_enter_typeahead_as_keys() {
        let mut editor = editor(&[]);
        let mut input = InputState::default();
        input.refresh(&editor);
        input.expect_startup_cursor_reports(true, true);
        for byte in b"\x1b[2;3" {
            input.push(&[*byte]);
            assert_eq!(input.pop_event_native(), None);
        }
        input.push(b"Rlx");
        let (reply, width) = input.pop_event_native().unwrap();
        assert_eq!(width, 6);
        assert_eq!(reply, Event::TerminalCursorPosition { row: 2, column: 3 });
        let redraw_before = editor.screen_redraw_generation();
        editor.handle(reply);
        assert_eq!(editor.ambiwidth(), rv_engine::Ambiwidth::Double);
        assert_ne!(editor.screen_redraw_generation(), redraw_before);
        for key in ['l', 'x'] {
            assert_eq!(input.pop_event(), Some(Event::Key(Key::Char(key))));
        }
        assert!(input.pop_event().is_none());
        assert!(input.bridge.forwarded.is_empty());
    }

    #[test]
    fn noesckeys_insert_escape_does_not_wait_for_startup_cursor_reports() {
        let mut editor = editor(&["set noesckeys"]);
        let mut input = InputState::default();
        let mut widths = typeahead::Typeahead::default();
        input.expect_startup_cursor_reports(true, true);
        input.push(b"iX");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
        assert_eq!(editor.buffer().text(), "Xabcdef");

        input.push(b"\x1b");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.mode(), rv_engine::Mode::Normal);
        assert_eq!(editor.cursor(), (0, 0));
        assert!(input.bridge.forwarded.is_empty());
        assert_eq!(widths.pending(), 0);

        input.push(b"\x1b[2;3R");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.ambiwidth(), rv_engine::Ambiwidth::Double);
        assert_eq!(editor.buffer().text(), "Xabcdef");
    }

    #[test]
    fn noesckeys_insert_partial_csi_does_not_wait_for_startup_cursor_reports() {
        let mut editor = editor(&["set noesckeys"]);
        let mut input = InputState::default();
        let mut widths = typeahead::Typeahead::default();
        input.expect_startup_cursor_reports(true, true);
        input.push(b"iX");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
        assert_eq!(editor.buffer().text(), "Xabcdef");

        input.push(b"\x1b[");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.mode(), rv_engine::Mode::Normal);
        assert_eq!(editor.cursor(), (0, 0));
        assert!(input.bridge.forwarded.is_empty());
        assert_eq!(widths.pending(), 0);

        input.push(b"C");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "Xabcdef");
        input.push(b"\x1b[2;3R");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.ambiwidth(), rv_engine::Ambiwidth::Double);
        assert_eq!(editor.buffer().text(), "Xabcdef");
    }

    #[test]
    fn startup_cursor_report_respects_explicit_ambiwidth() {
        let mut editor = editor(&["set ambiwidth=single"]);
        assert!(!editor.should_probe_ambiwidth());
        let redraw_before = editor.screen_redraw_generation();
        editor.handle(Event::TerminalCursorPosition { row: 2, column: 3 });
        assert_eq!(editor.ambiwidth(), rv_engine::Ambiwidth::Single);
        assert_eq!(editor.screen_redraw_generation(), redraw_before);
    }

    #[test]
    fn early_mapping_consumption_removes_the_decoder_prefix_before_the_next_byte() {
        let mut editor = editor(&["set <Left>=al", "nnoremap a x"]);
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"a");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "bcdef");
        assert!(input.decoder.pending_bytes().is_empty());
        input.push(b"l");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.cursor(), (0, 1));
        assert!(input.bridge.forwarded.is_empty());
        assert_eq!(widths.pending(), 0);
    }
    #[test]
    fn pending_bytes_move_to_typeahead_once_and_complete_without_duplicate_input() {
        let mut editor = editor(&["set <Left>=al", "nnoremap <Left> 2x"]);
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"a");
        let before = widths.limit(input.native_pending_len());
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(input.native_pending_len(), 0);
        assert_eq!(widths.pending(), 1);
        assert_eq!(widths.limit(input.native_pending_len()), before);
        input.push(b"l");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "cdef");
        assert_eq!(widths.pending(), 0);
        let mut reference = typeahead::Typeahead::default();
        reference.consume_key(2);
        assert_eq!(widths.limit(0), reference.limit(0));
    }
    #[test]
    fn partial_consumption_reparses_a_different_terminal_code_before_raw_mapping() {
        let mut editor = editor(&[
            "set <Left>=abcd <Right>=bc",
            "nnoremap a x",
            "nnoremap b x",
            "nnoremap bz x",
            "nnoremap <Right> 2x",
        ]);
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"abc");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "def");
        assert!(input.bridge.forwarded.is_empty());
        assert_eq!(widths.pending(), 0);
    }
    #[test]
    fn mapping_wait_owns_the_deadline_until_the_pending_code_disambiguates() {
        let mut editor = editor(&[
            "set <Left>=al ttimeoutlen=1 timeoutlen=1000",
            "nnoremap a x",
            "nnoremap az x",
            "nnoremap <Left> 2x",
        ]);
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"a");
        pump(&mut input, &mut editor, &mut widths);
        assert!(editor.mapping_is_waiting());
        assert!(input.timer(&mut editor).is_none());
        input.push(b"l");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "cdef");
    }
    #[test]
    fn complete_raw_candidate_partial_consumption_replays_its_suffix() {
        let mut editor = editor(&["set <Left>=al", "nnoremap a x"]);
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"al");
        pump(&mut input, &mut editor, &mut widths);
        assert_eq!(editor.buffer().text(), "bcdef");
        assert_eq!(editor.cursor(), (0, 1));
        assert!(input.bridge.forwarded.is_empty());
        assert_eq!(widths.pending(), 0);
    }
}

#[cfg(test)]
mod virtual_key_tests {
    use super::*;
    #[test]
    fn virtual_ack_key_does_not_join_the_retained_physical_span() {
        let mut editor = Editor::default();
        configure_terminal_profile(&mut editor);
        editor.set_terminal_code(*b"kl", b"al".to_vec());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"a");
        assert!(matches!(
            input.pop_event(),
            Some(Event::TerminalFragment { .. })
        ));
        input.prepend(DecodedInput::Key(rv_tui::KeyEvent::new(
            rv_tui::KeyCode::Enter,
            rv_tui::KeyModifiers::NONE,
        )));
        assert_eq!(input.pop_event(), Some(Event::Key(Key::Enter)));
        assert_eq!(input.bridge.forwarded.len(), 1);
    }
}

#[cfg(test)]
mod acknowledgement_tests {
    use super::*;
    use std::rc::Rc;
    #[test]
    fn acknowledgement_reclaims_suffix_bytes_without_advancing_typeahead_twice() {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        configure_terminal_profile(&mut editor);
        editor.execute_ex("set <Left>=abcd");
        editor.execute_ex("nnoremap a :!true<CR>");
        editor.observe_input_buffer();
        let mut input = InputState::default();
        input.refresh(&editor);
        let mut widths = typeahead::Typeahead::default();
        input.push(b"abc");
        for _ in 0..100 {
            input.refresh(&editor);
            if let Some(events) = editor.take_input_buffer_events() {
                input.apply_terminal_events(&events);
                widths.observe(events, input.native_pending_len());
            }
            let Some((event, width)) = input.pop_event_native() else {
                break;
            };
            widths.delivered(width);
            editor.handle(event);
        }
        assert!(editor.command_is_pending());
        let before = widths.limit(input.native_pending_len());
        let count = editor.reclaim_terminal_input();
        assert_eq!(count, 2);
        widths.reclaim_terminal(count);
        input.reclaim_terminal_bytes();
        assert_eq!(widths.limit(input.native_pending_len()), before);
        assert!(editor.queued_keys().next().is_none());
        assert_eq!(widths.pending(), 0);
        for c in ['b', 'c'] {
            let (decoded, width) = input.pop_native().unwrap();
            assert_eq!(crate::app::decoded_key(decoded), Some(Key::Char(c)));
            assert_eq!(width, 1);
        }
        assert!(input.pop_native().is_none());
    }
}
