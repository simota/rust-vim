//! Raw descriptor reads. The caller owns decoding, queues and terminal modes.
use std::{
    fs::File,
    io::{self, Read},
    os::fd::{AsFd, AsRawFd, BorrowedFd},
    time::Duration,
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

mod profile;
use rv_engine::{Editor, Effect, TimerId};
use rv_tui::{DecodedInput, InputDecoder};
use std::collections::VecDeque;

/// Decoder state owned by the application loop; timers use Engine's ID space.
pub struct InputState {
    decoder: InputDecoder,
    overrides: Vec<([u8; 2], Vec<u8>)>,
    ready: VecDeque<DecodedInput>,
    deadline: Option<TimerId>,
    timer_dirty: bool,
    timeout: Option<Duration>,
}
impl Default for InputState {
    fn default() -> Self {
        let mut decoder = InputDecoder::native_utf8();
        let ready = decoder
            .set_named_codes(profile::XTERM_CODES.iter().copied())
            .into();
        Self {
            decoder,
            overrides: Vec::new(),
            ready,
            deadline: None,
            timer_dirty: false,
            timeout: Some(Duration::from_millis(1000)),
        }
    }
}
impl InputState {
    pub fn refresh(&mut self, editor: &Editor) {
        let timeout = editor.terminal_input_timeout();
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
        self.ready.extend(
            self.decoder.set_named_codes(
                profile::XTERM_CODES.iter().copied().chain(
                    self.overrides
                        .iter()
                        .map(|(name, bytes)| (*name, bytes.as_slice())),
                ),
            ),
        );
        self.timer_dirty = true;
    }
    pub fn push(&mut self, bytes: &[u8]) {
        self.ready.extend(self.decoder.push(bytes));
        self.timer_dirty = true;
    }
    pub(crate) fn prepend(&mut self, key: DecodedInput) {
        self.ready.push_front(key);
    }
    pub fn pop(&mut self) -> Option<DecodedInput> {
        self.ready.pop_front()
    }
    pub fn timer(&mut self, editor: &mut Editor) -> Option<Effect> {
        if !self.timer_dirty {
            return None;
        }
        self.timer_dirty = false;
        self.deadline = None;
        if !self.decoder.needs_timeout() {
            return None;
        }
        let effect = editor.terminal_input_timer()?;
        let Effect::SetTimer { id, .. } = effect else {
            unreachable!("terminal input timer")
        };
        self.deadline = Some(id);
        Some(effect)
    }
    pub fn expire(&mut self, id: TimerId) -> bool {
        if self.deadline != Some(id) {
            return false;
        }
        self.deadline = None;
        self.ready.extend(self.decoder.expire());
        self.timer_dirty = true;
        true
    }
    pub(crate) fn needs_timeout(&self) -> bool {
        self.decoder.needs_timeout()
    }
    pub(crate) fn expire_pending(&mut self) {
        self.deadline = None;
        self.ready.extend(self.decoder.expire());
        self.timer_dirty = true;
    }
    pub fn finish(&mut self) {
        self.deadline = None;
        self.ready.extend(self.decoder.finish());
        self.timer_dirty = true;
    }
    pub(crate) fn interrupt_packet(&mut self) {
        drop(self.decoder.finish());
        self.ready.clear();
        self.deadline = None;
        self.timer_dirty = true;
        self.ready
            .push_back(DecodedInput::Key(rv_tui::KeyEvent::new(
                rv_tui::KeyCode::Esc,
                rv_tui::KeyModifiers::NONE,
            )));
    }
}

pub(crate) fn contains_interrupt(bytes: &[u8]) -> bool {
    [
        b"\x03".as_slice(),
        b"\x1b[27;5;99~",
        b"\x1b[27;5;67~",
        b"\x1b[99;5u",
        b"\x1b[67;5u",
    ]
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
            Some(DecodedInput::Termcode {
                name: *b"zz",
                modifiers: rv_tui::KeyModifiers::NONE
            })
        );
    }
}
