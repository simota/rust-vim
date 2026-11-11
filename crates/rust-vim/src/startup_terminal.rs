use crate::{
    config::Startup,
    input::{RawInput, RawRead},
};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Cell, Frame, Renderer};
use std::io;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

/// The initial question owns its cooked input line before the normal reader starts.
pub(crate) fn poll(
    startup: &mut Startup,
    editor: &mut Editor,
    cols: u16,
    rows: u16,
    sender: &std::sync::mpsc::Sender<io::Result<Event>>,
    receiver: &std::sync::mpsc::Receiver<io::Result<Event>>,
) -> io::Result<Vec<Effect>> {
    poll_with_input(startup, editor, cols, rows, sender, receiver, None)
}

fn poll_with_input(
    startup: &mut Startup,
    editor: &mut Editor,
    cols: u16,
    rows: u16,
    sender: &std::sync::mpsc::Sender<io::Result<Event>>,
    receiver: &std::sync::mpsc::Receiver<io::Result<Event>>,
    mut input: Option<RawInput>,
) -> io::Result<Vec<Effect>> {
    let mut signals = crate::message_signals::MessageSignals::default();
    signals.sync(true)?;
    let mut effects = startup.poll(editor);
    let mut displayed_report = None;
    loop {
        if !editor.substitution_is_waiting() && signals.take() {
            effects.extend(startup.handle(editor, Event::Interrupt));
        }
        let Some(prompt) = editor.startup_substitution_prompt() else {
            if matches!(effects.first(), Some(Effect::ContinueInput)) {
                effects.remove(0);
                effects.extend(startup.handle(editor, Event::ContinueInput));
                continue;
            }
            let load = effects.first().and_then(|effect| match effect {
                Effect::LoadFile { request, path } => {
                    Some((*request, path.clone(), Default::default()))
                }
                Effect::LoadFileConfigured {
                    request,
                    path,
                    options,
                } => Some((*request, path.clone(), options.clone())),
                _ => None,
            });
            let Some((request, path, options)) = load else {
                break;
            };
            effects.remove(0);
            let startup_argument = editor.is_startup_argument_load(request);
            crate::app::spawn_worker(sender, move || {
                Ok(if startup_argument {
                    crate::fileio::load_startup_argument_event(request, &path, options)
                } else {
                    let (result, empty_buffer) =
                        match crate::fileio::load_file_configured_state(&path, options) {
                            Ok((loaded, empty)) => (Ok(loaded), empty),
                            Err(error) => (Err(error), false),
                        };
                    Event::FileLoadedConfigured {
                        request,
                        result,
                        empty_buffer,
                    }
                })
            });
            loop {
                if signals.take() {
                    effects.extend(interrupt_read(
                        startup, editor, request, &signals, &mut input,
                    )?);
                    break;
                }
                match receiver.recv_timeout(std::time::Duration::from_millis(10)) {
                    Ok(event) => {
                        let event = event?;
                        let completed = matches!(
                            &event,
                            Event::FileLoaded { request: received, .. }
                                | Event::FileLoadedConfigured { request: received, .. }
                                | Event::StartupFileReadSkipped { request: received, .. }
                                if *received == request
                        );
                        let interrupted = signals.take();
                        if interrupted {
                            effects.extend(interrupt_read(
                                startup, editor, request, &signals, &mut input,
                            )?);
                        }
                        effects.extend(startup.handle(editor, event));
                        if completed || interrupted {
                            break;
                        }
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                        return Err(io::Error::new(
                            io::ErrorKind::BrokenPipe,
                            "起動ファイル読込ワーカーが終了しました",
                        ));
                    }
                }
            }
            continue;
        };
        let prompt = truncate_question(&prompt, cols, editor.ambiwidth());
        let mut frame = Frame::new(cols, rows);
        Renderer::default().render(editor, &mut frame);
        for col in 0..cols {
            frame.set_cell(col, rows.saturating_sub(1), Cell::new(" ", 1));
        }
        if let Some(report) = startup.take_initial_confirmation_report() {
            displayed_report = Some(report);
        }
        let background = frame.clone();
        let display = format!("{}{prompt}", displayed_report.as_deref().unwrap_or(""));
        let mut col = 0;
        for text in display.graphemes(true) {
            let width = UnicodeWidthStr::width(text) as u16;
            if col + width > cols {
                break;
            }
            frame.set_cell(col, 0, Cell::new(text, width));
            for offset in 1..width {
                frame.set_cell(col + offset, 0, Cell::new("", 0));
            }
            col += width;
        }
        let first_line = editor.presentation_buffer().line_content(0).unwrap();
        let mut content_width = 0;
        for (_, grapheme) in first_line.graphemes() {
            content_width += UnicodeWidthStr::width(grapheme.as_ref());
            if content_width >= usize::from(cols) {
                content_width = usize::from(cols);
                break;
            }
        }
        for column in 0..content_width as u16 {
            frame.set_cell(column, 0, background.cell(column, 0).unwrap().clone());
        }
        frame.set_cursor(Some((
            // Before termcap, Native counts each UTF-8 byte in msg_puts_printf.
            prompt.len().min(usize::from(cols.saturating_sub(1))) as u16,
            rows.saturating_sub(1),
        )));
        rv_tui::draw(&mut io::stdout(), None, &frame)?;
        if input.is_none() {
            input = Some(RawInput::open()?);
        }
        let mut line = Vec::new();
        let mut interrupted = false;
        loop {
            interrupted |= signals.take();
            let packet = match input.as_mut().unwrap().read_packet(None, 1) {
                Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                result => result?,
            };
            match packet {
                RawRead::Bytes(bytes) if bytes == b"\n" || bytes == b"\r" => break,
                RawRead::Bytes(bytes) => line.extend(bytes),
                RawRead::Eof => {
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "起動時の確認入力が終了しました",
                    ));
                }
                RawRead::Timeout => unreachable!("blocking confirmation input"),
            }
        }
        if interrupted || signals.take() {
            let (source, line) = startup.initial_confirmation_location();
            rv_tui::startup_interrupt(&mut io::stdout(), source, line)?;
            let acknowledgement = read_acknowledgement(&mut input)?;
            signals.take();
            effects.extend(resume_after_acknowledgement(
                startup,
                editor,
                acknowledgement,
            ));
            continue;
        }
        for byte in line {
            if !editor.substitution_is_waiting() {
                break;
            }
            let key = if byte == 27 {
                Key::Escape
            } else {
                Key::Char(char::from(byte))
            };
            effects.extend(startup.handle(editor, Event::Key(key)));
        }
    }
    Ok(effects)
}

fn truncate_question(prompt: &str, cols: u16, ambiwidth: rv_engine::Ambiwidth) -> String {
    let room = usize::from(cols.saturating_sub(1));
    if ambiwidth.width(prompt) <= room || room < 3 {
        return prompt.to_owned();
    }
    let room = room - 3;
    let mut used = 0;
    let mut prefix = 0;
    for (byte, glyph) in prompt.grapheme_indices(true) {
        let width = ambiwidth.width(glyph);
        if used + width > room / 2 {
            break;
        }
        used += width;
        prefix = byte + glyph.len();
    }
    let mut suffix = prompt.len();
    for (byte, glyph) in prompt.grapheme_indices(true).rev() {
        let width = ambiwidth.width(glyph);
        if used + width > room {
            break;
        }
        used += width;
        suffix = byte;
    }
    format!("{}...{}", &prompt[..prefix], &prompt[suffix..])
}

fn read_acknowledgement(input: &mut Option<RawInput>) -> io::Result<Vec<u8>> {
    if input.is_none() {
        *input = Some(RawInput::open()?);
    }
    let mut acknowledgement = Vec::new();
    loop {
        match input.as_mut().unwrap().read_packet(None, 1) {
            Ok(RawRead::Bytes(bytes)) if bytes == b"\n" || bytes == b"\r" => {
                return Ok(acknowledgement);
            }
            Ok(RawRead::Bytes(bytes)) => acknowledgement.extend(bytes),
            Ok(RawRead::Eof) => {
                return Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "起動診断の確認入力が終了しました",
                ));
            }
            Ok(RawRead::Timeout) => unreachable!("blocking diagnostic input"),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
}
fn resume_after_acknowledgement(
    startup: &mut Startup,
    editor: &mut Editor,
    mut acknowledgement: Vec<u8>,
) -> Vec<Effect> {
    let mut effects = startup.interrupt_initial_confirmation(editor);
    if !acknowledgement.is_empty() {
        acknowledgement.push(b'\r');
        let mut decoder = crate::input::InputState::default();
        decoder.refresh(editor);
        decoder.push(&acknowledgement);
        decoder.finish();
        while let Some(decoded) = decoder.pop() {
            if let Some(event) = crate::app::decoded_event(decoded) {
                effects.extend(startup.handle(editor, event));
            }
        }
    }
    effects
}
fn interrupt_read(
    startup: &mut Startup,
    editor: &mut Editor,
    request: rv_engine::RequestId,
    signals: &crate::message_signals::MessageSignals,
    input: &mut Option<RawInput>,
) -> io::Result<Vec<Effect>> {
    let location = startup
        .initial_read_location()
        .map(|(source, line)| (source.to_path_buf(), line));
    let name = editor.startup_edit_read_name(request);
    editor.cancel_startup_file_read(request);
    if let (Some((source, line)), Some(name)) = (location, name) {
        rv_tui::startup_read_interrupt(&mut io::stdout(), &name, &source, line)?;
        let acknowledgement = read_acknowledgement(input)?;
        signals.take();
        Ok(resume_after_acknowledgement(
            startup,
            editor,
            acknowledgement,
        ))
    } else {
        Ok(startup.handle(editor, Event::Interrupt))
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn recursive_startup_input_accepts_a_real_sigint() {
        const CHILD: &str = "RV_STARTUP_RECURSION_SIGNAL_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "startup_terminal::tests::recursive_startup_input_accepts_a_real_sigint",
                ])
                .env(CHILD, "1")
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        // Only this isolated test process owns SIGINT and runs the recursive source.
        let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut before) },
            0
        );
        let previous_handler = before.sa_sigaction;
        let interrupter = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                let mut current: libc::sigaction = unsafe { std::mem::zeroed() };
                assert_eq!(
                    unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut current) },
                    0
                );
                if current.sa_sigaction != previous_handler {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    unsafe { libc::_exit(71) };
                }
                std::thread::yield_now();
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
            assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGINT) }, 0);
        });
        let mut editor = rv_engine::Editor::with_text("abc".into())
            .with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        editor.set_register(
            rv_engine::RegisterName::new('a').unwrap(),
            rv_engine::Register {
                text: "@a".into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        );
        let mut startup = crate::config::Startup::new(
            "init.vim".into(),
            crate::config::parse_config(b"normal! @a\nset ic\n"),
            None,
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        super::poll(&mut startup, &mut editor, 80, 24, &sender, &receiver).unwrap();
        interrupter.join().unwrap();
        assert!(startup.is_complete());
        assert_eq!(editor.buffer().text(), "abc");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert_eq!(editor.queued_keys().count(), 0);
        let mut restored: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut restored) },
            0
        );
        assert_eq!(restored.sa_sigaction, previous_handler);
    }
}

#[cfg(test)]
mod io_interrupt_tests {
    #[test]
    fn a_blocked_startup_read_can_be_interrupted_before_its_producer_finishes() {
        run_fifo_case(false);
    }
    #[test]
    fn an_unrelated_response_does_not_end_the_interruptible_read_wait() {
        run_fifo_case(true);
    }
    fn run_fifo_case(unrelated: bool) {
        const CHILD: &str = "RV_STARTUP_FIFO_SIGNAL_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", if unrelated { "startup_terminal::io_interrupt_tests::an_unrelated_response_does_not_end_the_interruptible_read_wait" } else { "startup_terminal::io_interrupt_tests::a_blocked_startup_read_can_be_interrupted_before_its_producer_finishes" }])
                .env(CHILD, "1").output().unwrap();
            assert!(
                output.status.success(),
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        use std::{
            io::{Seek, Write},
            os::unix::fs::OpenOptionsExt,
            sync::{
                Arc,
                atomic::{AtomicBool, Ordering},
            },
        };
        let directory = tempfile::tempdir().unwrap();
        let fifo = directory.path().join("waiting");
        let cpath = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
        // This isolated process owns the signal disposition and its private FIFO.
        assert_eq!(unsafe { libc::mkfifo(cpath.as_ptr(), 0o600) }, 0);
        let mut before: libc::sigaction = unsafe { std::mem::zeroed() };
        assert_eq!(
            unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut before) },
            0
        );
        let previous_handler = before.sa_sigaction;
        let released = Arc::new(AtomicBool::new(false));
        let produced = released.clone();
        let pipe = fifo.clone();
        let producer = std::thread::spawn(move || {
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
            loop {
                let mut disposition: libc::sigaction = unsafe { std::mem::zeroed() };
                assert_eq!(
                    unsafe { libc::sigaction(libc::SIGINT, std::ptr::null(), &mut disposition) },
                    0
                );
                let blocked = std::fs::read_dir(format!("/proc/{}/task", std::process::id()))
                    .unwrap()
                    .filter_map(Result::ok)
                    .any(|entry| {
                        std::fs::read_to_string(entry.path().join("wchan"))
                            .is_ok_and(|state| state.trim() == "wait_for_partner")
                    });
                if disposition.sa_sigaction != previous_handler && blocked {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    unsafe { libc::_exit(73) };
                }
                std::thread::yield_now();
            }
            assert_eq!(unsafe { libc::kill(libc::getpid(), libc::SIGINT) }, 0);
            std::thread::sleep(std::time::Duration::from_millis(200));
            let mut writer = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .custom_flags(libc::O_NONBLOCK)
                .open(pipe)
                .unwrap();
            produced.store(true, Ordering::Release);
            writer.write_all(b"worker tail\n").unwrap();
        });
        let mut editor =
            rv_engine::Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
        let config = format!("edit! {}\nset ic\n", fifo.display());
        let mut startup = crate::config::Startup::new(
            "init.vim".into(),
            crate::config::parse_config(config.as_bytes()),
            None,
        );
        let (sender, receiver) = std::sync::mpsc::channel();
        if unrelated {
            sender
                .send(Ok(rv_engine::Event::FileLoaded {
                    request: rv_engine::RequestId(0),
                    result: Ok(rv_core::Loaded {
                        text: "unrelated".into(),
                        options: rv_core::FileOptions::default(),
                        readonly: false,
                        recovery: None,
                        roundtrip_warning: false,
                        meta: None,
                    }),
                }))
                .unwrap();
        }
        let mut acknowledgement = tempfile::tempfile().unwrap();
        acknowledgement.write_all(b"\n").unwrap();
        acknowledgement.rewind().unwrap();
        let input = crate::input::RawInput::from_fd(&acknowledgement).unwrap();
        super::poll_with_input(
            &mut startup,
            &mut editor,
            80,
            24,
            &sender,
            &receiver,
            Some(input),
        )
        .unwrap();
        assert!(
            !released.load(Ordering::Acquire),
            "startup waited for the producer after SIGINT"
        );
        assert!(startup.is_complete());
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
        assert_eq!(editor.ex_filename('%'), Some(fifo.as_path()));
        producer.join().unwrap();
        let late = receiver
            .recv_timeout(std::time::Duration::from_secs(2))
            .unwrap()
            .unwrap();
        editor.handle(late);
        assert_eq!(editor.buffer().text(), "");
        assert_eq!(
            editor.option("ic"),
            Some(&rv_engine::OptionValue::Bool(false))
        );
    }
}
