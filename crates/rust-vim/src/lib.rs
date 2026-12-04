//! 実行ファイル側のI/O境界。
pub mod app;
pub mod clipboard;
pub mod config;
pub mod fileio;
mod fnv1a;
mod history_time;
pub mod input;
mod journal;
mod message_signals;
mod preparation;
pub mod quickfix;
mod readonly_warning;
mod resize_signals;
pub mod search;
pub mod shell;
mod viminfo;
pub use history_time::format_history_times;

/// 実行ファイル側で取得する、秒単位のUnix wall clock。
pub fn unix_time() -> isize {
    unix_time_of(std::time::SystemTime::now())
}

fn unix_time_of(time: std::time::SystemTime) -> isize {
    let seconds = match time.duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => i128::from(elapsed.as_secs()),
        Err(error) => {
            let elapsed = error.duration();
            -i128::from(elapsed.as_secs()) - i128::from(elapsed.subsec_nanos() != 0)
        }
    };
    seconds.clamp(isize::MIN as i128, isize::MAX as i128) as isize
}

#[cfg(test)]
mod clock_tests {
    use std::time::{Duration, UNIX_EPOCH};
    #[test]
    fn unix_seconds_use_floor_on_both_sides_of_the_epoch() {
        for (time, expected) in [
            (UNIX_EPOCH, 0),
            (UNIX_EPOCH + Duration::from_millis(1500), 1),
            (UNIX_EPOCH - Duration::from_millis(1500), -2),
            (UNIX_EPOCH - Duration::from_millis(1), -1),
            (UNIX_EPOCH - Duration::from_secs(1), -1),
        ] {
            assert_eq!(super::unix_time_of(time), expected);
        }
    }
}

mod startup_terminal;

#[cfg(feature = "syntax")]
mod syntax;

#[cfg(feature = "lsp")]
mod lsp_transport;
