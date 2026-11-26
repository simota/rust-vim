use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn interrupt(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::Release);
}

// The preparation worker borrows terminal input while the interactive guard
// remains installed. It consumes the same coalesced interrupt at its checkpoint.
pub(crate) fn take_interrupt() -> bool {
    INTERRUPTED.swap(false, Ordering::AcqRel)
}

#[derive(Default)]
pub(crate) struct MessageSignals {
    previous: Option<libc::sigaction>,
}
impl MessageSignals {
    pub(crate) fn sync(&mut self, active: bool) -> io::Result<()> {
        if active && self.previous.is_none() {
            INTERRUPTED.store(false, Ordering::Release);
            // SAFETY: both initialized actions remain live for sigaction; the
            // handler only stores to a lock-free atomic and never touches I/O.
            unsafe {
                let mut action: libc::sigaction = std::mem::zeroed();
                action.sa_sigaction = interrupt as *const () as usize;
                libc::sigemptyset(&mut action.sa_mask);
                let mut previous = std::mem::MaybeUninit::uninit();
                if libc::sigaction(libc::SIGINT, &action, previous.as_mut_ptr()) != 0 {
                    return Err(io::Error::last_os_error());
                }
                self.previous = Some(previous.assume_init());
            }
        } else if !active {
            self.restore()?;
        }
        Ok(())
    }
    pub(crate) fn pending(&self) -> bool {
        self.previous.is_some() && INTERRUPTED.load(Ordering::Acquire)
    }
    pub(crate) fn take(&self) -> bool {
        self.previous.is_some() && take_interrupt()
    }
    fn restore(&mut self) -> io::Result<()> {
        if let Some(previous) = self.previous.take() {
            // SAFETY: previous was initialized by a successful sigaction call.
            if unsafe { libc::sigaction(libc::SIGINT, &previous, std::ptr::null_mut()) } != 0 {
                return Err(io::Error::last_os_error());
            }
            INTERRUPTED.store(false, Ordering::Release);
        }
        Ok(())
    }
}
impl Drop for MessageSignals {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("シグナル設定の復元に失敗しました: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs::{File, OpenOptions},
        os::fd::{AsRawFd, FromRawFd, OwnedFd},
        os::unix::{fs::OpenOptionsExt, process::CommandExt},
        sync::atomic::AtomicUsize,
    };
    static PREVIOUS_CALLS: AtomicUsize = AtomicUsize::new(0);
    extern "C" fn previous(_: libc::c_int) {
        PREVIOUS_CALLS.fetch_add(1, Ordering::Relaxed);
    }

    fn test_terminal() -> (File, OwnedFd) {
        let master = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOCTTY)
            .open("/dev/ptmx")
            .unwrap();
        // SAFETY: master is a live PTY master and ioctl opens its unlocked peer.
        let slave = unsafe {
            assert_eq!(libc::unlockpt(master.as_raw_fd()), 0);
            let fd = libc::ioctl(
                master.as_raw_fd(),
                libc::TIOCGPTPEER,
                libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC,
            );
            assert!(fd >= 0, "{}", io::Error::last_os_error());
            OwnedFd::from_raw_fd(fd)
        };
        let (cols, rows) = rv_engine::Editor::default().dimensions();
        rustix::termios::tcsetwinsize(
            &slave,
            rustix::termios::Winsize {
                ws_col: cols,
                ws_row: rows,
                ws_xpixel: 0,
                ws_ypixel: 0,
            },
        )
        .unwrap();
        (master, slave)
    }

    #[test]
    fn more_waits_coalesce_interrupts_and_restore_the_previous_handler() {
        const CHILD: &str = "RV_MORE_SIGNAL_TEST_CHILD";
        if std::env::var_os(CHILD).is_none() {
            // Keep the master open in the parent until the child exits.
            let (_master, slave) = test_terminal();
            let mut child = std::process::Command::new(std::env::current_exe().unwrap());
            child
                .args(["--exact", "message_signals::tests::more_waits_coalesce_interrupts_and_restore_the_previous_handler"])
                .env(CHILD, "1")
                .stdin(std::process::Stdio::from(slave));
            // SAFETY: the callback only creates a session and assigns its private
            // PTY slave, already installed as stdin, as the controlling terminal.
            unsafe {
                child.pre_exec(|| {
                    if libc::setsid() < 0 || libc::ioctl(libc::STDIN_FILENO, libc::TIOCSCTTY, 0) < 0
                    {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
            let output = child.output().unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        // SAFETY: this isolated test process installs a signal-safe counter and
        // sends SIGINT only to its own thread, with no other tests running.
        unsafe {
            let mut original: libc::sigaction = std::mem::zeroed();
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = previous as *const () as usize;
            libc::sigemptyset(&mut action.sa_mask);
            assert_eq!(libc::sigaction(libc::SIGINT, &action, &mut original), 0);
            for _ in 0..2 {
                let mut signals = MessageSignals::default();
                signals.sync(true).unwrap();
                assert!(!signals.pending());
                assert_eq!(libc::raise(libc::SIGINT), 0);
                assert_eq!(libc::raise(libc::SIGINT), 0);
                assert!(signals.pending());
                signals.sync(true).unwrap();
                assert!(signals.take());
                assert!(!signals.take());
                signals.sync(false).unwrap();
                assert!(!signals.pending());
                assert_eq!(libc::raise(libc::SIGINT), 0);
                drop(signals);
            }
            assert_eq!(PREVIOUS_CALLS.load(Ordering::Relaxed), 2);
            {
                let mut signals = MessageSignals::default();
                signals.sync(true).unwrap();
                assert_eq!(libc::raise(libc::SIGINT), 0);
                assert!(signals.pending());
            }
            assert_eq!(libc::raise(libc::SIGINT), 0);
            assert_eq!(PREVIOUS_CALLS.load(Ordering::Relaxed), 3);
            assert_eq!(
                libc::sigaction(libc::SIGINT, &original, std::ptr::null_mut()),
                0
            );
        }
        // Reuse this isolated signal-owning process rather than forking from
        // another parallel fd test: CLOEXEC fds still exist before exec.
        crate::app::raw_packet_queue_tests::verify_os_signal_input();
        crate::app::raw_packet_queue_tests::verify_generated_signal_input();
        crate::app::raw_packet_queue_tests::verify_generated_signal_timer();
        crate::preparation::tests::verify_os_signal_checkpoint();
        crate::resize_signals::tests::verify_os_resize();
        crate::app::raw_packet_queue_tests::verify_startup_signal_wait();
    }
}
