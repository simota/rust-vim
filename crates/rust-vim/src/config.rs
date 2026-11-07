use rv_core::IoError;
use std::path::Path;

mod startup;
pub use startup::Startup;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigEntry {
    Command { line: usize, text: String },
    Diagnostic { line: usize, message: String },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BlockKind {
    If,
    Function,
}
impl BlockKind {
    fn name(self) -> &'static str {
        match self {
            Self::If => "if",
            Self::Function => "function",
        }
    }
    fn end(self) -> &'static str {
        match self {
            Self::If => "endif",
            Self::Function => "endfunction",
        }
    }
}
fn content(mut line: &[u8]) -> &[u8] {
    while line
        .first()
        .is_some_and(|byte| matches!(byte, b' ' | b'\t' | b':'))
    {
        line = &line[1..];
    }
    line
}
fn word(line: &[u8]) -> &[u8] {
    let end = line
        .iter()
        .take_while(|byte| byte.is_ascii_alphabetic())
        .count();
    &line[..end]
}
fn function_argument(line: &[u8]) -> Option<&[u8]> {
    let name = word(line);
    if name.len() < 2 || !b"function".starts_with(name) {
        return None;
    }
    let argument = &line[name.len()..];
    Some(
        argument
            .strip_prefix(b"!")
            .unwrap_or(argument)
            .trim_ascii_start(),
    )
}
fn directive(line: &[u8]) -> Option<(BlockKind, bool)> {
    let name = word(line);
    if name == b"if" {
        Some((BlockKind::If, true))
    } else if let Some(argument) = function_argument(line) {
        (!argument.starts_with(b"/") && argument.contains(&b'('))
            .then_some((BlockKind::Function, true))
    } else if name.len() >= 2 && b"endif".starts_with(name) {
        Some((BlockKind::If, false))
    } else if name.len() >= 4 && b"endfunction".starts_with(name) {
        Some((BlockKind::Function, false))
    } else {
        None
    }
}
fn unquoted_bar(bytes: &[u8]) -> Option<usize> {
    let mut quote = 0;
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if quote == b'\'' {
            if byte == b'\'' {
                if bytes.get(index + 1) == Some(&b'\'') {
                    index += 2;
                    continue;
                }
                quote = 0;
            }
        } else if quote == b'"' {
            if byte == b'\\' {
                index += 2;
                continue;
            }
            if byte == b'"' {
                quote = 0;
            }
        } else {
            match byte {
                b'\'' | b'"' => quote = byte,
                b'\\' => {
                    index += 2;
                    continue;
                }
                b'|' if bytes.get(index + 1) == Some(&b'|') => {
                    index += 2;
                    continue;
                }
                b'|' => return Some(index),
                _ => {}
            }
        }
        index += 1;
    }
    None
}
fn query_pattern_end(bytes: &[u8]) -> usize {
    let Some(argument) =
        function_argument(content(bytes)).filter(|argument| argument.starts_with(b"/"))
    else {
        return 0;
    };
    let mut index = 1;
    while index < argument.len() {
        match argument[index] {
            b'\\' => index += 2,
            b'/' => return bytes.len() - argument.len() + index + 1,
            _ => index += 1,
        }
    }
    bytes.len()
}
fn next_segment(bytes: &[u8], control: bool) -> Option<usize> {
    if !control && let Ok(text) = std::str::from_utf8(bytes) {
        match rv_ex::parse_next(text) {
            Ok(Some((_, remaining))) => {
                return (!remaining.is_empty()).then_some(bytes.len() - remaining.len());
            }
            Ok(None) => return None,
            Err(_) => {}
        }
    }
    let offset = query_pattern_end(bytes);
    unquoted_bar(&bytes[offset..]).map(|index| offset + index + 1)
}
fn emit_command(entries: &mut Vec<ConfigEntry>, line: usize, bytes: &[u8]) {
    let head = content(bytes);
    if head.is_empty() || head.starts_with(b"\"") {
        return;
    }
    entries.push(match std::str::from_utf8(bytes) {
        Ok(text) => ConfigEntry::Command {
            line,
            text: text.into(),
        },
        Err(error) => ConfigEntry::Diagnostic {
            line,
            message: format!("UTF-8として読めません: {error}"),
        },
    });
}
fn close_block(entries: &mut Vec<ConfigEntry>, blocks: &mut Vec<(BlockKind, usize)>, line: usize) {
    let (kind, start) = blocks.pop().expect("open source block");
    if blocks.is_empty() {
        entries.push(ConfigEntry::Diagnostic {
            line: start,
            message: format!(
                "{}〜{}ブロックを読み飛ばしました（{start}〜{line}行）",
                kind.name(),
                kind.end()
            ),
        });
    }
}

/// UTF-8の設定行と、実行しない複数行ブロックの診断を元の行番号で返す。
pub fn parse_config(bytes: &[u8]) -> Vec<ConfigEntry> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let mut entries = Vec::new();
    let mut blocks: Vec<(BlockKind, usize)> = Vec::new();
    for (index, raw) in bytes.split(|&byte| byte == b'\n').enumerate() {
        let line = index + 1;
        let raw = raw.strip_suffix(b"\r").unwrap_or(raw);
        let head = content(raw);
        if head.is_empty() || head.starts_with(b"\"") {
            continue;
        }
        let mut cursor = 0;
        let mut emit_from = blocks.is_empty().then_some(0);
        if blocks
            .last()
            .is_some_and(|&(kind, _)| kind == BlockKind::Function)
        {
            match directive(head) {
                Some((BlockKind::Function, true)) => {
                    blocks.push((BlockKind::Function, line));
                    continue;
                }
                Some((BlockKind::Function, false)) => {
                    close_block(&mut entries, &mut blocks, line);
                    let Some(next) = next_segment(raw, true) else {
                        continue;
                    };
                    cursor = next;
                    emit_from = blocks.is_empty().then_some(cursor);
                }
                _ => continue,
            }
        }
        while cursor < raw.len() {
            let tail = &raw[cursor..];
            let head = content(tail);
            if head.is_empty() || head.starts_with(b"\"") {
                break;
            }
            match directive(head) {
                Some((kind, true)) => {
                    if let Some(start) = emit_from.take() {
                        emit_command(&mut entries, line, &raw[start..cursor]);
                    }
                    blocks.push((kind, line));
                    if kind == BlockKind::Function {
                        break;
                    }
                    let Some(next) = next_segment(tail, true) else {
                        break;
                    };
                    cursor += next;
                }
                Some((kind, false)) => {
                    if blocks.last().is_some_and(|&(open, _)| open == kind) {
                        close_block(&mut entries, &mut blocks, line);
                    } else if blocks.is_empty() {
                        if let Some(start) = emit_from {
                            emit_command(&mut entries, line, &raw[start..cursor]);
                        }
                        entries.push(ConfigEntry::Diagnostic {
                            line,
                            message: format!("{}に対応する{}がありません", kind.end(), kind.name()),
                        });
                    }
                    let Some(next) = next_segment(tail, true) else {
                        break;
                    };
                    cursor += next;
                    emit_from = blocks.is_empty().then_some(cursor);
                }
                None => {
                    if let Some(next) = next_segment(tail, false) {
                        cursor += next;
                    } else {
                        if let Some(start) = emit_from {
                            emit_command(&mut entries, line, &raw[start..]);
                        }
                        break;
                    }
                }
            }
        }
    }
    if let Some(&(kind, line)) = blocks.first() {
        entries.push(ConfigEntry::Diagnostic {
            line,
            message: format!(
                "{}に対応する{}がなく、末尾まで読み飛ばしました",
                kind.name(),
                kind.end()
            ),
        });
    }
    entries
}

/// 設定ファイルがない場合だけNoneとし、他のI/Oエラーは呼出側へ返す。
pub fn read_config(path: &Path) -> Result<Option<Vec<ConfigEntry>>, IoError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(parse_config(&bytes))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(IoError(format!("{}: {error}", path.display()))),
    }
}
