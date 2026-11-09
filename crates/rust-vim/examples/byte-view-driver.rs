//! Loaded以降の描画を実際の端末出力とvt100のセルで観測する。codecは通さない。
use rv_core::{ByteText, Loaded, Pos};
use rv_engine::{Editor, Effect, Event, Key};
use rv_view::{Frame, Renderer};
use std::{env, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("input JSON path")?;
    let cases: Vec<(Vec<u8>, u16, u16, String)> = serde_json::from_slice(&fs::read(path)?)?;
    let mut output = Vec::new();
    for (bytes, cols, rows, keys) in cases {
        let mut editor = Editor::default();
        editor.handle(Event::Resize { cols, rows });
        let Effect::LoadFile { request, .. } = editor.open_file("bytes".into())[0] else {
            unreachable!()
        };
        editor.handle(Event::FileLoaded {
            request,
            result: Ok(Loaded {
                readonly: false,
                text: ByteText::from_bytes(&bytes),
                recovery: None,
                meta: None,
                options: Default::default(),
                roundtrip_warning: false,
            }),
        });
        let mut renderer = Renderer::default();
        let mut frame = Frame::new(cols, rows);
        let mut terminal = vt100::Parser::new(rows, cols, 0);
        renderer.prepare(&mut editor);
        renderer.render(&editor, &mut frame);
        let mut encoded = Vec::new();
        rv_tui::draw(&mut encoded, None, &frame)?;
        terminal.process(&encoded);
        for c in keys.chars() {
            let previous = frame.clone();
            editor.handle(Event::Key(match c {
                '\x1b' => Key::Escape,
                '\r' | '\n' => Key::Enter,
                c => Key::Char(c),
            }));
            renderer.prepare(&mut editor);
            renderer.render(&editor, &mut frame);
            encoded.clear();
            rv_tui::draw(&mut encoded, Some(&previous), &frame)?;
            terminal.process(&encoded);
        }
        let grid: Vec<Vec<_>> = (0..rows - 1)
            .map(|row| {
                (0..cols)
                    .map(|col| {
                        let cell = terminal.screen().cell(row, col).unwrap();
                        let text = cell.contents();
                        if text.is_empty() && !cell.is_wide_continuation() {
                            " ".to_owned()
                        } else {
                            text
                        }
                    })
                    .collect()
            })
            .collect();
        let grid = if env::args().any(|arg| arg == "--native-codepoints") {
            let points: Vec<Vec<Vec<u32>>> = (0..rows - 1)
                .map(|row| {
                    let mut cells = vec![vec![32]; usize::from(cols)];
                    for col in 0..cols {
                        let cell = frame.cell(col, row).unwrap();
                        if cell.width == 0 {
                            continue;
                        }
                        if cell.width > 1
                            && cell.text.is_ascii()
                            && cell.text.len() == usize::from(cell.width)
                        {
                            for (offset, c) in cell.text.chars().enumerate() {
                                if let Some(target) = cells.get_mut(usize::from(col) + offset) {
                                    *target = vec![u32::from(c)];
                                }
                            }
                        } else {
                            cells[usize::from(col)] = if let Some(value) = cell.native_codepoint {
                                std::iter::once(value)
                                    .chain(cell.text.chars().skip(1).map(u32::from))
                                    .collect()
                            } else {
                                cell.text.chars().map(u32::from).collect()
                            };
                            for offset in 1..cell.width {
                                cells[usize::from(col + offset)] = Vec::new();
                            }
                        }
                    }
                    cells
                })
                .collect();
            serde_json::json!(points)
        } else {
            serde_json::json!(grid)
        };
        let mut full = vt100::Parser::new(rows, cols, 0);
        encoded.clear();
        rv_tui::draw(&mut encoded, None, &frame)?;
        full.process(&encoded);
        assert_eq!(full.screen().contents(), terminal.screen().contents());
        assert_eq!(
            full.screen().cursor_position(),
            terminal.screen().cursor_position()
        );
        let (row, col) = terminal.screen().cursor_position();
        let (line, byte) = editor.cursor();
        output.push(serde_json::json!({
            "grid": grid,
            "screen_cursor": [row + 1, col + 1],
            "cursor": [line + 1, editor.buffer().native_byte_column(Pos { line, byte }).unwrap() + 1],
        }));
    }
    println!("{}", serde_json::to_string(&output)?);
    Ok(())
}
