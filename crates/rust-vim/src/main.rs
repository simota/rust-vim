use std::{io, sync::mpsc, thread};

use rv_engine::{Editor, Effect, Event, Key};
use rv_tui::{KeyCode, KeyEventKind, KeyModifiers, Terminal, TerminalEvent};
use rv_view::{Frame, Renderer};

type Message = io::Result<Event>;

fn submit(
    effect: Effect,
    sender: &mpsc::Sender<Message>,
    clipboard: &mpsc::Sender<Effect>,
    expansions: &rust_vim::fileio::ExpansionRegistry,
    search: &rust_vim::search::SearchService,
) -> bool {
    match effect {
        Effect::RunFilter {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
            snapshot,
            lines,
            options,
        } => {
            let cwd = std::env::current_dir();
            spawn_worker(sender, move || {
                Ok(Event::FilterDone {
                    request,
                    result: cwd
                        .map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            rust_vim::shell::run_filter_snapshot(
                                rust_vim::fileio::ExpansionShell {
                                    program: &shell,
                                    command_flag: &command_flag,
                                    xquote: &xquote,
                                    xescape: &xescape,
                                },
                                &shellquote,
                                &command,
                                rust_vim::shell::FilterInput {
                                    snapshot: &snapshot,
                                    lines,
                                    options,
                                },
                                &cwd,
                            )
                        }),
                })
            });
        }
        Effect::RunShell {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::ShellDone {
                    request,
                    result: rust_vim::shell::run_captured(
                        &command,
                        &shell,
                        &command_flag,
                        &shellquote,
                        &xquote,
                        &xescape,
                    ),
                })
            });
        }
        Effect::FormatHistoryTimes {
            request,
            now,
            timestamps,
        } => {
            let sender = sender.clone();
            thread::spawn(move || {
                let result = rust_vim::format_history_times(now, &timestamps);
                let _ = sender.send(Ok(Event::HistoryTimesFormatted { request, result }));
            });
        }

        Effect::SearchHighlights(request) => search.submit(request),
        Effect::CancelSearchHighlights => search.cancel(),
        Effect::Quit => return true,
        Effect::ScrollSubstituteConfirmation {
            request,
            snapshot,
            cursor,
            topline,
            top_screen_row,
            cols,
            rows,
            up,
            ambiwidth,
        } => {
            let (topline, top_screen_row) = rv_view::scroll_substitute_confirmation_with_ambiwidth(
                &snapshot,
                cursor,
                (topline, top_screen_row),
                (cols, rows),
                up,
                ambiwidth,
            );
            let _ = sender.send(Ok(Event::SubstituteConfirmationScrolled {
                request,
                topline,
                top_screen_row,
            }));
        }
        Effect::ContinueInput => {
            let _ = sender.send(Ok(Event::ContinueInput));
        }
        effect @ (Effect::ReadClipboard { .. } | Effect::SetClipboard { .. }) => {
            clipboard.send(effect).expect("clipboard worker");
        }
        Effect::RecoverFile {
            request,
            path,
            recovery,
            version,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::FileSaved {
                    request,
                    result: rust_vim::fileio::recover_file(&path, &recovery, version),
                })
            });
        }
        Effect::SaveFile {
            request,
            path,
            snapshot,
            options,
        } => {
            spawn_worker(sender, move || {
                Ok(Event::FileSaved {
                    request,
                    result: rust_vim::fileio::save_file(&path, &snapshot, &options),
                })
            });
        }
        Effect::CancelFilename { request } => expansions.cancel(request),
        Effect::ExpandOption { request, value } => {
            let lease = expansions.begin(request);
            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    let control = lease.control(std::time::Duration::from_secs(10));
                    rust_vim::fileio::expand_option_environment(
                        &value,
                        |name| std::env::var_os(name),
                        rust_vim::fileio::option_user_home,
                        control,
                    )
                });
                Ok(Event::OptionExpanded { request, result })
            });
        }
        Effect::ExpandFilename {
            request,
            pattern,
            shell,
            command_flag,
            shell_xquote,
            shell_xescape,
        } => {
            let lease = expansions.begin(request);
            let cwd = std::env::current_dir();

            spawn_worker(sender, move || {
                let result = lease.and_then(|lease| {
                    cwd.map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            rust_vim::fileio::resolve_ex_filename_pattern_diagnostics(
                                &pattern,
                                &cwd,
                                rust_vim::fileio::ExpansionShell {
                                    program: &shell,
                                    command_flag: &command_flag,
                                    xquote: &shell_xquote,
                                    xescape: &shell_xescape,
                                },
                                |name| std::env::var_os(name),
                                lease.control(std::time::Duration::from_secs(10)),
                            )
                        })
                });
                Ok(match result {
                    Ok(rust_vim::fileio::FilenameExpansion::Resolved(path)) => {
                        Event::FilenameResolved {
                            request,
                            result: Ok(path),
                        }
                    }
                    Ok(rust_vim::fileio::FilenameExpansion::Skipped) => {
                        Event::FilenameExpansionSkipped { request }
                    }
                    Ok(rust_vim::fileio::FilenameExpansion::Warned { path, warning }) => {
                        Event::FilenameExpansionWarned {
                            request,
                            path,
                            warning,
                        }
                    }
                    Err(error) => Event::FilenameResolved {
                        request,
                        result: Err(error),
                    },
                })
            });
        }
        Effect::ModifyFilename {
            request,
            path,
            modifiers,
        } => {
            let cwd = std::env::current_dir();
            let home_directory = std::env::var_os("HOME").map(std::path::PathBuf::from);
            spawn_worker(sender, move || {
                Ok(Event::FilenameResolved {
                    request,
                    result: cwd
                        .map_err(|error| rv_core::IoError(error.to_string()))
                        .and_then(|cwd| {
                            rust_vim::fileio::resolve_filename_modifiers(
                                &path,
                                &modifiers,
                                &cwd,
                                home_directory.as_deref(),
                            )
                        }),
                })
            });
        }
        Effect::ResolveFilename { request, path } => {
            let cwd = std::env::current_dir();
            spawn_worker(sender, move || {
                Ok(Event::FilenameResolved {
                    request,
                    result: cwd
                        .map(|cwd| rust_vim::fileio::absolute_filename(&path, &cwd).into())
                        .map_err(|error| rv_core::IoError(error.to_string())),
                })
            });
        }
        Effect::LoadFile { request, path } => {
            spawn_worker(sender, move || {
                Ok(Event::FileLoaded {
                    request,
                    result: rust_vim::fileio::load_file(&path),
                })
            });
        }
        Effect::SetTimer { id, after } => {
            spawn_worker(sender, move || {
                thread::sleep(after);
                Ok(Event::Timer(id))
            });
        }
    }
    false
}

fn spawn_worker(sender: &mpsc::Sender<Message>, work: impl FnOnce() -> Message + Send + 'static) {
    let sender = sender.clone();
    thread::spawn(move || {
        // 終了済みのエディタには通知先がない。
        let _ = sender.send(work());
    });
}

fn normalize_key(code: KeyCode, modifiers: KeyModifiers) -> Option<Key> {
    let alt = modifiers.contains(KeyModifiers::ALT);
    let key = match code {
        KeyCode::Esc => Key::Escape,
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Tab => Key::Char('\t'),
        KeyCode::Char(c)
            if modifiers.contains(KeyModifiers::CONTROL)
                && !modifiers.contains(KeyModifiers::ALT) =>
        {
            let control = match c {
                'a'..='z' | '@'..='_' => (c.to_ascii_uppercase() as u8) & 0x1f,
                // crosstermは端末の0x1c〜0x1fをCtrl-4〜7として通知する。
                '4'..='7' => c as u8 - b'4' + 0x1c,
                ' ' => 0,
                '?' => 0x7f,
                _ => return None,
            };
            match control {
                b'\r' => Key::Enter,
                0x1b => Key::Escape,
                0x7f => Key::Backspace,
                byte => Key::Char(char::from(byte)),
            }
        }
        KeyCode::Char(c)
            if modifiers.contains(KeyModifiers::ALT)
                && !modifiers.contains(KeyModifiers::CONTROL) =>
        {
            Key::Alt(c)
        }
        KeyCode::Char(c) if !modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
            Key::Char(c)
        }
        _ => return None,
    };
    let key = if alt {
        match key {
            Key::Enter => Key::Alt('\r'),
            Key::Backspace => Key::Alt('\u{7f}'),
            Key::Escape => Key::Alt('\u{1b}'),
            Key::Char(c) => Key::Alt(c),
            key => key,
        }
    } else {
        key
    };
    Some(key)
}

fn main() -> io::Result<()> {
    let (config, file) = startup_paths(std::env::args_os().skip(1), std::env::var_os("HOME"))?;
    let entries = match config.as_deref().map(rust_vim::config::read_config) {
        Some(Ok(Some(entries))) => entries,
        Some(Err(error)) => vec![rust_vim::config::ConfigEntry::Diagnostic {
            line: 0,
            message: error.0,
        }],
        _ => Vec::new(),
    };
    let file = file
        .map(|path| {
            std::env::current_dir().map(|cwd| rust_vim::fileio::startup_filename(&path, &cwd))
        })
        .transpose()?;
    let mut startup = rust_vim::config::Startup::new(config.unwrap_or_default(), entries, file);
    let terminal = Terminal::enter()?;
    let input_gate = std::sync::Arc::new(rust_vim::shell::TerminalInputGate::default());
    let reader_gate = input_gate.clone();
    let (sender, receiver) = mpsc::channel::<Message>();
    let clipboard = rust_vim::clipboard::ClipboardService::new(sender.clone());
    let search = rust_vim::search::SearchService::new(sender.clone());
    let input = sender.clone();
    thread::spawn(move || {
        loop {
            let event = match reader_gate.read() {
                Ok(TerminalEvent::Resize(cols, rows)) => Event::Resize { cols, rows },
                Ok(TerminalEvent::Key(key)) if key.kind != KeyEventKind::Release => {
                    let Some(key) = normalize_key(key.code, key.modifiers) else {
                        continue;
                    };
                    Event::TerminalKey(key)
                }
                Ok(_) => continue,
                Err(error) => {
                    let _ = input.send(Err(error));
                    break;
                }
            };
            if input.send(Ok(event)).is_err() {
                break;
            }
        }
    });
    let expansions = rust_vim::fileio::ExpansionRegistry::default();
    let mut editor = Editor::default().with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    editor
        .set_option_default(
            "shell",
            rv_engine::OptionValue::Str(
                std::env::var_os("SHELL").unwrap_or_else(|| "/bin/sh".into()),
            ),
        )
        .expect("shell option");
    let (cols, rows) = rv_tui::size()?;
    editor.handle(Event::Resize { cols, rows });
    editor.set_time(rust_vim::unix_time());
    let submit = |effect| {
        if let Effect::RunShell {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
        } = effect
        {
            let response = rust_vim::shell::run_interactive(
                &terminal,
                &input_gate,
                rust_vim::fileio::ExpansionShell {
                    program: &shell,
                    command_flag: &command_flag,
                    xquote: &xquote,
                    xescape: &xescape,
                },
                &shellquote,
                std::ffi::OsStr::new(&command),
            );
            let (result, next_key) = match response {
                Ok(response) => (response.result, response.next_key),
                Err(error) => (Err(rv_core::IoError(error.to_string())), None),
            };
            let _ = sender.send(Ok(Event::ShellDone { request, result }));
            if let Ok((cols, rows)) = rv_tui::size() {
                let _ = sender.send(Ok(Event::Resize { cols, rows }));
            }
            if let Some(TerminalEvent::Key(key)) = next_key
                && let Some(key) = normalize_key(key.code, key.modifiers)
            {
                let _ = sender.send(Ok(Event::TerminalKey(key)));
            }
            false
        } else if let Effect::RunFilter {
            request,
            command,
            shell,
            command_flag,
            shellquote,
            xquote,
            xescape,
            snapshot,
            lines,
            options,
        } = effect
        {
            let response = rust_vim::shell::run_filter_interactive(
                &terminal,
                &input_gate,
                rust_vim::fileio::ExpansionShell {
                    program: &shell,
                    command_flag: &command_flag,
                    xquote: &xquote,
                    xescape: &xescape,
                },
                &shellquote,
                &command,
                rust_vim::shell::FilterInput {
                    snapshot: &snapshot,
                    lines,
                    options,
                },
            );
            let (result, next_key) = match response {
                Ok(response) => (response.result, response.next_key),
                Err(error) => (Err(rv_core::IoError(error.to_string())), None),
            };
            let _ = sender.send(Ok(Event::FilterDone { request, result }));
            if let Ok((cols, rows)) = rv_tui::size() {
                let _ = sender.send(Ok(Event::Resize { cols, rows }));
            }
            if let Some(TerminalEvent::Key(key)) = next_key
                && let Some(key) = normalize_key(key.code, key.modifiers)
            {
                let _ = sender.send(Ok(Event::TerminalKey(key)));
            }
            false
        } else {
            submit(effect, &sender, clipboard.sender(), &expansions, &search)
        }
    };
    for effect in startup.poll(&mut editor) {
        if submit(effect) {
            return Ok(());
        }
    }
    let mut renderer = Renderer::default();
    let mut previous = None;
    let mut frame = Frame::new(cols, rows);
    let mut out = io::stdout();
    renderer.prepare(&mut editor);
    renderer.render(&editor, &mut frame);
    rv_tui::draw(&mut out, previous.as_ref(), &frame)?;
    previous = Some(frame.clone());
    loop {
        let mut event = receiver.recv().map_err(io::Error::other)??;
        let mut handled = 0;
        loop {
            let continuation = event == Event::ContinueInput;
            editor.set_time(rust_vim::unix_time());
            for effect in startup.handle(&mut editor, event) {
                if matches!(effect, Effect::RunShell { .. } | Effect::RunFilter { .. }) {
                    previous = None;
                }
                if submit(effect) {
                    return Ok(());
                }
            }
            handled += 1;
            if continuation || handled == 64 {
                break;
            }
            match receiver.try_recv() {
                Ok(next) => event = next?,
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => return Ok(()),
            }
        }
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        rv_tui::draw(&mut out, previous.as_ref(), &frame)?;
        previous = Some(frame.clone());
    }
}

type StartupPaths = (Option<std::path::PathBuf>, Option<std::path::PathBuf>);

fn startup_paths(
    args: impl IntoIterator<Item = std::ffi::OsString>,
    home: Option<std::ffi::OsString>,
) -> io::Result<StartupPaths> {
    let mut config =
        home.map(|home| std::path::PathBuf::from(home).join(".config/rust-vim/init.vim"));
    let mut file = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--" {
            file = file.or_else(|| args.next().map(Into::into));
            break;
        }
        if arg == "-u" {
            let value = args.next().ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "-uには設定ファイル名が必要です",
                )
            })?;
            config = (value != "NONE").then(|| value.into());
        } else if file.is_none() {
            file = Some(arg.into());
        }
    }
    Ok((config, file))
}

#[cfg(test)]
mod tests {
    #[test]
    fn startup_configuration_path_and_disable_are_explicit() {
        let parse = |args: &[&str], home: Option<&str>| {
            super::startup_paths(
                args.iter().map(std::ffi::OsString::from),
                home.map(Into::into),
            )
        };
        assert_eq!(
            parse(&["input"], Some("/home/example")).unwrap(),
            (
                Some("/home/example/.config/rust-vim/init.vim".into()),
                Some("input".into())
            )
        );
        assert_eq!(
            parse(&["-u", "NONE", "input"], Some("/home/example")).unwrap(),
            (None, Some("input".into()))
        );
        assert_eq!(
            parse(&["-u", "init.vim", "--", "-u"], None).unwrap(),
            (Some("init.vim".into()), Some("-u".into()))
        );
        assert!(parse(&["-u"], None).is_err());
        assert_eq!(parse(&[], None).unwrap(), (None, None));
    }
    fn submit(effect: Effect, sender: &mpsc::Sender<Message>) -> bool {
        let (clipboard, _) = mpsc::channel();
        super::submit(
            effect,
            sender,
            &clipboard,
            &rust_vim::fileio::ExpansionRegistry::default(),
            &rust_vim::search::SearchService::new(sender.clone()),
        )
    }
    use super::*;
    use rv_engine::TimerId;
    use std::time::Duration;

    #[test]
    fn raw_terminal_control_keys_reach_mapping_resolution() {
        for (c, expected) in [
            ('a', 1),
            ('x', 24),
            ('z', 26),
            ('4', 28),
            ('5', 29),
            ('6', 30),
            ('7', 31),
            (' ', 0),
        ] {
            assert_eq!(
                normalize_key(KeyCode::Char(c), KeyModifiers::CONTROL),
                Some(Key::Char(char::from(expected))),
                "{c:?}"
            );
        }
        for (c, expected) in [
            ('m', Key::Enter),
            ('[', Key::Escape),
            ('?', Key::Backspace),
            ('h', Key::Char('\x08')),
            ('j', Key::Char('\n')),
        ] {
            assert_eq!(
                normalize_key(KeyCode::Char(c), KeyModifiers::CONTROL),
                Some(expected),
                "{c:?}"
            );
        }
        assert_eq!(
            normalize_key(KeyCode::Char('8'), KeyModifiers::CONTROL),
            None
        );
    }

    #[test]
    fn search_effect_is_dispatched_to_the_owned_worker() {
        let (sender, receiver) = mpsc::channel();
        let (clipboard, _) = mpsc::channel();
        let expansions = rust_vim::fileio::ExpansionRegistry::default();
        let search = rust_vim::search::SearchService::new(sender.clone());
        let mut editor = Editor::with_text("foo".into());
        editor
            .set_option("hls", rv_engine::OptionValue::Bool(true))
            .unwrap();
        editor.set_search_pattern("foo".into());
        for effect in editor.handle(Event::Resize { cols: 80, rows: 24 }) {
            assert!(!super::submit(
                effect,
                &sender,
                &clipboard,
                &expansions,
                &search
            ));
        }
        let result = receiver
            .recv_timeout(Duration::from_secs(5))
            .unwrap()
            .unwrap();
        editor.handle(result);
        assert!(editor.search_highlights().unwrap().contains(0));
        assert!(!super::submit(
            Effect::CancelSearchHighlights,
            &sender,
            &clipboard,
            &expansions,
            &search
        ));
    }

    #[test]
    fn modifier_worker_returns_relative_value_and_absolute_identity() {
        let (sender, receiver) = mpsc::channel();
        let cwd = std::env::current_dir().unwrap();
        assert!(!submit(
            Effect::ModifyFilename {
                request: rv_engine::RequestId(20),
                path: "worker-relative".into(),
                modifiers: ":p:.".into()
            },
            &sender
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::FilenameResolved {
                request: rv_engine::RequestId(20),
                result: Ok(rv_engine::ResolvedFilename {
                    value: "worker-relative".into(),
                    absolute: cwd.join("worker-relative")
                })
            }
        );
    }

    #[test]
    fn filename_worker_returns_the_matching_request_and_absolute_path() {
        let (sender, receiver) = mpsc::channel();
        let cwd = std::env::current_dir().unwrap();
        let path = std::path::PathBuf::from("worker-name|literal");
        assert!(!submit(
            Effect::ResolveFilename {
                request: rv_engine::RequestId(19),
                path: path.clone()
            },
            &sender
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::FilenameResolved {
                request: rv_engine::RequestId(19),
                result: Ok(cwd.join(path).into())
            }
        );
    }

    #[test]
    fn file_worker_returns_a_load_event() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("input");
        std::fs::write(&path, b"worker\n").unwrap();
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(
            Effect::LoadFile {
                request: rv_engine::RequestId(7),
                path
            },
            &sender
        ));
        let Event::FileLoaded { request, result } = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap()
        else {
            panic!("file event");
        };
        assert_eq!(request, rv_engine::RequestId(7));
        assert_eq!(result.unwrap().text, "worker".into());
    }

    #[test]
    fn worker_and_typed_events_share_the_same_queue() {
        let (sender, receiver) = mpsc::channel();
        sender.send(Ok(Event::Key(Key::Escape))).unwrap();
        spawn_worker(&sender, || Ok(Event::Resize { cols: 10, rows: 5 }));
        assert_eq!(receiver.recv().unwrap().unwrap(), Event::Key(Key::Escape));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::Resize { cols: 10, rows: 5 }
        );
    }

    #[test]
    fn clipboard_requests_keep_their_values_and_order_on_the_worker_channel() {
        let (sender, _) = mpsc::channel();
        let (clipboard, requests) = mpsc::channel();
        let read = Effect::ReadClipboard {
            request: rv_engine::RequestId(91),
            clipboard: rv_engine::Clipboard::Clipboard,
        };
        let write = Effect::SetClipboard {
            request: rv_engine::RequestId(92),
            clipboard: rv_engine::Clipboard::Primary,
            value: rv_engine::Register {
                text: "synthetic".into(),
                kind: rv_engine::RegisterKind::Charwise,
            },
        };
        assert!(!super::submit(
            read.clone(),
            &sender,
            &clipboard,
            &rust_vim::fileio::ExpansionRegistry::default(),
            &rust_vim::search::SearchService::new(sender.clone())
        ));
        assert!(!super::submit(
            write.clone(),
            &sender,
            &clipboard,
            &rust_vim::fileio::ExpansionRegistry::default(),
            &rust_vim::search::SearchService::new(sender.clone())
        ));
        assert_eq!(requests.recv().unwrap(), read);
        assert_eq!(requests.recv().unwrap(), write);
    }

    #[test]
    fn cancellation_effect_interrupts_the_registered_expansion_worker() {
        let temp = tempfile::tempdir().unwrap();
        let started = temp.path().join("started");
        let finished = temp.path().join("finished");
        let pattern = format!(
            "`touch {}; sleep 3; touch {}; printf candidate`",
            started.display(),
            finished.display()
        );
        let (sender, receiver) = mpsc::channel();
        let (clipboard, _) = mpsc::channel();
        let expansions = rust_vim::fileio::ExpansionRegistry::default();
        let request = rv_engine::RequestId(101);
        assert!(!super::submit(
            Effect::ExpandFilename {
                shell: "/bin/sh".into(),
                command_flag: "-c".into(),
                shell_xquote: "".into(),
                shell_xescape: "".into(),
                request,
                pattern: pattern.into()
            },
            &sender,
            &clipboard,
            &expansions,
            &rust_vim::search::SearchService::new(sender.clone())
        ));
        let before = std::time::Instant::now();
        while !started.exists() {
            assert!(before.elapsed() < Duration::from_secs(2));
            thread::sleep(Duration::from_millis(5));
        }
        assert!(!super::submit(
            Effect::CancelFilename { request },
            &sender,
            &clipboard,
            &expansions,
            &rust_vim::search::SearchService::new(sender.clone())
        ));
        let event = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap();
        assert!(
            matches!(event, Event::FilenameResolved { request: id, result: Err(_) } if id == request)
        );
        assert!(!finished.exists());
    }

    #[test]
    fn input_continuations_use_the_event_channel() {
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(Effect::ContinueInput, &sender));
        assert_eq!(receiver.try_recv().unwrap().unwrap(), Event::ContinueInput);
    }

    #[test]
    fn timer_completion_uses_the_event_channel() {
        let (sender, receiver) = mpsc::channel();
        assert!(!submit(
            Effect::SetTimer {
                id: TimerId(42),
                after: Duration::from_millis(1)
            },
            &sender
        ));
        assert_eq!(
            receiver
                .recv_timeout(Duration::from_secs(2))
                .unwrap()
                .unwrap(),
            Event::Timer(TimerId(42))
        );
        assert!(submit(Effect::Quit, &sender));
    }
}
