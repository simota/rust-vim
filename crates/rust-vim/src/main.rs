use std::{io, sync::mpsc, thread};

use rv_engine::{Editor, Effect, Event, Key};
use rv_tui::{KeyCode, KeyEventKind, KeyModifiers, Terminal, TerminalEvent};
use rv_view::{Frame, Renderer};

type Message = io::Result<Event>;

fn submit(effect: Effect, sender: &mpsc::Sender<Message>) -> bool {
    match effect {
        Effect::Quit => return true,
        // #TODO(agent): DEFERRED M2 Linux clipboard ownership and typed transfer backend.
        Effect::ReadClipboard { request, .. } => {
            spawn_worker(sender, move || {
                Ok(Event::ClipboardRead {
                    request,
                    result: Err(rv_core::IoError(
                        "クリップボードのバックエンドは未実装です".into(),
                    )),
                })
            });
        }
        Effect::SetClipboard { request, .. } => {
            spawn_worker(sender, move || {
                Ok(Event::ClipboardWritten {
                    request,
                    result: Err(rv_core::IoError(
                        "クリップボードのバックエンドは未実装です".into(),
                    )),
                })
            });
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

fn main() -> io::Result<()> {
    let _terminal = Terminal::enter()?;
    let (sender, receiver) = mpsc::channel::<Message>();
    let input = sender.clone();
    thread::spawn(move || {
        loop {
            let event = match rv_tui::read() {
                Ok(TerminalEvent::Resize(cols, rows)) => Event::Resize { cols, rows },
                Ok(TerminalEvent::Key(key)) if key.kind != KeyEventKind::Release => {
                    let alt = key.modifiers.contains(KeyModifiers::ALT);
                    let key = match key.code {
                        KeyCode::Esc => Key::Escape,
                        KeyCode::Enter => Key::Enter,
                        KeyCode::Backspace => Key::Backspace,
                        KeyCode::Tab => Key::Char('\t'),
                        KeyCode::Char(c)
                            if key.modifiers.contains(KeyModifiers::ALT)
                                && !key.modifiers.contains(KeyModifiers::CONTROL) =>
                        {
                            Key::Alt(c)
                        }
                        KeyCode::Char(c)
                            if !key
                                .modifiers
                                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
                        {
                            Key::Char(c)
                        }
                        _ => continue,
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
    let mut editor = Editor::default();
    let (cols, rows) = rv_tui::size()?;
    editor.handle(Event::Resize { cols, rows });
    if let Some(path) = std::env::args_os().nth(1) {
        for effect in editor.open_file(path.into()) {
            submit(effect, &sender);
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
        loop {
            for effect in editor.handle(event) {
                if submit(effect, &sender) {
                    return Ok(());
                }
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

#[cfg(test)]
mod tests {
    use super::*;
    use rv_engine::TimerId;
    use std::time::Duration;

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
        assert_eq!(result.unwrap().text, "worker");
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
    fn unavailable_clipboard_backend_returns_failures_on_the_event_channel() {
        let (sender, receiver) = mpsc::channel();
        let request = rv_engine::RequestId(91);
        assert!(!submit(
            Effect::ReadClipboard {
                request,
                clipboard: rv_engine::Clipboard::Clipboard,
            },
            &sender
        ));
        let Event::ClipboardRead {
            request: actual,
            result,
        } = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(actual, request);
        assert!(result.is_err());
        assert!(!submit(
            Effect::SetClipboard {
                request,
                clipboard: rv_engine::Clipboard::Primary,
                value: rv_engine::Register {
                    text: "synthetic".into(),
                    kind: rv_engine::RegisterKind::Charwise
                },
            },
            &sender
        ));
        let Event::ClipboardWritten {
            request: actual,
            result,
        } = receiver
            .recv_timeout(Duration::from_secs(2))
            .unwrap()
            .unwrap()
        else {
            panic!()
        };
        assert_eq!(actual, request);
        assert!(result.is_err());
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
