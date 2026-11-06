//! Vimの編集結果とcoreのTransactionによるマーク追従を照合する。
use rv_core::{Buffer, Edit, MarkPolicy, Pos, Transaction};
use serde_json::Value;
use std::{env, fs, io};

fn index(value: &Value) -> usize {
    usize::try_from(value.as_u64().expect("fixture index")).expect("usize index")
}

fn main() -> io::Result<()> {
    let fixture: Value = serde_json::from_str(&fs::read_to_string(
        env::args().nth(1).expect("fixture path"),
    )?)?;
    let mut buffer = Buffer::new(
        fixture["initial"]
            .as_str()
            .expect("initial text")
            .to_owned(),
    );
    for mark in fixture["marks"].as_array().expect("marks") {
        buffer.set_mark(
            mark[0].as_str().expect("mark name").chars().next().unwrap(),
            Pos {
                line: index(&mark[1]),
                byte: index(&mark[2]),
            },
        );
    }
    for step in fixture["steps"].as_array().expect("steps") {
        let mark_policy = match step["policy"].as_str().expect("policy") {
            "text" => MarkPolicy::Text,
            "join" => MarkPolicy::Join,
            "lines" => MarkPolicy::Linewise {
                at: index(&step["lines"][0]),
                deleted: index(&step["lines"][1]),
                inserted: index(&step["lines"][2]),
            },
            _ => panic!("unknown policy"),
        };
        buffer.apply(Transaction {
            undo_save: rv_core::UndoSave::Save,
            edits: step["edits"]
                .as_array()
                .expect("edits")
                .iter()
                .map(|edit| Edit {
                    range: index(&edit[0])..index(&edit[1]),
                    text: edit[2].as_str().expect("replacement text").into(),
                })
                .collect(),
            mark_policy,
            cursor_before: Pos::default(),
            cursor_after: Pos::default(),
        });
    }
    if let Some(marks) = fixture["after_marks"].as_array() {
        for mark in marks {
            buffer.set_mark(
                mark[0].as_str().expect("mark name").chars().next().unwrap(),
                Pos {
                    line: index(&mark[1]),
                    byte: index(&mark[2]),
                },
            );
        }
    }
    if let Some(history) = fixture["history"].as_array() {
        for operation in history {
            match operation.as_str().expect("history operation") {
                "undo" => {
                    buffer.undo();
                }
                "redo" => {
                    buffer.redo();
                }
                _ => panic!("unknown history operation"),
            }
        }
    }
    let marks: std::collections::BTreeMap<_, _> = ('a'..='z')
        .map(|name| {
            (
                name.to_string(),
                buffer
                    .mark(name)
                    .map_or([0, 0], |pos| [pos.line + 1, pos.byte + 1]),
            )
        })
        .collect();
    println!(
        "{}",
        serde_json::json!({"text": buffer.text(), "marks": marks})
    );
    Ok(())
}
