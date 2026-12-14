use crate::{Cell, Frame, Style};
use rv_engine::Editor;

const TITLE: &str = concat!("rust-vim  ", env!("CARGO_PKG_VERSION"));
const DESCRIPTION: &str = "A Vim-compatible text editor written in Rust";
const SAVE: &str = "Replace 'file' with a path. Save again with :w<Enter>.";
const GUIDE: &str = "For editing hints, launch rust-vim --guide";
const ACTIONS: [(&str, &str); 6] = [
    ("Open file", ":e file<Enter>"),
    ("Insert text", "i"),
    ("Normal mode", "<Esc>"),
    ("Search", "/text<Enter>"),
    ("Save file", ":w file<Enter>"),
    ("Quit", ":q<Enter>"),
];

pub(super) fn paint(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = editor.dimensions();
    // Leave the cursor row, the '~' gutter and the command and status lines alone.
    let height = usize::from(rows.saturating_sub(2 + editor.status_line_rows()));
    let width = usize::from(cols.saturating_sub(2));
    let label_width = ACTIONS.iter().map(|(label, _)| label.len()).max().unwrap();
    let key_width = ACTIONS.iter().map(|(_, keys)| keys.len()).max().unwrap();
    let key_offset = label_width + 3;
    let table_width = key_offset + key_width;
    if height < ACTIONS.len() || width < table_width {
        return;
    }

    let title = height > ACTIONS.len() && width >= TITLE.len();
    let gap = height >= ACTIONS.len() + 2;
    let description = height >= ACTIONS.len() + 3 && width >= DESCRIPTION.len();
    let save = height >= ACTIONS.len() + 5 && width >= SAVE.len();
    let guide = !editor.guide_enabled()
        && height >= ACTIONS.len() + 5 + usize::from(save)
        && width >= GUIDE.len();
    let block = ACTIONS.len()
        + usize::from(title)
        + usize::from(gap)
        + usize::from(description)
        + usize::from(save || guide)
        + usize::from(save)
        + usize::from(guide);
    let mut row = 1 + (height - block) / 2;
    let center = |length| (usize::from(cols) - length) / 2;
    let left = center(table_width);

    // All labels and key sequences are ASCII, one terminal cell per byte.
    let mut write = |x: usize, y: usize, text: &str, style| {
        for (index, character) in text.char_indices() {
            let mut cell = Cell::new(character.to_string(), 1);
            cell.style = style;
            frame.set_cell((x + index) as u16, y as u16, cell);
        }
    };
    if title {
        write(center(TITLE.len()), row, TITLE, Style::ModeMessage);
        row += 1;
    }
    if description {
        write(center(DESCRIPTION.len()), row, DESCRIPTION, Style::Normal);
        row += 1;
    }
    row += usize::from(gap);
    for (label, keys) in ACTIONS {
        write(left, row, label, Style::Normal);
        write(left + key_offset, row, keys, Style::ModeMessage);
        row += 1;
    }
    if save {
        write(center(SAVE.len()), row + 1, SAVE, Style::Normal);
        row += 1;
    }
    if guide {
        write(center(GUIDE.len()), row + 1, GUIDE, Style::Normal);
    }
}
