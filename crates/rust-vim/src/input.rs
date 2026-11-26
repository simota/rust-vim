//! Raw descriptor reads. The caller owns decoding, queues and terminal modes.
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    time::{Duration, Instant},
};

#[derive(Debug, PartialEq, Eq)]
pub enum RawRead {
    Timeout,
    Eof,
    Bytes(Vec<u8>),
}
pub struct RawInput {
    file: File,
}
impl RawInput {
    pub fn open() -> io::Result<Self> {
        if rustix::termios::tcgetattr(io::stdin()).is_ok() {
            Self::from_fd(io::stdin())
        } else {
            Ok(Self {
                file: std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open("/dev/tty")?,
            })
        }
    }
    pub fn from_fd(fd: impl AsFd) -> io::Result<Self> {
        let owned = rustix::io::fcntl_dupfd_cloexec(fd, 3)?;
        Ok(Self {
            file: File::from(owned),
        })
    }
    pub fn read_packet(&mut self, wait: Option<Duration>, maximum: usize) -> io::Result<RawRead> {
        if maximum == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "read limit must be positive",
            ));
        }
        let timeout = wait.map_or(-1, |duration| {
            i32::try_from(duration.as_nanos().div_ceil(1_000_000)).unwrap_or(i32::MAX)
        });
        let mut pollfd = libc::pollfd {
            fd: self.file.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: pollfd is one initialized entry and the owned file stays open.
        let ready = unsafe { libc::poll(&mut pollfd, 1, timeout) };
        if ready < 0 {
            return Err(io::Error::last_os_error());
        }
        if ready == 0 {
            return Ok(RawRead::Timeout);
        }
        let mut bytes = vec![0; maximum];
        let count = self.file.read(&mut bytes)?;
        if count == 0 {
            return Ok(RawRead::Eof);
        }
        bytes.truncate(count);
        Ok(RawRead::Bytes(bytes))
    }
}
impl AsFd for RawInput {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

mod output_profile;
mod profile;
mod reset_profile;

/// Install the fixed terminal profile before startup configuration is executed.
pub fn configure_terminal_profile(editor: &mut rv_engine::Editor) {
    editor.set_terminal_code_profile(
        profile::XTERM_CODES
            .iter()
            .copied()
            // The mouse prefix is not a complete key. Decoding it also
            // requires consuming the remainder of the mouse report.
            .chain([([251, b'X'], b"\x1b[M".as_slice())]),
        reset_profile::XTERM_RESETS.iter().copied(),
    );
    editor.set_terminal_output_profile(output_profile::XTERM_OUTPUT_CODES.iter().copied());
}
mod terminal_bridge;
pub(crate) mod typeahead;
use rv_engine::{Editor, Effect, Key, TimerId};
use rv_tui::{DecodedInput, InputDecoder};
use std::collections::VecDeque;

/// Decoder state owned by the application loop; timers use Engine's ID space.
pub struct InputState {
    decoder: InputDecoder,
    pub(crate) direct_read: Option<DirectRead>,
    bridge: terminal_bridge::TerminalBridge,
    overrides: Vec<([u8; 2], Vec<u8>)>,
    ready: VecDeque<DecodedInput>,
    ready_widths: VecDeque<usize>,
    ready_raw: VecDeque<Vec<u8>>,
    undecoded: VecDeque<u8>,
    deadline: Option<TimerId>,
    escape_preview_timer: Option<TimerId>,
    escape_preview_visible: bool,
    timer_dirty: bool,
    physical_ctrl_c_interrupts: bool,
    literal_terminal_input: bool,
    raw_literal_terminal_input: bool,
    accepts_terminal_insert_quote: bool,
    timeout: Option<Duration>,
    direct_timeout: Option<Duration>,
    editor_signature: Option<(rv_engine::BufferId, u64)>,
    native_read_signature: Option<(rv_engine::BufferId, u64)>,
}
fn configure_paste(decoder: &mut InputDecoder, overrides: &[([u8; 2], Vec<u8>)]) {
    let code = |name| {
        overrides
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, bytes)| bytes.as_slice())
            .or_else(|| {
                profile::XTERM_CODES
                    .iter()
                    .find(|(key, _)| *key == name)
                    .map(|(_, bytes)| *bytes)
            })
            .unwrap_or_default()
            .split(|&byte| byte == 0)
            .next()
            .unwrap_or_default()
    };
    decoder.configure_bracketed_paste(code(*b"PS"), code(*b"PE"));
}

impl Default for InputState {
    fn default() -> Self {
        let mut decoder = InputDecoder::native_utf8();
        decoder.preserve_raw_termcodes();
        decoder.set_kitty_keyboard(true);
        decoder.enable_focus_reporting();
        configure_paste(&mut decoder, &[]);
        for code in INTERRUPT_CODES {
            decoder
                .bind_fallback(
                    code,
                    rv_tui::KeyEvent::new(
                        rv_tui::KeyCode::Char('\x03'),
                        rv_tui::KeyModifiers::NONE,
                    ),
                )
                .expect("nonempty interrupt code");
        }
        let ready = decoder
            .set_named_codes(profile::XTERM_CODES.iter().copied())
            .into();
        let ready_widths = decoder.take_native_widths().into();
        Self {
            decoder,
            direct_read: None,
            bridge: Default::default(),
            overrides: Vec::new(),
            ready,
            ready_widths,
            ready_raw: VecDeque::new(),
            undecoded: VecDeque::new(),
            deadline: None,
            escape_preview_timer: None,
            escape_preview_visible: false,
            timer_dirty: false,
            physical_ctrl_c_interrupts: true,
            literal_terminal_input: false,
            raw_literal_terminal_input: false,
            accepts_terminal_insert_quote: false,
            timeout: Some(Duration::from_millis(1000)),
            direct_timeout: None,
            editor_signature: None,
            native_read_signature: None,
        }
    }
}
impl InputState {
    pub fn refresh(&mut self, editor: &Editor) {
        self.editor_signature = Some((
            editor
                .window(editor.active_window_id())
                .expect("active window")
                .buffer_id(),
            editor.buffer().version(),
        ));
        self.physical_ctrl_c_interrupts = editor.physical_ctrl_c_interrupts();
        self.literal_terminal_input = editor.literal_terminal_input_pending();
        self.raw_literal_terminal_input = editor.raw_literal_terminal_input_pending();
        self.decoder
            .set_kitty_keyboard(!self.raw_literal_terminal_input);
        self.accepts_terminal_insert_quote = editor.accepts_terminal_insert_quote();
        self.decoder
            .set_escape_cursor_reports_enabled(!editor.insert_treats_escape_as_key());
        if !editor.insert_escape_preview_allowed()
            && (self.escape_preview_timer.is_some() || self.escape_preview_visible)
        {
            self.escape_preview_timer = None;
            self.escape_preview_visible = false;
            self.timer_dirty = true;
        }
        let timeout = editor.terminal_input_timeout();
        self.direct_timeout = matches!(
            editor.option("ttimeout"),
            Some(rv_engine::OptionValue::Bool(true))
        )
        .then_some(timeout)
        .flatten();
        if timeout != self.timeout {
            self.timeout = timeout;
            self.timer_dirty = true;
        }
        let codes = editor
            .terminal_codes()
            .map(|(name, bytes)| (name, bytes.to_vec()))
            .collect::<Vec<_>>();
        if codes == self.overrides {
            return;
        }
        self.overrides = codes;
        configure_paste(&mut self.decoder, &self.overrides);
        let decoded = self.decoder.set_named_codes(
            profile::XTERM_CODES.iter().copied().chain(
                self.overrides
                    .iter()
                    .map(|(name, bytes)| (*name, bytes.as_slice())),
            ),
        );
        self.enqueue(decoded);
        self.timer_dirty = true;
    }
    pub(crate) fn physical_ctrl_c_interrupts(&self) -> bool {
        self.physical_ctrl_c_interrupts
    }
    pub fn expect_startup_cursor_reports(&mut self, width: bool, compatibility: bool) {
        self.decoder
            .expect_startup_cursor_reports(width, compatibility);
    }
    pub fn push(&mut self, bytes: &[u8]) {
        self.undecoded.extend(bytes);
        let decoded = self.decoder.push(bytes);
        self.enqueue(decoded);
        self.timer_dirty = true;
    }
    pub(crate) fn prepend(&mut self, key: DecodedInput) {
        self.ready.push_front(key);
        self.ready_widths.push_front(0);
        self.ready_raw.push_front(Vec::new());
    }
    fn enqueue(&mut self, decoded: Vec<DecodedInput>) {
        let widths = self.decoder.take_native_widths();
        assert_eq!(decoded.len(), widths.len());
        let lengths = self.decoder.take_raw_lengths();
        assert_eq!(decoded.len(), lengths.len());
        for ((decoded, length), width) in decoded.into_iter().zip(lengths).zip(widths) {
            let raw = self.undecoded.drain(..length);
            if let DecodedInput::CursorPositionReport { row, column } = decoded {
                self.bridge.events.push_back((
                    rv_engine::Event::TerminalCursorPosition { row, column },
                    width,
                ));
            } else {
                self.ready_raw.push_back(raw.collect());
                self.ready.push_back(decoded);
                self.ready_widths.push_back(width);
            }
        }
    }
    pub(crate) fn begin_native_read(&mut self) {
        self.native_read_signature = self.editor_signature;
    }
    pub(crate) fn has_ready(&self) -> bool {
        !self.ready.is_empty() || !self.bridge.events.is_empty()
    }
    pub(crate) fn input_timer_is_waiting(&self, id: TimerId) -> bool {
        self.deadline == Some(id)
    }
    pub(crate) fn native_pending_len(&self) -> usize {
        (self.decoder.native_pending_len() + self.ready_widths.iter().sum::<usize>())
            .saturating_sub(self.borrowed_terminal_width())
            + self
                .bridge
                .events
                .iter()
                .map(|(_, width)| width)
                .sum::<usize>()
    }
    pub(crate) fn peek(&self) -> Option<&DecodedInput> {
        self.ready.front()
    }
    pub fn pop(&mut self) -> Option<DecodedInput> {
        self.pop_native().map(|(key, _)| key)
    }
    pub(crate) fn pop_native(&mut self) -> Option<(DecodedInput, usize)> {
        let key = self.ready.pop_front();
        if key.is_some() {
            self.ready_raw.pop_front().expect("decoded raw span");
            self.escape_preview_timer = None;
            self.escape_preview_visible = false;
        }
        key.map(|key| (key, self.ready_widths.pop_front().expect("decoded width")))
    }
    pub(crate) fn begin_direct_read(&mut self) -> Option<usize> {
        if !self.bridge.forwarded.is_empty()
            || !self.bridge.events.is_empty()
            || self.ready_raw.front().is_none_or(|bytes| bytes.len() <= 1)
            || !matches!(self.peek(), Some(DecodedInput::Key(key)) if key.code == rv_tui::KeyCode::Char('\0'))
        {
            return None;
        }
        let (_, width) = self.pop_native().expect("decoded overlong NUL");
        self.direct_read = Some(DirectRead::new(
            self.decoder.direct_read_decoder(),
            self.direct_timeout,
        ));
        Some(width)
    }
    pub fn timer(&mut self, editor: &mut Editor) -> Option<Effect> {
        if !self.bridge.events.is_empty()
            || (!self.bridge.forwarded.is_empty() && editor.mapping_is_waiting())
        {
            self.deadline = None;
            self.escape_preview_timer = None;
            self.timer_dirty = true;
            return None;
        }
        if !self.timer_dirty {
            return None;
        }
        self.deadline = None;
        self.escape_preview_timer = None;
        if self.decoder.waiting_for_escape() && self.has_ready() {
            return None;
        }
        self.timer_dirty = false;
        if !self.decoder.needs_timeout() {
            return None;
        }
        let effect = editor.terminal_input_timer()?;
        let Effect::SetTimer { id, .. } = effect else {
            unreachable!("terminal input timer")
        };
        if self.decoder.waiting_for_escape()
            && editor.insert_escape_preview_allowed()
            // update_screen restores Insert after the short preview when this
            // native typebuf slice has changed text that was not redrawn yet.
            && self.native_read_signature.zip(self.editor_signature)
                .is_none_or(|(read, current)| read == current)
            && !self.escape_preview_visible
        {
            self.escape_preview_timer = Some(id);
            return Some(Effect::SetTimer {
                id,
                after: Duration::from_millis(25),
            });
        }
        self.deadline = Some(id);
        Some(effect)
    }
    pub(crate) fn escape_preview_visible(&self) -> bool {
        self.escape_preview_visible
    }
    pub fn expire(&mut self, id: TimerId) -> bool {
        if self.escape_preview_timer == Some(id) {
            self.escape_preview_timer = None;
            self.escape_preview_visible = true;
            self.timer_dirty = true;
            return true;
        }
        if self.deadline != Some(id) {
            return false;
        }
        self.deadline = None;
        let decoded = self.decoder.expire();
        self.enqueue(decoded);
        self.timer_dirty = true;
        true
    }
    pub(crate) fn needs_timeout(&self) -> bool {
        self.decoder.needs_timeout()
    }
    pub(crate) fn expire_pending(&mut self) {
        self.escape_preview_timer = None;
        self.deadline = None;
        let decoded = self.decoder.expire();
        self.enqueue(decoded);
        self.timer_dirty = true;
    }
    pub fn finish(&mut self) {
        self.escape_preview_timer = None;
        self.escape_preview_visible = false;
        self.deadline = None;
        let decoded = self.decoder.finish();
        self.enqueue(decoded);
        self.timer_dirty = true;
    }
    pub(crate) fn interrupt_packet(&mut self) {
        self.replace_packet(rv_tui::KeyCode::Esc);
    }
    pub(crate) fn typed_interrupt_packet(&mut self) {
        self.replace_packet(rv_tui::KeyCode::Char('\x03'));
    }
    fn replace_packet(&mut self, code: rv_tui::KeyCode) {
        let ids = self.bridge.forwarded.keys().copied().collect::<Vec<_>>();
        self.discard_packet();
        if code == rv_tui::KeyCode::Esc && !ids.is_empty() {
            self.bridge
                .events
                .push_back((rv_engine::Event::DiscardTerminalInput { ids }, 0));
        }
        self.ready
            .push_back(DecodedInput::Key(rv_tui::KeyEvent::new(
                code,
                rv_tui::KeyModifiers::NONE,
            )));
        self.ready_widths.push_back(0);
        self.ready_raw.push_back(Vec::new());
    }
    pub(crate) fn discard_packet(&mut self) {
        self.direct_read = None;
        self.bridge.forwarded.clear();
        self.bridge.pending = None;
        self.bridge.events.clear();
        drop(self.decoder.finish());
        self.ready.clear();
        self.ready_widths.clear();
        self.ready_raw.clear();
        self.undecoded.clear();
        self.escape_preview_timer = None;
        self.escape_preview_visible = false;
        self.deadline = None;
        self.timer_dirty = true;
    }
}

pub(crate) struct DirectRead {
    decoder: InputDecoder,
    pub(crate) key: Option<Key>,
    capacity: usize,
    last_read: Option<Instant>,
    timeout: Option<Duration>,
}

impl DirectRead {
    fn new(decoder: InputDecoder, timeout: Option<Duration>) -> Self {
        Self {
            decoder,
            key: None,
            capacity: 150,
            last_read: None,
            timeout,
        }
    }
    pub(crate) fn read_limit(&mut self) -> usize {
        let used = self.decoder.native_pending_len();
        if (self.capacity - 6 - used) / 3 < 10 {
            self.capacity += 100;
        }
        (self.capacity - 6 - used) / 3
    }
    pub(crate) fn push(&mut self, bytes: &[u8]) {
        self.last_read = Some(Instant::now());
        self.key = self
            .decoder
            .push(bytes)
            .into_iter()
            .find_map(crate::app::decoded_key);
    }
    pub(crate) fn expire(&mut self) {
        if let Some((last, timeout)) = self.last_read.zip(self.timeout)
            && self.decoder.needs_timeout()
            && last.elapsed().as_millis() / 100 >= timeout.as_millis().div_ceil(100)
        {
            self.key = self
                .decoder
                .expire()
                .into_iter()
                .find_map(crate::app::decoded_key);
        }
    }
}

const INTERRUPT_CODES: [&[u8]; 5] = [
    b"\x03",
    b"\x1b[27;5;99~",
    b"\x1b[27;5;67~",
    b"\x1b[99;5u",
    b"\x1b[67;5u",
];
pub(crate) fn contains_interrupt(bytes: &[u8]) -> bool {
    INTERRUPT_CODES
        .iter()
        .any(|sequence| bytes.windows(sequence.len()).any(|part| part == *sequence))
}

#[cfg(test)]
mod interrupt_tests {
    use super::*;
    #[test]
    fn interrupt_discards_decoded_keys_partial_codes_and_the_old_deadline() {
        let mut editor = Editor::default();
        editor.set_terminal_code(*b"zz", b"\x1b[999~".to_vec());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"jk\x1b[99");
        let Some(Effect::SetTimer { id, .. }) = input.timer(&mut editor) else {
            panic!("pending code")
        };
        input.interrupt_packet();
        assert_eq!(
            input.pop(),
            Some(DecodedInput::Key(rv_tui::KeyEvent::new(
                rv_tui::KeyCode::Esc,
                rv_tui::KeyModifiers::NONE
            )))
        );
        assert_eq!(input.pop(), None);
        assert!(!input.expire(id));
        assert!(!input.needs_timeout());
        assert!(input.timer(&mut editor).is_none());
        input.push(b"\x1b[999~");
        assert_eq!(
            input.pop(),
            Some(DecodedInput::RawTermcode {
                bytes: b"\x1b[999~".to_vec(),
                decoded: Box::new(DecodedInput::Termcode {
                    name: *b"zz",
                    modifiers: rv_tui::KeyModifiers::NONE
                })
            })
        );
    }
}

#[cfg(test)]
mod escape_preview_tests {
    use super::*;
    #[test]
    fn insert_escape_first_waits_only_for_the_native_display_preview() {
        let mut editor = Editor::with_text("abc".into());
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char('a')));
        let mut input = InputState::default();
        input.push(b"\x1b");
        let Some(Effect::SetTimer { id, after }) = input.timer(&mut editor) else {
            panic!("escape wait");
        };
        assert_eq!(after, Duration::from_millis(25));
        assert_eq!(input.pop(), None);
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
        assert!(input.expire(id));
        assert!(input.escape_preview_visible());
        assert_eq!(input.pop(), None);
        let Some(Effect::SetTimer { id: full, after }) = input.timer(&mut editor) else {
            panic!("full decoder timeout after display preview");
        };
        assert_eq!(after, Duration::from_millis(1000));
        assert!(!input.expire(id));
        input.push(b"OD");
        assert!(input.escape_preview_visible());
        assert!(
            matches!(input.pop(), Some(DecodedInput::RawTermcode { decoded, .. }) if matches!(*decoded, DecodedInput::Termcode {
                name: [b'k', b'l'],
                ..
            }))
        );
        assert!(!input.escape_preview_visible());
        input.timer(&mut editor);
        assert!(!input.expire(full));
        assert_eq!(editor.cursor(), (0, 1));
        assert_eq!(editor.buffer().text(), "abc");
    }
    #[test]
    fn normal_escape_and_insert_without_timeouts_do_not_preview() {
        let mut editor = Editor::default();
        let mut input = InputState::default();
        input.push(b"\x1b");
        let Some(Effect::SetTimer { id, after }) = input.timer(&mut editor) else {
            panic!("normal timeout")
        };
        assert_eq!(after, Duration::from_millis(1000));
        assert!(input.expire(id));
        assert!(!input.escape_preview_visible());
        assert!(input.pop().is_some());
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char('i')));
        editor
            .set_option("timeout", rv_engine::OptionValue::Bool(false))
            .unwrap();
        editor
            .set_option("ttimeout", rv_engine::OptionValue::Bool(false))
            .unwrap();
        input.refresh(&editor);
        input.push(b"\x1b");
        assert!(input.timer(&mut editor).is_none());
        assert_eq!(input.pop(), None);
        assert!(!input.escape_preview_visible());
    }
}

#[cfg(test)]
mod escape_preview_cancellation_tests {
    use super::*;
    #[test]
    fn continuation_before_preview_invalidates_the_short_timer() {
        let mut editor = Editor::with_text("abc".into());
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char('i')));
        let mut input = InputState::default();
        input.push(b"\x1b");
        let Some(Effect::SetTimer { id: short, .. }) = input.timer(&mut editor) else {
            panic!("preview timer")
        };
        input.push(b"O");
        let Some(Effect::SetTimer { id: partial, after }) = input.timer(&mut editor) else {
            panic!("partial code timer")
        };
        assert_eq!(after, Duration::from_millis(1000));
        assert!(!input.expire(short));
        assert!(!input.escape_preview_visible());
        input.push(b"D");
        assert!(
            matches!(input.pop(), Some(DecodedInput::RawTermcode { decoded, .. }) if matches!(*decoded, DecodedInput::Termcode {
                name: [b'k', b'l'],
                ..
            }))
        );
        input.timer(&mut editor);
        assert!(!input.expire(partial));
        input.push(b"\x1b");
        let Some(Effect::SetTimer { id, .. }) = input.timer(&mut editor) else {
            panic!("new preview")
        };
        assert!(input.expire(id));
        input.interrupt_packet();
        assert!(!input.escape_preview_visible());
        assert!(!input.expire(id));
        assert!(matches!(input.pop(), Some(DecodedInput::Key(_))));
    }
}

#[cfg(test)]
mod raw_interrupt_protocol_tests {
    use super::*;
    #[test]
    fn modified_ctrl_c_decodes_as_one_key_even_without_an_os_interrupt() {
        for bytes in [
            b"\x03".as_slice(),
            b"\x1b[27;5;99~",
            b"\x1b[27;5;67~",
            b"\x1b[99;5u",
            b"\x1b[67;5u",
        ] {
            for bytewise in [false, true] {
                let mut input = InputState::default();
                if bytewise {
                    for byte in bytes {
                        input.push(&[*byte]);
                    }
                } else {
                    input.push(bytes);
                }
                assert_eq!(
                    input.pop(),
                    Some(DecodedInput::RawTermcode {
                        bytes: bytes.to_vec(),
                        decoded: Box::new(DecodedInput::Key(rv_tui::KeyEvent::new(
                            rv_tui::KeyCode::Char('\x03'),
                            rv_tui::KeyModifiers::NONE
                        )))
                    }),
                    "{bytes:?}/{bytewise}"
                );
                assert_eq!(input.pop(), None);
                assert!(!input.needs_timeout());
            }
        }
    }
}

#[cfg(test)]
mod escape_redraw_tests {
    use super::*;
    #[test]
    fn text_changed_within_one_native_read_keeps_insert_visible_during_escape_wait() {
        let mut editor = Editor::with_text("abc".into());
        editor.set_timeoutlen(Duration::from_secs(6));
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char('i')));
        editor.handle(rv_engine::Event::Key(rv_engine::Key::Char('A')));
        input.refresh(&editor);
        input.push(b"\x1b");
        let Some(Effect::SetTimer { after, .. }) = input.timer(&mut editor) else {
            panic!("escape wait")
        };
        assert_eq!(after, Duration::from_secs(6));
        assert!(!input.escape_preview_visible());
        assert_eq!(editor.buffer().text(), "Aabc");
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
    }
    #[test]
    fn an_escape_read_after_the_edit_still_uses_the_short_display_deadline() {
        let mut editor = Editor::with_text("abc".into());
        for key in ['i', 'A'] {
            editor.handle(rv_engine::Event::Key(rv_engine::Key::Char(key)));
        }
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        input.push(b"\x1b");
        let Some(Effect::SetTimer { after, .. }) = input.timer(&mut editor) else {
            panic!("escape wait")
        };
        assert_eq!(after, Duration::from_millis(25));
        assert_eq!(editor.buffer().text(), "Aabc");
    }
}

#[cfg(test)]
mod same_packet_escape_tests {
    use super::*;
    fn typed(input: &mut InputState, editor: &mut Editor, ch: char) {
        assert_eq!(
            input.pop(),
            Some(DecodedInput::Key(rv_tui::KeyEvent::new(
                rv_tui::KeyCode::Char(ch),
                rv_tui::KeyModifiers::NONE
            )))
        );
        editor.handle(rv_engine::Event::TerminalKey(rv_engine::Key::Char(ch)));
        input.refresh(editor);
    }
    #[test]
    fn a_queued_insert_entry_precedes_the_escape_display_deadline() {
        let mut editor = Editor::with_text("abc".into());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        input.push(b"i\x1b");
        assert!(input.timer(&mut editor).is_none());
        typed(&mut input, &mut editor, 'i');
        let Some(Effect::SetTimer { id, after }) = input.timer(&mut editor) else {
            panic!("preview deadline")
        };
        assert_eq!(after, Duration::from_millis(25));
        assert!(input.expire(id));
        assert!(input.escape_preview_visible());
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
        assert_eq!(editor.buffer().text(), "abc");
    }
    #[test]
    fn text_in_the_same_packet_is_consumed_before_deciding_whether_to_preview() {
        let mut editor = Editor::with_text("abc".into());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        input.push(b"iZ\x1b");
        assert!(input.timer(&mut editor).is_none());
        typed(&mut input, &mut editor, 'i');
        assert!(input.timer(&mut editor).is_none());
        typed(&mut input, &mut editor, 'Z');
        let Some(Effect::SetTimer { id, after }) = input.timer(&mut editor) else {
            panic!("full decoder deadline")
        };
        assert_eq!(after, Duration::from_millis(1000));
        assert!(!input.escape_preview_visible());
        assert_eq!(editor.buffer().text(), "Zabc");
        assert!(input.expire(id));
        assert!(!input.escape_preview_visible());
        assert_eq!(
            input.pop(),
            Some(DecodedInput::Key(rv_tui::KeyEvent::new(
                rv_tui::KeyCode::Esc,
                rv_tui::KeyModifiers::NONE
            )))
        );
    }
    #[test]
    fn queued_normal_motion_keeps_the_full_escape_deadline() {
        let mut editor = Editor::with_text("abc".into());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        input.push(b"l\x1b");
        assert!(input.timer(&mut editor).is_none());
        typed(&mut input, &mut editor, 'l');
        let Some(Effect::SetTimer { id, after }) = input.timer(&mut editor) else {
            panic!("normal deadline")
        };
        assert_eq!(after, Duration::from_millis(1000));
        assert!(input.expire(id));
        assert!(!input.escape_preview_visible());
        assert_eq!(editor.cursor(), (0, 1));
    }
    #[test]
    fn a_complete_delayed_termcode_is_delivered_without_expiring_escape() {
        let mut editor = Editor::with_text("abc".into());
        let mut input = InputState::default();
        input.refresh(&editor);
        input.begin_native_read();
        input.push(b"i\x1b");
        assert!(input.timer(&mut editor).is_none());
        input.push(b"OD");
        typed(&mut input, &mut editor, 'i');
        assert!(input.timer(&mut editor).is_none());
        assert!(
            matches!(input.pop(), Some(DecodedInput::RawTermcode { decoded, .. }) if matches!(*decoded, DecodedInput::Termcode {
                name: [b'k', b'l'],
                ..
            }))
        );
        assert!(input.timer(&mut editor).is_none());
        assert!(!input.escape_preview_visible());
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
    }
}

#[cfg(test)]
mod terminal_profile_tests {
    use super::*;

    #[test]
    fn reset_codes_reach_the_decoder_after_an_explicit_override() {
        let mut editor = Editor::default();
        configure_terminal_profile(&mut editor);
        let mut input = InputState::default();
        for (replacement, packet) in [
            (Some(b"ZZZ".as_slice()), b"ZZZ".as_slice()),
            (None, b"\x1bOA".as_slice()),
        ] {
            if let Some(value) = replacement {
                editor.set_terminal_code(*b"ku", value.to_vec());
            } else {
                editor.reset_terminal_code(*b"ku").unwrap();
            }
            input.refresh(&editor);
            input.push(packet);
            assert_eq!(
                input.pop(),
                Some(DecodedInput::RawTermcode {
                    bytes: packet.to_vec(),
                    decoded: Box::new(DecodedInput::Termcode {
                        name: *b"ku",
                        modifiers: rv_tui::KeyModifiers::NONE,
                    })
                })
            );
            assert_eq!(input.pop(), None);
        }
        assert_eq!(editor.buffer().undo_sequence(), 0);
    }
}

#[cfg(test)]
mod raw_mapping_order_tests {
    use super::*;
    use rv_engine::{Event, Key};
    use std::rc::Rc;

    #[test]
    fn literal_del_mapping_precedes_the_terminal_backspace_binding() {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        configure_terminal_profile(&mut editor);
        editor.execute_ex("nnoremap <BS> x");
        editor.execute_ex("nnoremap <C-?> 2x");
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"\x7f");
        while let Some(decoded) = input.pop() {
            if let Some(event) = crate::app::decoded_event(decoded) {
                editor.handle(event);
            }
            input.refresh(&editor);
        }
        assert_eq!(editor.buffer().text(), "cdef");
        editor.handle(Event::Key(Key::Char('u')));
        assert_eq!(editor.buffer().text(), "abcdef");
    }
}

#[cfg(test)]
mod character_termcode_shape_tests {
    use super::*;
    use std::rc::Rc;
    #[test]
    fn configured_character_preserves_the_received_shift_shape_before_mapping() {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        configure_terminal_profile(&mut editor);
        editor.set_terminal_code([242, 97], b"\x1b[999;*~".to_vec());
        editor.execute_ex("nnoremap <S-a> x");
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"\x1b[999;2~");
        while let Some(decoded) = input.pop() {
            if let Some(event) = crate::app::decoded_event(decoded) {
                editor.handle(event);
            }
            input.refresh(&editor);
        }
        assert_eq!(editor.buffer().text(), "abcdef");
        assert_eq!(editor.mode(), rv_engine::Mode::Insert);
    }
}

#[cfg(test)]
mod partial_raw_mapping_tests {
    use super::*;
    use std::rc::Rc;
    #[test]
    fn short_raw_mapping_runs_before_the_terminal_code_is_complete() {
        let mut editor =
            Editor::with_text("abcdef".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        configure_terminal_profile(&mut editor);
        editor.execute_ex("set <Left>=al");
        editor.execute_ex("nnoremap a x");
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"a");
        while let Some(event) = input.pop_event() {
            editor.handle(event);
        }
        assert_eq!(editor.buffer().text(), "bcdef");
    }
}

#[cfg(test)]
mod physical_raw_span_tests {
    use super::*;
    #[test]
    fn ready_and_unfinished_input_retain_the_actual_physical_bytes() {
        let mut input = InputState::default();
        input.push(&[0xc1, 0xa1, 0xff, 0xc3]);
        assert_eq!(
            input.ready_raw.iter().cloned().collect::<Vec<_>>(),
            vec![vec![0xc1, 0xa1], vec![0xff]]
        );
        assert_eq!(
            input.undecoded.iter().copied().collect::<Vec<_>>(),
            vec![0xc3]
        );
        input.finish();
        assert!(input.undecoded.is_empty());
        assert_eq!(input.ready_raw.back(), Some(&vec![0xc3]));
        assert_eq!(input.ready_raw.len(), input.ready.len());
        while input.pop().is_some() {}
        assert!(input.ready_raw.is_empty());
    }
}

#[cfg(test)]
mod literal_protocol_tests {
    use super::*;
    use rv_engine::{Event, Key};
    use std::rc::Rc;
    fn editor(shift: bool) -> Editor {
        let mut editor = Editor::default().with_ex_handler(Rc::new(rv_ex::Executor));
        for c in [':', '"', 'q'] {
            editor.handle(Event::Key(Key::Char(c)));
        }
        editor.handle(Event::Key(Key::received_character(
            '\x16',
            if shift { 2 } else { 0 },
        )));
        editor.observe_input_buffer();
        editor
    }
    fn drain(input: &mut InputState, editor: &mut Editor) {
        while let Some(event) = input.pop_event() {
            editor.handle(event);
            let events = editor.take_input_buffer_events().unwrap();
            input.apply_terminal_events(&events);
            input.refresh(editor);
        }
    }
    #[test]
    fn complete_protocol_and_remaining_bytes_keep_their_terminal_ownership() {
        let mut editor = editor(false);
        let mut input = InputState::default();
        input.refresh(&editor);
        input.push(b"\x1b[97;5uZ");
        drain(&mut input, &mut editor);
        assert_eq!(editor.command_line_text().unwrap().to_bytes(), b"\"q\x01Z");
        assert!(input.bridge.forwarded.is_empty());
        assert!(input.ready_raw.iter().all(Vec::is_empty));
        assert!(input.undecoded.is_empty());
    }
    #[test]
    fn partial_protocol_is_not_waited_for_and_shift_quote_keeps_it_raw() {
        for shift in [false, true] {
            let mut editor = editor(shift);
            let mut input = InputState::default();
            input.refresh(&editor);
            if !shift {
                input.push(b"\x1b[97;");
                drain(&mut input, &mut editor);
                assert_eq!(
                    editor.command_line_text().unwrap().to_bytes(),
                    b"\"q\x1b[97;"
                );
                input.push(b"5u");
            } else {
                input.push(b"\x1b[97;5u");
            }
            drain(&mut input, &mut editor);
            assert_eq!(
                editor.command_line_text().unwrap().to_bytes(),
                b"\"q\x1b[97;5u"
            );
        }
    }
}

#[cfg(test)]
mod focus_reporting_tests {
    #[test]
    fn a_focus_return_is_delivered_to_the_editor_as_a_typed_event() {
        let mut input = super::InputState::default();
        input.push(b"\x1b[I\x1b[O\x1b[I");
        assert_eq!(input.pop_event(), Some(rv_engine::Event::FocusGained));
        assert_eq!(input.pop_event(), Some(rv_engine::Event::FocusGained));
        assert_eq!(input.pop_event(), None);
    }
}
