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
