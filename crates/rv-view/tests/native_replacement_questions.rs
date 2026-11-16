use rv_core::ByteText;
use rv_engine::{Editor, Effect, Event, ExHandler, Key, SubstituteOptions};
use rv_view::Frame;
use std::rc::Rc;

// The command only establishes the captured background; substitution uses the Engine API.
struct Background;
impl ExHandler for Background {
    fn execute(&self, _: &mut Editor, _: &str) -> Result<Vec<Effect>, String> {
        Ok(Vec::new())
    }
}
struct Case {
    name: &'static str,
    replacement: &'static [u8],
    background: &'static str,
    display: &'static str,
    cursor: u16,
}
// Fixed Native Vim 8.2.3995 observations from rv-engine/tests/fixtures/native_*replacement_messages.json.
const CASES: &[Case] = &[
    Case {
        name: "ff",
        replacement: &[255],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-eohtwepk/other', 'b')[0]",
        display: "replace with <ff> (y/n/a/q/l/^E/^Y)?",
        cursor: 36,
    },
    Case {
        name: "unicode",
        replacement: &[195, 191],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-iq3wtk3f/other', 'b')[0]",
        display: "replace with ÿ (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "surrogate",
        replacement: &[237, 160, 128],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-uxov9rwo/other', 'b')[0]",
        display: "replace with <d800> (y/n/a/q/l/^E/^Y)?",
        cursor: 38,
    },
    Case {
        name: "above",
        replacement: &[244, 144, 128, 128],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-25sui5j1/other', 'b')[0]",
        display: "replace with � (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "five",
        replacement: &[248, 136, 128, 128, 128],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-ap1nk9l9/other', 'b')[0]",
        display: "replace with  (y/n/a/q/l/^E/^Y)?u",
        cursor: 33,
    },
    Case {
        name: "six",
        replacement: &[253, 191, 191, 191, 191, 191],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-hxpr2wgi/other', 'b')[0]",
        display: "replace with  (y/n/a/q/l/^E/^Y)?u",
        cursor: 33,
    },
    Case {
        name: "overlong-A",
        replacement: &[193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-oj3ui7yy/other', 'b')[0]",
        display: "replace with A (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "overlong-zero",
        replacement: &[192, 128],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-dsu4jua5/other', 'b')[0]",
        display: "replace with ^@ (y/n/a/q/l/^E/^Y)?",
        cursor: 34,
    },
    Case {
        name: "overlong-A-2",
        replacement: &[193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-b3o06bgo/other', 'b')[0]",
        display: "replace with A (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "overlong-above-5",
        replacement: &[248, 132, 144, 128, 128],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-v1xzta6d/other', 'b')[0]",
        display: "replace with � (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "A-overlong-subscript",
        replacement: &[65, 224, 141, 133],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-vu202vx_/other', 'b')[0]",
        display: "replace with Aͅ (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "unicode-ff-raw-subscript",
        replacement: &[195, 191, 224, 141, 133],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-bci5ixre/other', 'b')[0]",
        display: "replace with ÿͅ (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "ff-raw-subscript",
        replacement: &[255, 224, 141, 133],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-ckbhcl2o/other', 'b')[0]",
        display: "replace with <ff>ͅ( (y/n/a/q/l/^E/^Y)",
        cursor: 36,
    },
    Case {
        name: "lam-raw-alef",
        replacement: &[217, 132, 224, 152, 167],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-ys3kh62h/other', 'b')[0]",
        display: "replace with ﻻ (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "overlong-LF-2",
        replacement: &[192, 138],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-5ybdmie0/other', 'b')[0]",
        display: "replace with ^@ (y/n/a/q/l/^E/^Y)?",
        cursor: 34,
    },
    Case {
        name: "overlong-backslash-2",
        replacement: &[193, 156],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-3cdndi6d/other', 'b')[0]",
        display: "replace with \\ (y/n/a/q/l/^E/^Y)?",
        cursor: 33,
    },
    Case {
        name: "beh-triple",
        replacement: &[216, 168, 216, 168, 216, 168, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-37sxtr61/other', 'b')[0]",
        display: "replace with ﺐﺒﺑA (y/n/a/q/l/^E/^Y)?",
        cursor: 36,
    },
    Case {
        name: "beh-lam-alef",
        replacement: &[216, 168, 217, 132, 216, 167, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-3guvqrmm/other', 'b')[0]",
        display: "replace with ﺏﻻA (y/n/a/q/l/^E/^Y)?",
        cursor: 35,
    },
    Case {
        name: "lam-alef-beh",
        replacement: &[217, 132, 216, 167, 216, 168, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-h9zv2qjb/other', 'b')[0]",
        display: "replace with ﻼﺑA (y/n/a/q/l/^E/^Y)?",
        cursor: 35,
    },
    Case {
        name: "alef-beh",
        replacement: &[216, 167, 216, 168, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-95psuh87/other', 'b')[0]",
        display: "replace with ﺎﺑA (y/n/a/q/l/^E/^Y)?",
        cursor: 35,
    },
    Case {
        name: "persian",
        replacement: &[
            217, 190, 218, 134, 218, 152, 218, 169, 218, 175, 219, 140, 193, 129,
        ],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-3lt5or3q/other', 'b')[0]",
        display: "replace with ﭗﭼﮋﮑﮕﯾA (y/n/a/q/l/^E/^Y)?",
        cursor: 39,
    },
    Case {
        name: "shadda-beh",
        replacement: &[217, 145, 216, 168, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-p9_a6v3l/other', 'b')[0]",
        display: "replace with ّﺏA (y/n/a/q/l/^E/^Y)?",
        cursor: 34,
    },
    Case {
        name: "lam-alef-mark",
        replacement: &[217, 132, 216, 167, 205, 133, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-x47djsyf/other', 'b')[0]",
        display: "replace with ﻻA (y/n/a/q/l/^E/^Y)?",
        cursor: 34,
    },
    Case {
        name: "beh-shadda-beh",
        replacement: &[216, 168, 217, 145, 216, 168, 193, 129],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-znb20l5i/other', 'b')[0]",
        display: "replace with ﺐّﺑA (y/n/a/q/l/^E/^Y)?",
        cursor: 35,
    },
    Case {
        name: "long-ff",
        replacement: &[
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 255, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90,
            90, 90,
        ],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-ldi06hoi/other', 'b')[0]",
        display: "replace with AAAAAAAAAAAAAAAAAAAAAAAAA...ZZZZZZZZZZZZZZZZZZZ (y/n/a/q/l/^E/^Y)?",
        cursor: 79,
    },
    Case {
        name: "long-five-middle",
        replacement: &[
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 248, 136, 128,
            128, 128, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90,
            90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90,
        ],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-zu86nt5y/other', 'b')[0]",
        display: "replace with AAAAAAAAAAAAAAAAAAAAAAAAA...ZZZZZZZZZZZZZZZZZZZ (y/n/a/q/l/^E/^Y)?",
        cursor: 79,
    },
    Case {
        name: "long-five-head",
        replacement: &[
            248, 136, 128, 128, 128, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65,
        ],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-ngq7furb/other', 'b')[0]",
        display: "replace with AAAAAAAAAAAAAAAAAAAAAAAA...AAAAAAAAAAAAAAAAAAA (y/n/a/q/l/^E/^Y)?",
        cursor: 78,
    },
    Case {
        name: "long-composing",
        replacement: &[
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65,
            65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 65, 224, 141, 133, 224,
            141, 133, 224, 141, 133, 224, 141, 133, 224, 141, 133, 224, 141, 133, 224, 141, 133,
            224, 141, 133, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90,
            90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90, 90,
        ],
        background: ":execute readfile('/tmp/rv-w10-sub-pty-a5ykogw1/other', 'b')[0]",
        display: "replace with AAAAAAAAAAAAAAAAAAAAAAAAA...ZZZZZZZZZZZZZZZZZZZ (y/n/a/q/l/^E/^Y)?",
        cursor: 79,
    },
];
#[test]
fn native_question_cells_and_cursor_reach_the_rendered_frame() {
    assert_eq!(CASES.len(), 28);
    for case in CASES {
        let mut editor = Editor::with_text("x y".into()).with_ex_handler(Rc::new(Background));
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        for c in case.background.chars() {
            editor.handle(Event::Key(Key::Char(c)));
        }
        editor.handle(Event::Key(Key::Enter));
        assert_eq!(
            editor
                .completed_command_line_echo()
                .unwrap()
                .physical_text(),
            case.background
        );
        editor
            .substitute_bytes(
                0..1,
                Some(&ByteText::from("x")),
                Some(&ByteText::from_bytes(case.replacement)),
                SubstituteOptions {
                    confirm: true,
                    ..Default::default()
                },
            )
            .unwrap();
        let mut frame = Frame::new(80, 24);
        rv_view::render(&editor, &mut frame);
        let footer: String = (0..80)
            .map(|col| frame.cell(col, 23).unwrap().text.as_str())
            .collect();
        assert_eq!(footer.trim_end(), case.display, "{} display", case.name);
        assert_eq!(
            frame.cursor(),
            Some((case.cursor, 23)),
            "{} cursor",
            case.name
        );
    }
}
