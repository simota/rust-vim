//! A forward `:/pat/` address stops scanning at the first match that ranks
//! best. These properties compare it with the scan over every match that it
//! replaces, in the same build, on what a user can observe.
use proptest::prelude::*;
use rv_core::Pos;
use rv_engine::{Editor, Effect, Event, Key};
use std::rc::Rc;

const LINE_PIECES: &[&str] = &["a", "b", " ", "ab", "é", "x"];
const PATTERNS: &[&str] = &[
    "a",
    "b",
    "^a",
    "a$",
    "^",
    "$",
    "^$",
    r"a\zsb",
    r"a\nb",
    r"a\n",
    r"\na",
    r"\_s",
    r"b\_.a",
    r"\(a\)\@<=b",
    r"x\@<!a",
    "z",
    ".",
    r"\%2l",
    r"\%>3la",
    r"\%V",
    r"\n\zsa",
    r"$\n^",
];
const ADDRESSES: &[&str] = &[
    "/{p}/",
    "/{p}/",
    "?{p}?",
    "{n};/{p}/",
    "{n};/{p}/",
    "{n};?{p}?",
    "0;/{p}/",
    "$;/{p}/",
    "/{p}/;/{p}/",
    "/{p}/+1",
    "{n}/{p}/",
    "\\/",
    "\\?",
    "/{p}/,/{p}/p",
];
const OPTIONS: &[&str] = &["", "", "set nowrapscan", "set ignorecase", "set nomagic"];

#[derive(Clone, Debug)]
struct Case {
    lines: Vec<String>,
    cursor: usize,
    setup: &'static str,
    option: &'static str,
    address: &'static str,
    pattern: &'static str,
    line: usize,
}

fn case() -> impl Strategy<Value = Case> {
    let line = prop::collection::vec(prop::sample::select(LINE_PIECES), 0..4)
        .prop_map(|pieces| pieces.concat());
    (
        prop::collection::vec(line, 1..12),
        0usize..12,
        prop::sample::select(&["", "", "/b\r", "Vj\x1b"][..]),
        prop::sample::select(OPTIONS),
        prop::sample::select(ADDRESSES),
        prop::sample::select(PATTERNS),
        0usize..13,
    )
        .prop_map(
            |(lines, cursor, setup, option, address, pattern, line)| Case {
                lines,
                cursor,
                setup,
                option,
                address,
                pattern,
                line,
            },
        )
}

struct Run(Editor);

impl Run {
    fn new(case: &Case, bounded: bool) -> Self {
        let mut editor =
            Editor::with_text(case.lines.join("\n")).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_address_search_bounded(bounded);
        editor.handle(Event::Resize { cols: 40, rows: 12 });
        editor.set_cursor(Pos {
            line: case.cursor % case.lines.len(),
            byte: 0,
        });
        let mut run = Self(editor);
        run.keys(case.setup);
        if !case.option.is_empty() {
            run.keys(&format!(":{}\r", case.option));
        }
        run
    }

    fn keys(&mut self, keys: &str) {
        for c in keys.chars() {
            let key = match c {
                '\r' => Key::Enter,
                '\x1b' => Key::Escape,
                c => Key::Char(c),
            };
            let mut pending = self.0.handle(Event::Key(key));
            while pending.iter().any(|e| matches!(e, Effect::ContinueInput)) {
                pending = self.0.handle(Event::ContinueInput);
            }
        }
    }

    fn observe(&self) -> String {
        let e = &self.0;
        format!(
            "cursor={:?}\nmode={:?}\nmessage={:?}\nresponse={}\noutput={:?}\nmarks={:?}",
            e.cursor(),
            e.mode(),
            e.message(),
            e.command_needs_response(),
            e.history_output().map(|output| output.lines().to_vec()),
            e.buffer().mark('\''),
        )
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: std::env::var("RV_PBT_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(3000),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn bounded_address_search_equals_the_full_scan(case in case()) {
        let mut bounded = Run::new(&case, true);
        let mut full = Run::new(&case, false);
        let address = case
            .address
            .replace("{p}", case.pattern)
            .replace("{n}", &case.line.to_string());
        for keys in [format!(":{address}\r"), "\r".into(), "n".into(), ":\\/\r".into(), "\r".into()] {
            bounded.keys(&keys);
            full.keys(&keys);
            prop_assert_eq!(bounded.observe(), full.observe(), "after {:?}", keys);
        }
    }
}
