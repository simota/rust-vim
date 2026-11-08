use rust_vim::input::{RawInput, RawRead};
use std::{
    io,
    os::fd::{AsFd, AsRawFd},
    path::PathBuf,
    process::Command,
    time::Duration,
};
fn expect(input: &mut RawInput, byte: u8) -> io::Result<()> {
    let got = input.read_packet(Some(Duration::from_secs(10)), 1)?;
    if got != RawRead::Bytes(vec![byte]) {
        return Err(io::Error::other(format!("expected {byte}, got {got:?}")));
    }
    Ok(())
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let directory = PathBuf::from(args.next().ok_or("directory")?);
    let script = args.next().ok_or("child")?;
    let mode = args.next().ok_or("mode")?;
    let terminal = rv_tui::Terminal::enter()?;
    let mut input = RawInput::open()?;
    std::fs::write(directory.join("ready"), b"ready")?;
    expect(&mut input, b'P')?;
    let result = terminal.with_cooked_mode(|| {
        let status = Command::new("python3")
            .arg(script)
            .arg(&directory)
            .arg(mode)
            .arg(input.as_fd().as_raw_fd().to_string())
            .status()?;
        if status.success() {
            Ok(())
        } else {
            Err(io::Error::other("child failed"))
        }
    });
    std::fs::write(directory.join("parent-ready"), b"ready")?;
    expect(&mut input, b'Q')?;
    let output = serde_json::json!({"first":80,"second":81,"callback_error":result.is_err()});
    terminal.restore()?;
    std::fs::write(directory.join("parent.json"), serde_json::to_vec(&output)?)?;
    Ok(())
}
