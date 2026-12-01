//! Differential driver for docs/everyday-vocabulary-plan.md: the diff-driver
//! protocol, with the Ex executor, process option defaults, and the view keeping
//! the cursor visible after every key as the application does between events.
use rv_engine::{Editor, Event, Key, Register, RegisterKind, RegisterName};
use std::{env, fs, io};

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    let text = fs::read_to_string(&args[1])?;
    let keys = fs::read_to_string(&args[2])?;
    let observed = args.get(5).map_or("", String::as_str);
    let mut editor = if observed.is_empty() {
        Editor::with_text(text.clone())
    } else {
        Editor::default()
    }
    .with_ex_handler(std::rc::Rc::new(rv_ex::Executor));
    rust_vim::app::apply_process_option_defaults(&mut editor);
    editor.set_viewport_sync(rv_view::update_topline);
    if !observed.is_empty() {
        load(
            &mut editor,
            std::path::Path::new(&args[1]).with_file_name("vim-input"),
            text.clone(),
        );
    }
    // Vim's main() records the startup position in the jump list after the
    // file is loaded and before the -c commands (marks, registers, history).
    editor.record_startup_jump();
    if !observed.is_empty()
        && let Some(path) = args.get(6)
    {
        let history: Vec<std::path::PathBuf> = serde_json::from_str(&fs::read_to_string(path)?)?;
        for path in history {
            load(&mut editor, path, text.clone());
        }
    }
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
    let source = match args.get(7).map(String::as_str) {
        None | Some("") => None,
        Some("script") => Some(rv_engine::KeySource::Script),
        _ => panic!("unknown input source"),
    };
    let mut replay = Vec::new();
    let mut continuation = false;
    for c in keys.chars() {
        let key = match c {
            '\u{1b}' => Key::Escape,
            '\n' | '\r' => Key::Enter,
            '\u{7f}' => Key::Backspace,
            c => Key::Char(c),
        };
        if c != '\x03' && continuation {
            finish_input(&mut editor);
            continuation = false;
        }
        if let Some(source) = source {
            replay.push(rv_engine::QueuedKey {
                key,
                source,
                remap: false,
            });
        } else {
            continuation |= editor
                .handle(Event::Key(key))
                .contains(&rv_engine::Effect::ContinueInput);
            rv_view::update_topline(&mut editor);
            if c == '\x03' && continuation {
                finish_input(&mut editor);
                continuation = false;
            }
        }
    }
    if source.is_some() {
        continuation |= editor
            .handle(Event::Input(replay))
            .contains(&rv_engine::Effect::ContinueInput);
    }
    if continuation {
        finish_input(&mut editor);
    }
    let (line, internal) = editor.cursor();
    let byte = editor
        .buffer()
        .native_byte_column(rv_core::Pos {
            line,
            byte: internal,
        })
        .unwrap();
    let marks: std::collections::BTreeMap<_, _> = ('a'..='z')
        .chain(args.get(8).map(String::as_str).unwrap_or("").chars())
        .map(|name| {
            (
                name.to_string(),
                editor.mark(name).map_or([0, 0], |pos| {
                    [
                        pos.line + 1,
                        editor.buffer().native_byte_column(pos).unwrap() + 1,
                    ]
                }),
            )
        })
        .collect();
    let mut registers = editor.registers();
    let special = editor.special_registers();
    for name in observed.chars() {
        registers.insert(name.to_string(), special[&name.to_string()].clone());
    }
    println!(
        "{}",
        serde_json::json!({"text":editor.buffer().text(), "cursor":[line+1,byte+1], "registers": registers, "marks": marks})
    );
    Ok(())
}

fn load(editor: &mut Editor, path: std::path::PathBuf, text: String) {
    let effects = editor.open_file(path);
    let [rv_engine::Effect::LoadFile { request, .. }] = effects.as_slice() else {
        panic!()
    };
    editor.handle(Event::FileLoaded {
        request: *request,
        result: Ok(rv_core::Loaded {
            readonly: false,
            text: text.into(),
            options: rv_core::FileOptions::default(),
            meta: None,
            recovery: None,
            roundtrip_warning: false,
        }),
    });
}

fn finish_input(editor: &mut Editor) {
    while editor
        .handle(Event::ContinueInput)
        .contains(&rv_engine::Effect::ContinueInput)
    {}
}
