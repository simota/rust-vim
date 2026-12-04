use rv_core::IoError;
use std::{borrow::Cow, collections::VecDeque, path::Path};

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
fn emit_command(entries: &mut VecDeque<ConfigEntry>, line: usize, bytes: &[u8]) {
    let head = content(bytes);
    if head.is_empty() || head.starts_with(b"\"") {
        return;
    }
    entries.push_back(match std::str::from_utf8(bytes) {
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
fn close_block(
    entries: &mut VecDeque<ConfigEntry>,
    blocks: &mut Vec<(BlockKind, usize)>,
    line: usize,
) {
    let (kind, start) = blocks.pop().expect("open source block");
    if blocks.is_empty() {
        entries.push_back(ConfigEntry::Diagnostic {
            line: start,
            message: format!(
                "{}〜{}ブロックを読み飛ばしました（{start}〜{line}行）",
                kind.name(),
                kind.end()
            ),
        });
    }
}

fn parse_source_line(
    entries: &mut VecDeque<ConfigEntry>,
    blocks: &mut Vec<(BlockKind, usize)>,
    line: usize,
    raw: &[u8],
) {
    let head = content(raw);
    if head.is_empty() || head.starts_with(b"\"") {
        return;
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
                return;
            }
            Some((BlockKind::Function, false)) => {
                close_block(entries, blocks, line);
                let Some(next) = next_segment(raw, true) else {
                    return;
                };
                cursor = next;
                emit_from = blocks.is_empty().then_some(cursor);
            }
            _ => return,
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
                    emit_command(entries, line, &raw[start..cursor]);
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
                    close_block(entries, blocks, line);
                } else if blocks.is_empty() {
                    if let Some(start) = emit_from {
                        emit_command(entries, line, &raw[start..cursor]);
                    }
                    entries.push_back(ConfigEntry::Diagnostic {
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
                        emit_command(entries, line, &raw[start..]);
                    }
                    break;
                }
            }
        }
    }
}

pub(crate) struct ConfigSource {
    bytes: Vec<u8>,
    offset: usize,
    line: usize,
    entries: VecDeque<ConfigEntry>,
    blocks: Vec<(BlockKind, usize)>,
}

impl ConfigSource {
    fn new(bytes: Vec<u8>) -> Self {
        let offset = if bytes.starts_with(b"\xef\xbb\xbf") {
            3
        } else {
            0
        };
        Self {
            bytes,
            offset,
            line: 1,
            entries: VecDeque::new(),
            blocks: Vec::new(),
        }
    }

    pub(crate) fn next_entry(&mut self, concatenate: bool) -> Option<ConfigEntry> {
        while self.entries.is_empty() {
            let Some((mut offset, raw)) = physical_line(&self.bytes, self.offset) else {
                let (kind, line) = self.blocks.first().copied()?;
                self.blocks.clear();
                return Some(ConfigEntry::Diagnostic {
                    line,
                    message: format!(
                        "{}に対応する{}がなく、末尾まで読み飛ばしました",
                        kind.name(),
                        kind.end(),
                    ),
                });
            };
            let start = self.line;
            self.line += 1;
            let mut logical = Cow::Borrowed(raw);
            if concatenate {
                while let Some((next, raw)) = physical_line(&self.bytes, offset) {
                    let first = raw
                        .iter()
                        .take_while(|&&b| matches!(b, b' ' | b'\t'))
                        .count();
                    let head = &raw[first..];
                    if let Some(tail) = head.strip_prefix(b"\\") {
                        logical.to_mut().extend_from_slice(tail);
                    } else if !head.starts_with(b"\"\\ ") {
                        break;
                    }
                    offset = next;
                    self.line += 1;
                }
            }
            self.offset = offset;
            parse_source_line(&mut self.entries, &mut self.blocks, start, &logical);
        }
        self.entries.pop_front()
    }
}

fn physical_line(bytes: &[u8], offset: usize) -> Option<(usize, &[u8])> {
    let rest = &bytes[offset..];
    if rest.is_empty() {
        return None;
    }
    let length = rest
        .iter()
        .position(|&byte| byte == b'\n')
        .unwrap_or(rest.len());
    let line = &rest[..length];
    let next = offset + length + usize::from(length < rest.len());
    Some((next, line.strip_suffix(b"\r").unwrap_or(line)))
}

/// 設定を既定の継続規則で解析し、論理行の先頭の行番号を保持する。
pub fn parse_config(bytes: &[u8]) -> Vec<ConfigEntry> {
    let mut source = ConfigSource::new(bytes.to_vec());
    std::iter::from_fn(|| source.next_entry(true)).collect()
}

pub(crate) fn open_config(path: &Path) -> Result<Option<ConfigSource>, IoError> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(ConfigSource::new(bytes))),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(IoError(format!("{}: {error}", path.display()))),
    }
}

/// 設定ファイルがない場合だけNoneとし、他のI/Oエラーは呼出側へ返す。
///
/// 継続行（`\`）は常に連結し、途中の`cpoptions`の`C`は反映しない。起動時の
/// 読込は`Startup::from_config`が論理行ごとに現在の`cpoptions`で判断する。
pub fn read_config(path: &Path) -> Result<Option<Vec<ConfigEntry>>, IoError> {
    Ok(open_config(path)?
        .map(|mut source| std::iter::from_fn(|| source.next_entry(true)).collect()))
}

#[cfg(test)]
mod continuation_tests {
    use super::*;

    #[test]
    fn source_reader_uses_current_concatenation_policy_for_each_logical_line() {
        let mut source = ConfigSource::new(
            b"set cpo+=C\nset ic\n \\ hls\nset cpo-=C\nset ic\n \\ hls\n".to_vec(),
        );
        let commands: Vec<_> = [true, false, false, false, true]
            .into_iter()
            .map(|join| source.next_entry(join).unwrap())
            .collect();
        assert_eq!(
            commands,
            [
                ConfigEntry::Command {
                    line: 1,
                    text: "set cpo+=C".into()
                },
                ConfigEntry::Command {
                    line: 2,
                    text: "set ic".into()
                },
                ConfigEntry::Command {
                    line: 3,
                    text: " \\ hls".into()
                },
                ConfigEntry::Command {
                    line: 4,
                    text: "set cpo-=C".into()
                },
                ConfigEntry::Command {
                    line: 5,
                    text: "set ic hls".into()
                },
            ]
        );
        assert!(source.next_entry(true).is_none());
    }
}
