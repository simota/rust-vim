//! `:g/pat/s/…/…/` substitutes its lines in one pass when no step can see
//! what an earlier step changed. These properties compare that pass with the
//! step-by-step execution it replaces, in the same build, on everything a
//! user or a later command can observe.
use proptest::prelude::*;
use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;

const LINE_PIECES: &[&str] = &["a", "b", "A", "B", " ", "\t", "é", "x", "ab", "aa"];
const GLOBAL_PATTERNS: &[&str] = &[
    "a", "b", "^a", "a$", "A", "x", r"\<a", "[ab]", ".", "^$", r"\s", "é",
];
const SUB_PATTERNS: &[&str] = &[
    "a",
    "b",
    "^",
    "$",
    "a*",
    r"\(a\)\(b\)",
    "[ab]",
    r"\<",
    r"x\|a",
    ".",
    r"\zsa",
    r"a\ze ",
    "",
    "é",
    "A",
    r"a\{2}",
    r"\%V a",
    r"a\nb",
    "b$",
    r"\(a\)\1",
    r"\(a\)\@<=b",
    r"a\(b\)\@=",
    r"\(a\)\@<!b",
];
const REPLACEMENTS: &[&str] = &[
    "X", "X", "&&", r"\1-\2", r"\u&", r"\U&\E!", "", "", r"\n", r"\t", "é", "Y", r"\r", "~", "~x",
    r"a\~", r"\=1", "%",
];
// Shapes the one pass takes are listed more than once, so that most cases
// reach it; the others check that it is not taken where it would differ.
const FLAGS: &[&str] = &[
    "", "", "g", "g", "e", "ge", "ge", "i", "I", "gI", "&", "&g", "n", "p", "#",
];
const FORMS: &[&str] = &[
    "{s}",
    "{s}",
    "{s}",
    "{s}",
    "silent {s}",
    "silent! {s}",
    "{s}|s/b/Y/", // Ctrl-V Enter puts the Enter that ends :normal's command in the line.
    "normal :{s}\x16\r",
    "normal j:{s}\x16\r",
    "normal :{s}\x16\rx",
    ".{s}",
    "2{s}",
    "{s} 2",
];
/// Keys typed before the command; some leave a Visual area for `\%V`.
const SETUP: &[&str] = &["", "", "vjl\x1b", "Vj\x1b", "\x16jl\x1b", "lvl\x1b"];
const OPTIONS: &[&str] = &[
    "",
    "",
    "",
    "",
    "set ignorecase",
    "set ignorecase smartcase",
    "set gdefault",
    "set nomagic",
    "set report=0",
    "set cpoptions+=/",
    "set nomodifiable",
    "set readonly",
];

#[derive(Clone, Debug)]
struct Case {
    lines: Vec<String>,
    cursor: (usize, usize),
    marks: Vec<(char, usize, usize)>,
    setup: &'static str,
    option: &'static str,
    earlier: Option<(&'static str, &'static str)>,
    range: &'static str,
    invert: bool,
    global: &'static str,
    pattern: &'static str,
    replacement: &'static str,
    flags: &'static str,
    form: &'static str,
}

fn case() -> impl Strategy<Value = Case> {
    let line = prop::collection::vec(prop::sample::select(LINE_PIECES), 0..5)
        .prop_map(|pieces| pieces.concat());
    (
        prop::collection::vec(line, 1..10),
        (0usize..12, 0usize..8),
        prop::collection::vec(
            (
                prop::sample::select(&['a', 'b', 'z'][..]),
                0usize..12,
                0usize..6,
            ),
            0..3,
        ),
        (prop::sample::select(SETUP), prop::sample::select(OPTIONS)),
        prop::option::of((
            prop::sample::select(SUB_PATTERNS),
            prop::sample::select(REPLACEMENTS),
        )),
        prop::sample::select(&["", "%", "2,$", "1,2"][..]),
        any::<bool>(),
        prop::sample::select(GLOBAL_PATTERNS),
        (
            prop::sample::select(SUB_PATTERNS),
            prop::sample::select(REPLACEMENTS),
            prop::sample::select(FLAGS),
            prop::sample::select(FORMS),
        ),
    )
        .prop_map(
            |(
                lines,
                cursor,
                marks,
                (setup, option),
                earlier,
                range,
                invert,
                global,
                (pattern, replacement, flags, form),
            )| Case {
                lines,
                cursor,
                marks,
                setup,
                option,
                earlier,
                range,
                invert,
                global,
                pattern,
                replacement,
                flags,
                form,
            },
        )
}

impl Case {
    fn command(&self) -> String {
        let substitute = format!("s/{}/{}/{}", self.pattern, self.replacement, self.flags);
        format!(
            "{}{}/{}/{}",
            self.range,
            if self.invert { "v" } else { "g" },
            self.global,
            self.form.replace("{s}", &substitute)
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
        editor.set_global_substitute_batching(batching);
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
        if let Some((pattern, replacement)) = case.earlier {
            run.ex(&format!("silent! %s/{pattern}/{replacement}/e"));
            run.keys("\x1b");
        }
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
    // Dismiss any prompt, then probe history, motions and repeat state.
    for probe in [
        "\r",
        "\x1b",
        "j",
        "u",
        "u",
        "\x12",
        "\x12",
        "g;",
        "g;",
        "g,",
        "n",
        "N",
        "``",
        ":changes\r",
        "\r",
        ":jumps\r",
        "\r",
        ":marks\r",
        "\r",
        ":undolist\r",
        "\r",
        ":&&\r",
        "u",
        "g&",
        "u",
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
    fn global_substitute_in_one_pass_equals_each_step(case in case()) {
        compare(&case)?;
    }
}

/// The batch must actually run on the common shape, or the property above
/// would compare the step path with itself.
#[test]
fn the_common_shape_is_batched() {
    let lines: Vec<String> = (0..300).map(|i| format!("abc {i} ABC")).collect();
    let mut run = Run::new(
        &Case {
            lines,
            cursor: (0, 0),
            marks: Vec::new(),
            setup: "",
            option: "",
            earlier: None,
            range: "",
            invert: false,
            global: "ABC",
            pattern: "a",
            replacement: "b",
            flags: "",
            form: "{s}",
        },
        true,
    );
    let mut steps = 0;
    for c in ":g/ABC/s/a/b/\r".chars() {
        let key = if c == '\r' { Key::Enter } else { Key::Char(c) };
        let mut pending = run.editor.handle(Event::Key(key));
        while pending.iter().any(|e| matches!(e, Effect::ContinueInput)) {
            steps += 1;
            pending = run.editor.handle(Event::ContinueInput);
        }
    }
    assert_eq!(run.editor.message(), Some("300 substitutions on 300 lines"));
    // The step path yields to input every few lines; one pass needs one step.
    assert!(steps <= 2, "{steps} continuation steps");
}
