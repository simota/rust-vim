//! pty基準との比較に使う非同期クリップボードのアダプタ。
use rust_vim::clipboard::ClipboardService;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
use rv_engine::{Effect, RequestId};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, Write},
    sync::mpsc,
    time::{Duration, Instant},
};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let text = fs::read_to_string(&args[1])?;
    let keys = fs::read_to_string(&args[2])?;
    let mut editor = Editor::with_text(text);
    if let Some(path) = args.get(3) {
        let marks: Vec<(char, usize, usize)> = serde_json::from_str(&fs::read_to_string(path)?)?;
        for (name, line, byte) in marks {
            editor.set_mark(name, rv_core::Pos { line, byte });
        }
    }
    if let Some(path) = args.get(4) {
        let registers: Vec<(char, String, String)> =
            serde_json::from_str(&fs::read_to_string(path)?)?;
        for (name, text, kind) in registers {
            let kind = match kind.as_str() {
                "v" => RegisterKind::Charwise,
                "V" => RegisterKind::Linewise,
                _ => RegisterKind::Blockwise {
                    width: kind
                        .strip_prefix('\u{16}')
                        .expect("register type")
                        .parse()
                        .expect("block width"),
                },
            };
            assert!(editor.set_register(
                RegisterName::new(name).expect("register name"),
                Register {
                    text: text.into(),
                    kind
                }
            ));
        }
    }
    let (sender, receiver) = mpsc::channel();
    let service = ClipboardService::new(sender);
    replay(&mut editor, &service, &receiver, &keys)?;
    let (line, internal) = editor.cursor();
    let byte = editor
        .buffer()
        .native_byte_column(rv_core::Pos {
            line,
            byte: internal,
        })
        .unwrap();
    let marks: std::collections::BTreeMap<_, _> = ('a'..='z')
        .map(|name| {
            (
                name.to_string(),
                editor.buffer().mark(name).map_or([0, 0], |pos| {
                    [
                        pos.line + 1,
                        editor.buffer().native_byte_column(pos).unwrap() + 1,
                    ]
                }),
            )
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({"text":editor.buffer().text(), "cursor":[line+1,byte+1], "registers": editor.registers(), "marks": marks})
    );
    io::stdout().flush()?;
    let mut done = String::new();
    io::stdin().read_line(&mut done)?;
    Ok(())
}
fn replay(
    editor: &mut Editor,
    service: &ClipboardService,
    receiver: &mpsc::Receiver<io::Result<Event>>,
    keys: &str,
) -> io::Result<()> {
    let mut keys = keys.chars().peekable();
    let mut pending = HashSet::new();
    let mut effects = Vec::new();
    let mut continuation = false;
    let mut next_key = Instant::now();
    loop {
        for effect in effects.drain(..) {
            if effect == Effect::ContinueInput {
                continuation = true;
                continue;
            }
            let request = match effect {
                Effect::SetClipboard { request, .. } | Effect::ReadClipboard { request, .. } => {
                    request
                }
                _ => panic!("clipboard effect"),
            };
            pending.insert(request.0);
            service.submit(effect);
        }
        if keys.peek().is_some() && Instant::now() >= next_key {
            let key = match keys.next().expect("pending key") {
                '\x1b' => Key::Escape,
                '\n' | '\r' => Key::Enter,
                '\x7f' => Key::Backspace,
                c => Key::Char(c),
            };
            effects = editor.handle(Event::Key(key));
            next_key = Instant::now() + Duration::from_millis(10);
            continue;
        }
        if let Ok(event) = receiver.try_recv() {
            effects = deliver(editor, &mut pending, event?);
            continue;
        }
        if continuation {
            continuation = false;
            effects = editor.handle(Event::ContinueInput);
            continue;
        }
        if keys.peek().is_none() && pending.is_empty() {
            break;
        }
        let wait = if keys.peek().is_some() {
            next_key.saturating_duration_since(Instant::now())
        } else {
            Duration::from_secs(5)
        };
        match receiver.recv_timeout(wait) {
            Ok(event) => effects = deliver(editor, &mut pending, event?),
            Err(mpsc::RecvTimeoutError::Timeout) if keys.peek().is_some() => {}
            Err(error) => return Err(io::Error::other(error)),
        }
    }
    Ok(())
}
fn deliver(editor: &mut Editor, pending: &mut HashSet<u64>, event: Event) -> Vec<Effect> {
    match &event {
        Event::ClipboardWritten {
            request: RequestId(id),
            ..
        }
        | Event::ClipboardRead {
            request: RequestId(id),
            ..
        } => {
            pending.remove(id);
        }
        _ => {}
    }
    editor.handle(event)
}
