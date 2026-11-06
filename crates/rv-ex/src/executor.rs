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
        if !matches!(name, "read" | "write" | "wq") && command.range != RangeSpec::Default {
            return Err("このコマンドの範囲指定はまだ実行できません".into());
        }
        let operation = match name {
            "read" => {
                if command.force || command.arguments.starts_with('!') {
                    return Err("シェル読込は未実装です".into());
                }
                let range = crate::resolve_range(
                    &command.range,
                    editor.cursor().0 + 1,
                    editor.buffer().line_count(),
                    |base, _| match base {
                        crate::AddressBase::Mark(name) => editor
                            .mark(*name)
                            .map(|pos| pos.line + 1)
                            .ok_or("マークがありません".into()),
                        _ => Err("検索アドレスは未実装です".into()),
                    },
                )?;
                FileCommand::Read {
                    path: filename(editor, command.arguments)?,
                    after: range.last,
                }
            }

            "edit" => FileCommand::Edit {
                path: filename(editor, command.arguments)?,
                force: command.force,
            },
            "write" | "wq" => {
                let range = if command.range == RangeSpec::Default {
                    RangeSpec::Whole
                } else {
                    command.range
                };
                let range = crate::resolve_range(
                    &range,
                    editor.cursor().0 + 1,
                    editor.buffer().line_count(),
                    |base, _| match base {
                        crate::AddressBase::Mark(name) => editor
                            .mark(*name)
                            .map(|pos| pos.line + 1)
                            .ok_or("マークがありません".into()),
                        _ => Err("検索アドレスは未実装です".into()),
                    },
                )?;
                FileCommand::WriteRange {
                    path: filename(editor, command.arguments)?,
                    force: command.force,
                    quit: name == "wq",
                    lines: range.first.max(1) - 1..range.last.max(1),
                }
            }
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
                if c == '#' && chars.peek().is_some_and(char::is_ascii_digit) {
                    return Err("ファイル名の修飾子・バッファ番号には未対応です".into());
                }
                let value = editor
                    .register(RegisterName::new(c).expect("filename register"))
                    .ok_or("展開するファイル名がありません")?;
                let suffix: String = chars.clone().collect();
                let (value, used) =
                    crate::filename::lexical_modifiers(value.text.as_str(), &suffix);
                if value.is_empty() {
                    return Err("ファイル名の展開結果が空です".into());
                }
                if used == 0 && suffix.starts_with(':') {
                    return Err("このファイル名の修飾子には未対応です".into());
                }
                for _ in 0..used {
                    chars.next();
                }
                path.push_str(&value);
            }
            '*' | '?' | '[' | '$' | '`' => return Err("このファイル名の展開には未対応です".into()),
            '~' if path.is_empty() => return Err("ホームディレクトリの展開には未対応です".into()),
            _ => path.push(c),
        }
    }
    Ok(Some(path.into()))
}
