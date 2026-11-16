use rv_core::ByteText;
use rv_engine::{Editor, RegisterName};
use std::rc::Rc;

struct Case {
    name: &'static str,
    command: &'static [u8],
    error: &'static [u8],
    after: &'static [u8],
    cursor: (usize, usize),
}
// Native Vim 8.2.3995 d9409827efd0cabea67f21ded8f95a510bdeb00e7096ba646bb5ac99e132d2fe.
// error-slots.json SHA256 4983f98c886fd67d59aeddf36085398b47d266080ccdf46d61134a3f9865ba80
// error-tail-bytes.json SHA256 443c0e9a60ca7c01c0d0615b216d6363eeb7d19c4eb185ae557c697e4b9b33c3
const CASES: &[Case] = &[
    Case {
        name: "unicode",
        command: &[
            115, 47, 120, 47, 195, 191, 47, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32,
            65, 33,
        ],
        error: &[
            69, 52, 56, 56, 58, 32, 84, 114, 97, 105, 108, 105, 110, 103, 32, 99, 104, 97, 114, 97,
            99, 116, 101, 114, 115, 58, 32, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32,
            65, 33,
        ],
        after: &[32, 121],
        cursor: (0, 1),
    },
    Case {
        name: "ff",
        command: &[
            115, 47, 120, 47, 90, 47, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32, 105,
            255,
        ],
        error: &[
            69, 52, 56, 56, 58, 32, 84, 114, 97, 105, 108, 105, 110, 103, 32, 99, 104, 97, 114, 97,
            99, 116, 101, 114, 115, 58, 32, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32,
            105, 255,
        ],
        after: &[32, 121],
        cursor: (0, 1),
    },
    Case {
        name: "surrogate",
        command: &[
            115, 47, 120, 47, 90, 47, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32, 105,
            237, 160, 128,
        ],
        error: &[
            69, 52, 56, 56, 58, 32, 84, 114, 97, 105, 108, 105, 110, 103, 32, 99, 104, 97, 114, 97,
            99, 116, 101, 114, 115, 58, 32, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32,
            105, 237, 160, 128,
        ],
        after: &[32, 121],
        cursor: (0, 1),
    },
    Case {
        name: "five",
        command: &[
            115, 47, 120, 47, 90, 47, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32, 105,
            248, 136, 128, 128, 128,
        ],
        error: &[
            69, 52, 56, 56, 58, 32, 84, 114, 97, 105, 108, 105, 110, 103, 32, 99, 104, 97, 114, 97,
            99, 116, 101, 114, 115, 58, 32, 122, 32, 124, 32, 110, 111, 114, 109, 97, 108, 33, 32,
            105, 248, 136, 128, 128, 128,
        ],
        after: &[32, 121],
        cursor: (0, 1),
    },
];
#[test]
fn trailing_substitute_errors_preserve_the_full_original_tail_and_stop_the_bar() {
    assert_eq!(CASES.len(), 4);
    for case in CASES {
        let mut editor = Editor::with_text("x y".into()).with_ex_handler(Rc::new(rv_ex::Executor));
        editor.set_search_pattern_text(ByteText::from("seed"));
        editor.execute_ex_text(&ByteText::from_bytes(case.command));
        assert_eq!(
            editor.message_bytes().unwrap(),
            case.error,
            "{} error",
            case.name
        );
        assert_eq!(editor.buffer().snapshot().byte_text().to_bytes(), b"x y");
        assert_eq!(
            editor
                .register(RegisterName::new('/').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"seed"
        );
        editor.execute_ex("s/x/~/");
        assert_eq!(
            editor.buffer().snapshot().byte_text().to_bytes(),
            case.after,
            "{} retry",
            case.name
        );
        assert_eq!(editor.cursor(), case.cursor, "{} cursor", case.name);
        assert_eq!(
            editor
                .register(RegisterName::new('/').unwrap())
                .unwrap()
                .text
                .to_bytes(),
            b"x"
        );
    }
}
