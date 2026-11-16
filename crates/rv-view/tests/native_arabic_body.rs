use rv_engine::{Editor, Event, Key};
use rv_view::{Frame, render};

// Native Vim 8.2.3995 actual PTY full redraws; source observation SHA256:
// f0a6534a73f898959198a35bba32d4d05debb35d307f595368f0522f95cc0fe3
#[test]
fn native_arabic_body_shapes_without_changing_buffer_bytes() {
    for (source, expected, end_cursor) in [
        ("Aلا", "Aﻻ", 1),
        ("Aببب", "Aﺐﺒﺑ", 3),
        ("Aپچژکگی", "Aﭗﭼﮋﮑﮕﯾ", 6),
        ("Aبلاب", "Aﺏﻼﺑ", 3),
        ("Aبَتُب", "Aﺐَﺘُﺑ", 3),
        ("Aب ب", "Aﺏ ﺏ", 3),
        ("Aلاَ", "Aﻻ", 1),
        ("Aلَا", "Aﻝَﺍ", 2),
        ("Aبلا", "Aﺏﻻ", 2),
    ] {
        let mut editor = Editor::with_text(source.into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let mut frame = Frame::new(80, 24);
        render(&editor, &mut frame);
        let row: String = (0..80)
            .map(|col| frame.cell(col, 0).unwrap().text.as_str())
            .collect();
        assert_eq!(row.trim_end(), expected, "{source}");
        assert_eq!(frame.cursor(), Some((0, 0)), "{source}");
        editor.handle(Event::Key(Key::Char('$')));
        render(&editor, &mut frame);
        assert_eq!(frame.cursor(), Some((end_cursor, 0)), "{source}");
        assert_eq!(editor.buffer().text().as_bytes(), source.as_bytes());
    }
}

// Native leading-mark PTY source SHA256: 5ffff7cbe7ba6bd7a4c4b0eda82db5c84a08532b41fa9357f513a7e192113963
#[test]
fn native_leading_arabic_marks_keep_their_space_and_do_not_join_letters() {
    for (source, expected) in [("َ", " َ"), ("َب", " َﺏ"), ("َُ", " َُ")] {
        let mut editor = Editor::with_text(source.into());
        editor.handle(Event::Resize { cols: 80, rows: 24 });
        let mut frame = Frame::new(80, 24);
        render(&editor, &mut frame);
        let row: String = (0..80)
            .map(|col| frame.cell(col, 0).unwrap().text.as_str())
            .collect();
        assert_eq!(row.trim_end(), expected, "{source}");
        assert_eq!(editor.buffer().text().as_bytes(), source.as_bytes());
    }
}
