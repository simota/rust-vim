use std::{
    io,
    os::fd::AsFd,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

static INTERRUPTED: AtomicBool = AtomicBool::new(false);
static WOKEN: AtomicBool = AtomicBool::new(false);
extern "C" fn wake(signal: libc::c_int) {
    if signal == libc::SIGINT {
        INTERRUPTED.store(true, Ordering::Relaxed);
    }
    WOKEN.store(true, Ordering::Release);
}

fn disposition(signal: libc::c_int) -> io::Result<libc::sigaction> {
    // SAFETY: sigaction receives initialized actions valid throughout each call.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = wake as *const () as usize;
        libc::sigemptyset(&mut action.sa_mask);
        let mut previous = std::mem::MaybeUninit::uninit();
        if libc::sigaction(signal, &action, previous.as_mut_ptr()) != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(previous.assume_init())
    }
}

struct SignalDisposition(Option<[libc::sigaction; 2]>);
impl SignalDisposition {
    fn install() -> io::Result<Self> {
        INTERRUPTED.store(false, Ordering::Relaxed);
        WOKEN.store(false, Ordering::Relaxed);
        let first = disposition(libc::SIGINT)?;
        match disposition(libc::SIGQUIT) {
            Ok(second) => Ok(Self(Some([first, second]))),
            Err(error) => {
                // SAFETY: first was initialized by a successful sigaction call.
                if unsafe { libc::sigaction(libc::SIGINT, &first, std::ptr::null_mut()) } != 0 {
                    return Err(io::Error::other(format!(
                        "{error}; {}",
                        io::Error::last_os_error()
                    )));
                }
                Err(error)
            }
        }
    }
    fn restore(&mut self) -> io::Result<()> {
        let Some(saved) = self.0.take() else {
            return Ok(());
        };
        let mut errors = Vec::new();
        for (signal, previous) in [libc::SIGINT, libc::SIGQUIT].into_iter().zip(saved) {
            // SAFETY: each saved action was initialized by sigaction.
            if unsafe { libc::sigaction(signal, &previous, std::ptr::null_mut()) } != 0 {
                errors.push(io::Error::last_os_error().to_string());
            }
        }
        if errors.is_empty() {
            Ok(())
        } else {
            Err(io::Error::other(errors.join("; ")))
        }
    }
}
impl Drop for SignalDisposition {
    fn drop(&mut self) {
        if let Err(error) = self.restore() {
            eprintln!("シグナル設定の復元に失敗しました: {error}");
        }
    }
}

/// Mainの入力readerを停止したまま呼び、待機中の通常入力は端末へ残す。
pub(crate) fn wait(fd: impl AsFd, duration: Duration) -> io::Result<bool> {
    wait_until(fd, duration, || false)
}

pub(crate) fn wait_until(
    fd: impl AsFd,
    duration: Duration,
    should_resume: impl Fn() -> bool,
) -> io::Result<bool> {
    use rustix::termios::{LocalModes, OptionalActions, tcgetattr, tcsetattr};
    let before = tcgetattr(&fd)?;
    let mut signals = SignalDisposition::install()?;
    let mut sleeping = before.clone();
    sleeping.local_modes.insert(LocalModes::ISIG);
    tcsetattr(&fd, OptionalActions::Now, &sleeping)?;
    let deadline = Instant::now() + duration;
    // SIGINTはworkerへ届く場合もあるため、mainのsleepが中断されなくても検出する。
    while !WOKEN.load(Ordering::Acquire) && !should_resume() {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        std::thread::sleep(remaining.min(Duration::from_millis(10)));
    }
    let interrupted = INTERRUPTED.load(Ordering::Relaxed);
    let restored_terminal = tcsetattr(&fd, OptionalActions::Now, &before);
    let restored_signals = signals.restore();
    restored_terminal?;
    restored_signals?;
    Ok(interrupted)
}
