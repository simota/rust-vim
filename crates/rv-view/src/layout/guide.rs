use crate::{Cell, Frame, Style, put_history_cell};
use rv_engine::{Editor, Mode};
use unicode_segmentation::UnicodeSegmentation;

type Shortcut = (&'static str, &'static str);

fn context(editor: &Editor) -> (&'static str, &'static [Shortcut]) {
    if editor.command_line().is_some() {
        return match editor.command_line_prompt() {
            ":" => (
                "COMMAND",
                &[("Enter", "run"), ("Esc", "cancel"), ("Tab", "complete")],
            ),
            _ => (
                "SEARCH",
                &[
                    ("Enter", "find"),
                    ("Esc", "cancel"),
                    ("n", "next"),
                    ("N", "previous"),
                ],
            ),
        };
    }
    let mode = if editor.insert_escape_preview() {
        Mode::Normal
    } else {
        editor.mode()
    };
    match mode {
        Mode::Insert if editor.insert_completion_menu().is_some() => (
            "COMPLETE",
            &[
                ("Ctrl-Y", "accept"),
                ("Ctrl-E", "cancel"),
                ("Ctrl-N", "next"),
            ],
        ),
        Mode::Insert if editor.replace_mode_active() => ("REPLACE", &[("Esc", "normal")]),
        Mode::Insert => (
            "INSERT",
            &[
                ("Esc", "normal"),
                ("Ctrl-N", "complete"),
                ("Ctrl-W", "erase"),
            ],
        ),
        Mode::Visual { .. } => (
            "VISUAL",
            &[
                ("Esc", "cancel"),
                ("y", "copy"),
                ("c", "change"),
                ("d", "delete"),
            ],
        ),
        Mode::Normal if editor.recording_register().is_some() => ("RECORD", &[("q", "stop")]),
        Mode::Normal if editor.message().is_some_and(|m| m.starts_with("E486:")) => {
            ("NORMAL", &[("/", "retry"), ("?", "backward")])
        }
        Mode::Normal if editor.ensure_modifiable().is_err() => {
            ("LOCKED", &[("/", "find"), (":q", "quit")])
        }
        Mode::Normal if editor.readonly() => ("NORMAL", &[(":w file", "copy"), ("/", "find")]),
        Mode::Normal if editor.is_modified() && editor.ex_filename('%').is_none() => (
            "NORMAL",
            &[
                (":w file", "save"),
                ("u", "undo"),
                ("i", "insert"),
                ("/", "find"),
            ],
        ),
        Mode::Normal if editor.message().is_some_and(|m| m.starts_with("E37:")) => {
            ("NORMAL", &[(":w", "save"), (":q", "quit after saving")])
        }
        Mode::Normal if editor.is_modified() => (
            "NORMAL",
            &[
                (":w", "save"),
                ("u", "undo"),
                ("i", "insert"),
                ("/", "find"),
            ],
        ),
        Mode::Normal => (
            "NORMAL",
            &[
                ("i", "insert"),
                ("/", "find"),
                (":e file", "open"),
                (":q", "quit"),
            ],
        ),
    }
}

/// The caller reserves the ruler and pane separator. Spend the remaining
/// cells on state first, then the path tail and whole shortcuts.
pub(super) fn paint(
    editor: &Editor,
    frame: &mut Frame,
    row: u16,
    columns: std::ops::Range<u16>,
    name: &str,
) {
    let width = columns.len();
    let (mode, actions) = context(editor);
    let flags = match (editor.is_modified(), editor.readonly()) {
        (true, true) if width >= 60 => "Unsaved [RO]",
        (true, false) if width >= 48 => "Unsaved",
        (false, true) if width >= 48 => "Read only",
        (true, true) => "[+][RO]",
        (true, false) => "[+]",
        (false, true) => "[RO]",
        _ => "",
    };
    if width < mode.len() + flags.len() + 6 {
        let compact = if flags.is_empty() { mode } else { flags };
        for (x, ch) in columns.zip(compact.chars().chain(std::iter::repeat(' '))) {
            frame.set_cell_parts(x, row, &ch.to_string(), 1, None, Style::StatusLine);
        }
        return;
    }
    let mut col = columns.start;
    let mut write = |text: &str, style| {
        for glyph in text.graphemes(true) {
            let size = editor.ambiwidth().width(glyph) as u16;
            if size > 0 && size <= columns.end - col {
                let mut cell = Cell::new(glyph, size);
                cell.style = style;
                put_history_cell(frame, col, row, cell);
                col += size;
            }
        }
    };
    write(" ", Style::StatusLine);
    write(mode, Style::StatusLine);
    write(" ", Style::StatusLine);
    write(" ", Style::StatusLineNC);
    let mut available = width - mode.len() - 4;
    if !flags.is_empty() {
        write(flags, Style::StatusLine);
        write(" ", Style::StatusLine);
        available -= flags.len() + 1;
    }
    let metrics = editor.ambiwidth();
    let mut name_width: usize = name.graphemes(true).map(|glyph| metrics.width(glyph)).sum();
    let mut room = available.saturating_sub(name_width.min(if width < 48 { 7 } else { 16 }) + 1);
    let mut count = 0;
    for (key, label) in actions {
        let cost = key.len() + label.len() + 3;
        if room < cost {
            break;
        }
        room -= cost;
        available -= cost;
        count += 1;
    }
    if name_width > available {
        write("<", Style::StatusLine);
        available -= 1;
        let mut tail = name;
        for glyph in name.graphemes(true) {
            name_width = name_width.saturating_sub(metrics.width(glyph));
            tail = &tail[glyph.len()..];
            if name_width <= available {
                break;
            }
        }
        write(tail, Style::StatusLine);
    } else {
        write(name, Style::StatusLine);
    }
    write(&" ".repeat(available - name_width), Style::StatusLine);
    for (key, label) in &actions[..count] {
        write("  ", Style::Normal);
        write(key, Style::ModeMessage);
        write(" ", Style::Normal);
        write(label, Style::Normal);
    }
    write(
        " ",
        if count == 0 {
            Style::StatusLine
        } else {
            Style::Normal
        },
    );
}
