use super::{ExpansionShell, FilterOutput, prepare_shell_command};
use crate::input::RawRead;
use rv_core::IoError;
use std::{
    collections::VecDeque,
    ffi::OsStr,
    io::{self, Read, Write},
    os::{
        fd::{AsRawFd, RawFd},
        unix::process::ExitStatusExt,
    },
    path::Path,
    process::Stdio,
    time::{Duration, Instant},
};

pub struct PipeInput<'a> {
    pub read: &'a mut dyn FnMut(Option<Duration>, usize) -> io::Result<RawRead>,
    pub unread: &'a mut dyn FnMut(&[u8]),
}
fn nonblocking(fd: RawFd) -> io::Result<()> {
    // SAFETY: fd is borrowed from a live owned pipe; fcntl does not retain it.
    let flags = unsafe { libc::fcntl(fd, libc::F_GETFL) };
    if flags < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the existing descriptor flags are preserved except O_NONBLOCK.
    if unsafe { libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK) } < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
fn retain_queued(fd: RawFd, sent: &mut VecDeque<u8>) -> io::Result<()> {
    let mut queued: libc::c_int = 0;
    // SAFETY: fd is a live pipe descriptor and queued is writable for one int.
    if unsafe { libc::ioctl(fd, libc::FIONREAD, &mut queued) } < 0 {
        return Err(io::Error::last_os_error());
    }
    sent.drain(..sent.len().saturating_sub(queued as usize));
    Ok(())
}
pub(super) fn run_pipe_command(
    settings: ExpansionShell<'_>,
    shellquote: &OsStr,
    script: &OsStr,
    input: Option<&[u8]>,
    cwd: &Path,
    config: super::ShellIoConfig<'_>,
    mut terminal: Option<PipeInput<'_>>,
) -> Result<FilterOutput, IoError> {
    let mut command = prepare_shell_command(settings, shellquote, script, cwd)?;
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    let capture = config.mode != rv_engine::ShellIoMode::Write;
    if config.options.silence != rv_engine::ExSilence::Inherit {
        command.stderr(Stdio::null());
    }
    crate::shell::reset_child_signals(&mut command);
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error)
            if matches!(
                error.raw_os_error(),
                Some(
                    libc::ENOENT
                        | libc::EACCES
                        | libc::ENOEXEC
                        | libc::ENOTDIR
                        | libc::EISDIR
                        | libc::ELOOP
                        | libc::ETXTBSY
                        | libc::E2BIG
                        | libc::ENAMETOOLONG
                )
            ) =>
        {
            // Vim's forked shell exits with 122 when execvp fails.
            return Ok(FilterOutput {
                status: std::process::ExitStatus::from_raw(122 << 8),
                output: Vec::new(),
            });
        }
        Err(error) => return Err(IoError(error.to_string())),
    };
    let work = (|| -> io::Result<FilterOutput> {
        let mut stdin = child
            .stdin
            .take()
            .filter(|_| input.is_some() || terminal.is_some());
        let mut stdout = child.stdout.take().expect("stdout pipe");
        if let Some(pipe) = &stdin {
            nonblocking(pipe.as_raw_fd())?;
        }
        nonblocking(stdout.as_raw_fd())?;
        let mut offset = 0;
        let mut typed = VecDeque::new();
        let mut sent = VecDeque::new();
        let mut typed_write_after = Instant::now();
        let mut output = Vec::new();
        let mut status = None;
        let mut quiet = Instant::now();
        let mut out = io::stdout();
        loop {
            if input.is_some_and(|body| offset == body.len()) {
                stdin.take();
            }
            let mut fds = [
                libc::pollfd {
                    fd: stdout.as_raw_fd(),
                    events: libc::POLLIN,
                    revents: 0,
                },
                libc::pollfd {
                    fd: stdin.as_ref().map_or(-1, AsRawFd::as_raw_fd),
                    events: if input.is_some()
                        || (!typed.is_empty() && Instant::now() >= typed_write_after)
                    {
                        libc::POLLOUT
                    } else {
                        0
                    },
                    revents: 0,
                },
            ];
            // SAFETY: both entries are initialized and their owned pipes stay alive.
            let ready = unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as _, 10) };
            if ready < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            let mut received = false;
            let mut eof = false;
            if fds[0].revents != 0 {
                let mut buffer = [0; 8192];
                loop {
                    match stdout.read(&mut buffer) {
                        Ok(0) => {
                            eof = true;
                            break;
                        }
                        Ok(n) => {
                            received = true;
                            quiet = Instant::now();
                            if capture {
                                output.extend_from_slice(&buffer[..n]);
                            } else {
                                out.write_all(&buffer[..n])?;
                                out.flush()?;
                            }
                        }
                        Err(e) if e.kind() == io::ErrorKind::WouldBlock => break,
                        Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                        Err(e) => return Err(e),
                    }
                }
            }
            let was_exited = status.is_some();
            if status.is_none() {
                status = child.try_wait()?;
            }
            if eof || (was_exited && !received) {
                break;
            }
            if fds[1].revents != 0
                && let Some(pipe) = stdin.as_mut()
            {
                let bytes = if let Some(body) = input {
                    &body[offset..body.len().min(offset + 8192)]
                } else {
                    typed.as_slices().0.get(..1).unwrap_or(&[])
                };
                if !bytes.is_empty() {
                    match pipe.write(bytes) {
                        Ok(n) => {
                            if input.is_some() {
                                offset += n;
                            } else {
                                sent.extend(&bytes[..n]);
                                retain_queued(pipe.as_raw_fd(), &mut sent)?;
                                typed.drain(..n);
                                typed_write_after = Instant::now() + Duration::from_millis(10);
                            }
                        }
                        Err(e)
                            if matches!(
                                e.kind(),
                                io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                            ) => {}
                        Err(e) if e.kind() == io::ErrorKind::BrokenPipe => {
                            retain_queued(pipe.as_raw_fd(), &mut sent)?;
                            for byte in sent.drain(..).rev() {
                                typed.push_front(byte);
                            }
                            stdin.take();
                        }
                        Err(e) => return Err(e),
                    }
                }
            }
            if status.is_none()
                && (input.is_none() || !capture)
                && typed.is_empty()
                && quiet.elapsed() >= Duration::from_millis(50)
                && let Some(terminal) = terminal.as_mut()
            {
                let packet = match (terminal.read)(Some(Duration::ZERO), 100) {
                    Ok(packet) => packet,
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                };
                match packet {
                    RawRead::Bytes(bytes) => {
                        let terminal_eof = bytes == [4];
                        if terminal_eof {
                            stdin.take();
                            sent.clear();
                        }
                        if bytes == [3] {
                            // SAFETY: this matches a terminal interrupt to the foreground group;
                            // the interactive caller protects the editor's signal dispositions.
                            unsafe {
                                libc::kill(0, libc::SIGINT);
                            }
                        }
                        out.write_all(if terminal_eof { b"^D" } else { &bytes })?;
                        out.flush()?;
                        if input.is_none() {
                            typed.extend(bytes);
                        }
                    }
                    RawRead::Timeout | RawRead::Eof => {}
                }
            }
        }
        let status = if let Some(status) = status {
            status
        } else {
            // A child may close stdout before reading stdin to EOF.
            // Only bytes left after the reader exits can be returned safely.
            if let Some(pipe) = stdin.as_ref() {
                let mut fd = libc::pollfd {
                    fd: pipe.as_raw_fd(),
                    events: 0,
                    revents: 0,
                };
                // SAFETY: fd borrows the live stdin pipe for this poll only.
                if unsafe { libc::poll(&mut fd, 1, 0) } < 0 {
                    return Err(io::Error::last_os_error());
                }
                if fd.revents & libc::POLLERR != 0 {
                    retain_queued(pipe.as_raw_fd(), &mut sent)?;
                } else {
                    sent.clear();
                }
            }
            stdin.take();
            child.wait()?
        };
        if let Some(pipe) = stdin.as_ref() {
            retain_queued(pipe.as_raw_fd(), &mut sent)?;
        }
        for byte in sent.into_iter().rev() {
            typed.push_front(byte);
        }
        if let Some(terminal) = terminal.as_mut() {
            (terminal.unread)(&typed.into_iter().collect::<Vec<_>>());
        }
        drop(stdin);
        Ok(FilterOutput { status, output })
    })();
    if work.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    work.map_err(|e| IoError(e.to_string()))
}
