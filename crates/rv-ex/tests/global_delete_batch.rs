//! `:g/pat/d` deletes its lines in one pass. These properties compare that
//! pass with the step-by-step execution it replaces, in the same build, on
//! everything a user or a later command can observe.
use proptest::prelude::*;
use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;

const LINE_PIECES: &[&str] = &["a", "b", " ", "\t", "é", "x", "ab", "\u{301}"];
const GLOBAL_PATTERNS: &[&str] = &[
    "a", "a", "b", "^a", "a$", "x", ".", "^$", r"\s", "é", "^", "z",
];
// Shapes the one pass takes are listed more than once, so that most cases
// reach it; the others check that it is not taken where it would differ.
const FORMS: &[&str] = &[
    "d",
    "d",
    "d",
    "de",
    "delete",
    "dele",
    "silent d",
    "silent! d",
    "d x",
    "d _",
    "d 2",
    "d|d",
    ".d",
    "+d",
    "d|s/a/X/",
    "normal dd",
    "y",
    "d A",
];
/// Keys typed before the command; some fill registers or leave marks.
const SETUP: &[&str] = &[
    "",
    "",
    "yy",
    "ddu",
    "3ddu",
    "\"ayy",
    "ma",
    "Vj\x1b",
    "dddddddddddddddddddduuuuuuuuuu",
    "x",
];
const OPTIONS: &[&str] = &[
    "",
    "",
    "",
    "set report=0",
    "set nomodifiable",
    "set readonly",
    "set noautoindent",
];

#[derive(Clone, Debug)]
struct Case {
    lines: Vec<String>,
    cursor: (usize, usize),
    marks: Vec<(char, usize, usize)>,
    setup: &'static str,
    option: &'static str,
    range: &'static str,
    invert: bool,
    global: &'static str,
    form: &'static str,
}

fn case() -> impl Strategy<Value = Case> {
    let line = prop::collection::vec(prop::sample::select(LINE_PIECES), 0..4)
        .prop_map(|pieces| pieces.concat());
    (
        prop::collection::vec(line, 1..14),
        (0usize..14, 0usize..8),
        prop::collection::vec(
            (
                prop::sample::select(&['a', 'b', 'z'][..]),
                0usize..14,
                0usize..6,
            ),
            0..3,
        ),
        (prop::sample::select(SETUP), prop::sample::select(OPTIONS)),
        prop::sample::select(&["", "", "%", "2,$", "1,2", "3,$"][..]),
        any::<bool>(),
        prop::sample::select(GLOBAL_PATTERNS),
        prop::sample::select(FORMS),
    )
        .prop_map(
            |(lines, cursor, marks, (setup, option), range, invert, global, form)| Case {
                lines,
                cursor,
                marks,
                setup,
                option,
                range,
                invert,
                global,
                form,
            },
        )
}

impl Case {
    fn command(&self) -> String {
        format!(
            "{}{}/{}/{}",
            self.range,
            if self.invert { "v" } else { "g" },
            self.global,
            self.form
        )
    }
}

struct Run {
    editor: Editor,
    journal: Vec<String>,
}

impl Run {
    fn new(case: &Case, batching: bool) -> Self {
        let mut editor =
            Editor::with_text(case.lines.join("\n")).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_global_delete_batching(batching);
        editor.enable_journaling();
        editor.handle(Event::Resize { cols: 40, rows: 12 });
        let mut run = Self {
            editor,
            journal: Vec::new(),
        };
        let line = case.cursor.0 % case.lines.len();
        let byte = case.cursor.1.min(case.lines[line].len());
        let byte = (0..=byte)
            .rev()
            .find(|at| case.lines[line].is_char_boundary(*at))
            .unwrap();
        run.editor.set_cursor(Pos { line, byte });
        for &(name, line, byte) in &case.marks {
            let line = line % case.lines.len();
            run.editor.set_mark(
                name,
                Pos {
                    line,
                    byte: byte.min(case.lines[line].len()),
                },
            );
        }
        run.keys(case.setup);
        if !case.option.is_empty() {
            run.ex(case.option);
        }
        run
    }

    fn pump(&mut self, effects: Vec<Effect>) {
        let mut pending = effects;
        while !pending.is_empty() {
            let mut next = Vec::new();
            for effect in pending {
                match effect {
                    Effect::ContinueInput => next.extend(self.editor.handle(Event::ContinueInput)),
                    Effect::AppendJournal { notices, .. } => {
                        for entry in notices {
                            self.journal
                                .push(format!("{:?} {}", entry.notice, entry.empty));
                        }
                    }
                    _ => {}
                }
            }
            pending = next;
        }
    }

    fn keys(&mut self, keys: &str) {
        for c in keys.chars() {
            let key = match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                c => Key::Char(c),
            };
            let effects = self.editor.handle(Event::Key(key));
            self.pump(effects);
        }
    }

    fn ex(&mut self, command: &str) {
        self.keys(&format!(":{command}\r"));
    }

    /// Everything the comparison reads, as text.
    fn observe(&self) -> String {
        let e = &self.editor;
        let marks: Vec<_> = "abz[]'.<>\"^"
            .chars()
            .map(|name| (name, e.buffer().mark(name)))
            .collect();
        format!(
            "text={:?}\ncursor={:?}\nmode={:?}\nmessage={:?}\nresponse={}\noutput={:?}\nversion={}\nmodified={}\nmarks={:?}\nregisters={:?}\njournal={:#?}",
            e.buffer().text(),
            e.cursor(),
            e.mode(),
            e.message(),
            e.command_needs_response(),
            e.history_output().map(|output| output.lines().to_vec()),
            e.buffer().version(),
            e.is_modified(),
            marks,
            e.registers(),
            self.journal,
        )
    }
}

/// Run the command both ways and compare after it and after each probe.
fn compare(case: &Case) -> Result<(), TestCaseError> {
    let mut batch = Run::new(case, true);
    let mut steps = Run::new(case, false);
    prop_assert_eq!(batch.observe(), steps.observe(), "before");
    let command = case.command();
    batch.ex(&command);
    steps.ex(&command);
    prop_assert_eq!(batch.observe(), steps.observe(), "after {}", command);
    // Dismiss any prompt, then probe history, motions, registers and repeat.
    for probe in [
        "\r",
        "\x1b",
        "j",
        "u",
        "\x12",
        "u",
        "u",
        "\x12",
        "\x12",
        "g;",
        "g;",
        "g,",
        "``",
        "'a",
        ":changes\r",
        "\r",
        ":jumps\r",
        "\r",
        ":marks\r",
        "\r",
        ":undolist\r",
        "\r",
        "p",
        "\"1p",
        "\"9p",
        "\"2P",
        "u",
        "u",
        ".",
        "u",
        "g-",
        "g-",
        "g+",
        ":g/./d\r",
        "u",
    ] {
        batch.keys(probe);
        steps.keys(probe);
        prop_assert_eq!(
            batch.observe(),
            steps.observe(),
            "after {} then {:?}",
            command,
            probe
        );
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("RV_PBT_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(2000),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn global_delete_in_one_pass_equals_each_step(case in case()) {
        compare(&case)?;
    }
}

/// The batch must actually run on the common shape, or the property above
/// would compare the step path with itself.
#[test]
fn the_common_shape_is_batched() {
    let lines: Vec<String> = (0..300)
        .map(|i| {
            if i % 3 == 0 {
                format!("abc {i} ABC")
            } else {
                format!("x{i}")
            }
        })
        .collect();
    let mut run = Run::new(
        &Case {
            lines,
            cursor: (0, 0),
            marks: Vec::new(),
            setup: "",
            option: "",
            range: "",
            invert: false,
            global: "ABC",
            form: "d",
        },
        true,
    );
    let mut steps = 0;
    for c in ":g/ABC/d\r".chars() {
        let key = if c == '\r' { Key::Enter } else { Key::Char(c) };
        let mut pending = run.editor.handle(Event::Key(key));
        while pending.iter().any(|e| matches!(e, Effect::ContinueInput)) {
            steps += 1;
            pending = run.editor.handle(Event::ContinueInput);
        }
    }
    assert_eq!(run.editor.buffer().line_count(), 200);
    assert_eq!(run.editor.message(), Some("100 fewer lines"));
    // The step path yields to input every few lines; one pass needs one step.
    assert!(steps <= 2, "{steps} continuation steps");
}
