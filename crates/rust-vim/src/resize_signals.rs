use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
};

static RESIZED: AtomicBool = AtomicBool::new(false);
static ACTIVE: AtomicBool = AtomicBool::new(false);
extern "C" fn resize(_: libc::c_int) {
    RESIZED.store(true, Ordering::Release);
}
pub(crate) fn active() -> bool {
    ACTIVE.load(Ordering::Acquire)
}
pub(crate) fn pending() -> bool {
    RESIZED.load(Ordering::Acquire)
}
pub(crate) fn take() -> bool {
    RESIZED.swap(false, Ordering::AcqRel)
}
pub(crate) struct ResizeSignals {
    previous: libc::sigaction,
}
impl ResizeSignals {
    pub(crate) fn install() -> io::Result<Self> {
        RESIZED.store(false, Ordering::Release);
        // SAFETY: the initialized actions remain live for sigaction. The
        // handler stores only to a lock-free atomic and does not perform I/O.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = resize as *const () as usize;
            libc::sigemptyset(&mut action.sa_mask);
            let mut previous = std::mem::MaybeUninit::uninit();
            if libc::sigaction(libc::SIGWINCH, &action, previous.as_mut_ptr()) != 0 {
                return Err(io::Error::last_os_error());
            }
            ACTIVE.store(true, Ordering::Release);
            Ok(Self {
                previous: previous.assume_init(),
            })
        }
    }
}
impl Drop for ResizeSignals {
    fn drop(&mut self) {
        // SAFETY: previous was initialized by a successful sigaction call.
        if unsafe { libc::sigaction(libc::SIGWINCH, &self.previous, std::ptr::null_mut()) } != 0 {
            eprintln!(
                "画面サイズ通知の復元に失敗しました: {}",
                io::Error::last_os_error()
            );
        }
        RESIZED.store(false, Ordering::Release);
        ACTIVE.store(false, Ordering::Release);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    extern "C" fn previous(_: libc::c_int) {
        CALLS.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn verify_os_resize() {
        // SAFETY: the caller runs in the existing isolated signal test child.
        // The temporary handler touches only an atomic, and all actions are
        // restored before returning to that child.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = previous as *const () as usize;
            libc::sigemptyset(&mut action.sa_mask);
            let mut original: libc::sigaction = std::mem::zeroed();
            assert_eq!(libc::sigaction(libc::SIGWINCH, &action, &mut original), 0);
            let mut interrupt: libc::sigaction = std::mem::zeroed();
            assert_eq!(
                libc::sigaction(libc::SIGINT, std::ptr::null(), &mut interrupt),
                0
            );
            for _ in 0..2 {
                let guard = ResizeSignals::install().unwrap();
                assert!(active());
                assert!(!take());
                assert_eq!(libc::raise(libc::SIGWINCH), 0);
                assert_eq!(libc::raise(libc::SIGWINCH), 0);
                assert!(take());
                assert!(!take());
                let mut current: libc::sigaction = std::mem::zeroed();
                assert_eq!(
                    libc::sigaction(libc::SIGINT, std::ptr::null(), &mut current),
                    0
                );
                assert_eq!(current.sa_sigaction, interrupt.sa_sigaction);
                drop(guard);
                assert!(!active());
                assert_eq!(libc::raise(libc::SIGWINCH), 0);
            }
            assert_eq!(CALLS.load(Ordering::Relaxed), 2);
            assert_eq!(
                libc::sigaction(libc::SIGWINCH, &original, std::ptr::null_mut()),
                0
            );
        }
    }
}
