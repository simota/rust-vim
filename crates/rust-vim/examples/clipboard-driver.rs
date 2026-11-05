//! pty基準との比較に使う非同期クリップボードのアダプタ。
use rust_vim::clipboard::ClipboardService;
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
use rv_engine::{Effect, RequestId};
use std::{
    collections::HashSet,
    env, fs,
    io::{self, Write},
    sync::mpsc,
    time::Duration,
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
                Register { text, kind }
            ));
        }
    }
    let (sender, receiver) = mpsc::channel();
    let service = ClipboardService::new(sender);
    for c in keys.chars() {
        let key = match c {
            '\u{1b}' => Key::Escape,
            '\n' | '\r' => Key::Enter,
            '\u{7f}' => Key::Backspace,
            c => Key::Char(c),
        };
        let effects = editor.handle(Event::Key(key));
        complete(&mut editor, &service, &receiver, effects)?;
    }
    let (line, byte) = editor.cursor();
    let marks: std::collections::BTreeMap<_, _> = ('a'..='z')
        .map(|name| {
            (
                name.to_string(),
                editor
                    .buffer()
                    .mark(name)
                    .map_or([0, 0], |pos| [pos.line + 1, pos.byte + 1]),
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
fn complete(
    editor: &mut Editor,
    service: &ClipboardService,
    receiver: &mpsc::Receiver<io::Result<Event>>,
    effects: Vec<Effect>,
) -> io::Result<()> {
    let mut pending = HashSet::new();
    let mut effects = effects;
    loop {
        for effect in effects.drain(..) {
            let request = match effect {
                Effect::SetClipboard { request, .. } | Effect::ReadClipboard { request, .. } => {
                    request
                }
                _ => panic!("clipboard effect"),
            };
            pending.insert(request.0);
            service.submit(effect);
        }
        if pending.is_empty() {
            break;
        }
        let event = receiver
            .recv_timeout(Duration::from_secs(5))
            .map_err(io::Error::other)??;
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
        effects = editor.handle(event);
    }
    while let Ok(event) = receiver.try_recv() {
        assert!(editor.handle(event?).is_empty());
    }
    Ok(())
}
