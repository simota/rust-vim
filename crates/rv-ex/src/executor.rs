use std::path::PathBuf;

use rv_engine::{Editor, Effect, ExHandler, FileCommand, RegisterName};

use crate::{RangeSpec, parse_next};

pub struct Executor;

impl ExHandler for Executor {
    fn execute(&self, editor: &mut Editor, input: &str) -> Result<Vec<Effect>, String> {
        let Some((command, remaining)) = parse_next(input).map_err(|error| error.to_string())?
        else {
            return Ok(Vec::new());
        };
        let name = command.command.name;
        if command.range != RangeSpec::Default
            && !(command.range == RangeSpec::Whole && matches!(name, "write" | "wq"))
        {
            return Err("このコマンドの範囲指定はまだ実行できません".into());
        }
        let operation = match name {
            "edit" => FileCommand::Edit {
                path: filename(editor, command.arguments)?,
                force: command.force,
            },
            "write" | "wq" => FileCommand::Write {
                path: filename(editor, command.arguments)?,
                force: command.force,
                quit: name == "wq",
            },
            "quit" => {
                if !command.arguments.is_empty() {
                    return Err("quitに余分な引数があります".into());
                }
                FileCommand::Quit {
                    force: command.force,
                }
            }
            "recover" => {
                if command.force || !command.arguments.is_empty() {
                    return Err("recoverの追加引数や強制指定には未対応です".into());
                }
                FileCommand::Recover
            }
            _ => return Err(format!("未実装のExコマンドです: {name}")),
        };
        let effects = editor.execute_file_command(operation)?;
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::SaveFile { request, .. } | Effect::RecoverFile { request, .. } => {
                Some(*request)
            }
            _ => None,
        }) {
            editor.defer_ex_after_save(request, remaining.into())?;
        }
        if let Some(request) = effects.iter().find_map(|effect| match effect {
            Effect::LoadFile { request, .. } => Some(*request),
            _ => None,
        }) {
            editor.defer_ex_after_load(request, remaining.into())?;
        }
        Ok(effects)
    }
}

fn filename(editor: &Editor, argument: &str) -> Result<Option<PathBuf>, String> {
    if argument.is_empty() {
        return Ok(None);
    }
    if argument.starts_with('!') || argument.starts_with("++") || argument.starts_with(">>") {
        return Err("シェル書き込み・追記・++指定には未対応です".into());
    }
    let mut path = String::new();
    let mut chars = argument.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' | '\u{16}' => {
                path.push(
                    chars
                        .next()
                        .ok_or("ファイル名のエスケープが閉じられていません")?,
                );
            }
            '%' | '#' => {
                if chars.peek() == Some(&':')
                    || (c == '#' && chars.peek().is_some_and(char::is_ascii_digit))
                {
                    return Err("ファイル名の修飾子・バッファ番号には未対応です".into());
                }
                let value = editor
                    .register(RegisterName::new(c).expect("filename register"))
                    .ok_or("展開するファイル名がありません")?;
                path.push_str(value.text.as_str());
            }
            '*' | '?' | '[' | '$' | '`' => return Err("このファイル名の展開には未対応です".into()),
            '~' if path.is_empty() => return Err("ホームディレクトリの展開には未対応です".into()),
            _ => path.push(c),
        }
    }
    Ok(Some(path.into()))
}
