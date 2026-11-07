//! 入力途中の検索状態と画面をNativeへ照合する入口。
use rv_engine::{Editor, Effect, Event, Key, OptionValue, RegisterName};
use rv_view::{Frame, Style};
use serde_json::{Value, json};
use std::io::{self, Read};
fn deliver(editor: &mut Editor, effects: Vec<Effect>) {
    for effect in effects {
        if let Effect::SearchHighlights(request) = effect
            && let Some(result) = request.run(|| false).transpose()
        {
            let next = editor.handle(Event::SearchHighlighted {
                request: request.id,
                result,
            });
            deliver(editor, next);
        }
    }
}
fn run(case: &Value) -> Value {
    let mut editor = Editor::with_text(case["text"].as_str().unwrap().into());
    for name in [
        "incsearch",
        "hlsearch",
        "ignorecase",
        "smartcase",
        "wrapscan",
    ] {
        editor
            .set_option(
                name,
                OptionValue::Bool(case[name].as_bool().unwrap_or(name == "wrapscan")),
            )
            .unwrap();
    }
    editor.set_search_pattern(case["saved"].as_str().unwrap_or("old").into());
    let effects = editor.handle(Event::Resize { cols: 80, rows: 24 });
    deliver(&mut editor, effects);
    for c in case["keys"].as_str().unwrap().chars() {
        let effects = editor.handle(Event::Key(match c {
            '\x1b' => Key::Escape,
            '\x7f' => Key::Backspace,
            '\r' => Key::Enter,
            c => Key::Char(c),
        }));
        deliver(&mut editor, effects);
    }
    let mut frame = Frame::new(80, 24);
    rv_view::render(&editor, &mut frame);
    let mut painted = Vec::new();
    let mut offset = 0;
    for row in 0..editor.buffer().line_count() {
        let line = editor.buffer().line_content(row).unwrap();
        let mut col = 0;
        for (byte, grapheme) in line.graphemes() {
            let style = frame.display_style(col, row as u16).unwrap();
            let style = match style {
                Style::Search => "s",
                Style::IncSearch => "i",
                Style::Visual => "v",
                _ => "",
            };
            if !style.is_empty() {
                for at in byte..byte + grapheme.len() {
                    painted.push(json!([offset + at, style]));
                }
            }
            col += if grapheme == "\t" {
                8 - col % 8
            } else {
                unicode_width::UnicodeWidthStr::width(grapheme.as_ref()).max(1) as u16
            };
        }
        let style = match frame.display_style(col, row as u16).unwrap() {
            Style::Search => "s",
            Style::IncSearch => "i",
            Style::Visual => "v",
            _ => "",
        };
        if !style.is_empty() {
            painted.push(json!([offset + line.len_bytes(), style]));
        }
        offset += line.len_bytes() + 1;
    }
    let cursor = editor.cursor();
    json!({"cursor":[cursor.0+1,cursor.1+1], "pattern":editor.register(RegisterName::new('/').unwrap()).map(|register| register.text.as_str().to_owned()).unwrap_or_default(),"command":editor.command_line().unwrap_or(""),"painted":painted,"text":editor.buffer().text()})
}
fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let cases: Vec<Value> = serde_json::from_str(&input).unwrap();
    println!("{}", json!(cases.iter().map(run).collect::<Vec<_>>()));
}
