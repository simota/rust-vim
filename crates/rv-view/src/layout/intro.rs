use crate::{Cell, Frame, Style};
use rv_engine::Editor;

const SPECIAL_KEY: &str = "<Enter>";

fn lines() -> [String; 6] {
    [
        "rust-vim".into(),
        String::new(),
        format!("version {}", env!("CARGO_PKG_VERSION")),
        "a Vim-compatible text editor written in Rust".into(),
        String::new(),
        "type  :q<Enter>  to exit".into(),
    ]
}

pub(super) fn paint(editor: &Editor, frame: &mut Frame) {
    let (cols, rows) = editor.dimensions();
    let height = rows.saturating_sub(1 + editor.status_line_rows()) as usize;
    let lines = lines();
    if height < lines.len() || lines.iter().any(|line| line.len() >= cols as usize) {
        return;
    }
    let top = (height - lines.len()) / 2;
    for (offset, line) in lines.iter().enumerate() {
        let left = (cols as usize - line.len()) / 2;
        let special = line.find(SPECIAL_KEY).map(|at| at..at + SPECIAL_KEY.len());
        for (index, character) in line.char_indices() {
            let mut cell = Cell::new(character.to_string(), 1);
            if special.as_ref().is_some_and(|range| range.contains(&index)) {
                cell.style = Style::SpecialKey;
            }
            frame.set_cell((left + index) as u16, (top + offset) as u16, cell);
        }
    }
}
