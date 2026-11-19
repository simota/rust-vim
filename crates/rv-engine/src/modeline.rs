use crate::{Editor, OptionValue};
use rv_core::ByteText;

impl Editor {
    pub(super) fn file_modelines(&self, text: &ByteText) -> Vec<Vec<ByteText>> {
        let Some(OptionValue::Int(count)) = self.option("modelines") else {
            unreachable!("modelines option");
        };
        let count = usize::try_from(*count).unwrap_or(0);
        if count == 0 || self.ex_handler.is_none() {
            return Vec::new();
        }
        let mut candidates = Vec::new();
        let mut lines = text.as_str().split('\n');
        let mut start = 0;
        let mut end = text.len();
        for line in lines.by_ref().take(count) {
            collect_modeline(text, start, line, &mut candidates);
            start += line.len() + 1;
        }
        for line in lines.rev().take(count) {
            collect_modeline(text, end - line.len(), line, &mut candidates);
            end = end.saturating_sub(line.len() + 1);
        }
        candidates
    }

    pub(super) fn apply_file_modelines(&mut self, candidates: Vec<Vec<ByteText>>) -> bool {
        let Some(handler) = self.ex_handler.clone() else {
            return true;
        };
        for line in candidates {
            if self.option("modeline") != Some(&OptionValue::Bool(true)) {
                break;
            }
            for arguments in line {
                if let Err(error) = handler.apply_modeline(self, &arguments) {
                    self.report_text_cursor_message_lines(vec![error]);
                    return false;
                }
            }
        }
        true
    }
}

fn collect_modeline(
    text: &ByteText,
    start: usize,
    line: &str,
    candidates: &mut Vec<Vec<ByteText>>,
) {
    if !line.contains(':') {
        return;
    }
    let options = if text.has_raw_bytes() {
        modeline_options(&text.slice(start..start + line.len()).to_bytes())
    } else {
        modeline_options(line.as_bytes())
    };
    if !options.is_empty() {
        candidates.push(
            options
                .iter()
                .map(|bytes| ByteText::from_bytes(bytes))
                .collect(),
        );
    }
}

const VIM_VERSION: u32 = 802;

fn modeline_tail(line: &[u8]) -> Option<&[u8]> {
    for (at, &byte) in line.iter().enumerate() {
        if at != 0 && !matches!(line[at - 1], b' ' | b'\t'..=b'\r') {
            continue;
        }
        let suffix = &line[at..];
        if let Some(tail) = suffix.strip_prefix(b"vi:") {
            return Some(tail);
        }
        if at != 0
            && let Some(tail) = suffix.strip_prefix(b"ex:")
        {
            return Some(tail);
        }
        if !matches!(byte, b'v' | b'V') || !suffix[1..].starts_with(b"im") {
            continue;
        }
        let version = &suffix[3..];
        let modifier = usize::from(matches!(version.first(), Some(b'<' | b'>' | b'=')));
        let colon = modifier
            + version[modifier..]
                .iter()
                .take_while(|b| b.is_ascii_digit())
                .count();
        if version.get(colon) != Some(&b':') {
            continue;
        }
        let tail = &version[colon + 1..];
        if byte == b'V' && !trim_start(tail).starts_with(b"set") {
            continue;
        }
        if accepts_version(&version[..colon]) {
            return Some(tail);
        }
    }
    None
}

fn trim_start(input: &[u8]) -> &[u8] {
    let n = input
        .iter()
        .take_while(|&&b| matches!(b, b' ' | b'\t'))
        .count();
    &input[n..]
}

fn accepts_version(version: &[u8]) -> bool {
    let Some((&first, remaining)) = version.split_first() else {
        return true;
    };
    let digits = if matches!(first, b'<' | b'>' | b'=') {
        remaining
    } else {
        version
    };
    let mut threshold = 0u32;
    for &digit in digits {
        if !digit.is_ascii_digit() {
            return false;
        }
        threshold = threshold
            .saturating_mul(10)
            .saturating_add(u32::from(digit - b'0'));
    }
    match first {
        b'<' => VIM_VERSION < threshold,
        b'>' => VIM_VERSION > threshold,
        b'=' => VIM_VERSION == threshold,
        _ => VIM_VERSION >= threshold,
    }
}

fn modeline_options(line: &[u8]) -> Vec<Vec<u8>> {
    let Some(mut tail) = modeline_tail(line) else {
        return Vec::new();
    };
    let mut segments = Vec::new();
    loop {
        tail = trim_start(tail);
        if tail.is_empty() {
            break;
        }
        let setter = if tail.starts_with(b"set ") {
            4
        } else if tail.starts_with(b"se ") {
            3
        } else {
            0
        };
        let mut segment = Vec::new();
        let mut terminated = false;
        let mut bytes = tail[setter..].iter().copied().peekable();
        while let Some(byte) = bytes.next() {
            match byte {
                b':' => {
                    terminated = true;
                    break;
                }
                b'\\' if bytes.next_if_eq(&b':').is_some() => segment.push(b':'),
                byte => segment.push(byte),
            }
        }
        if (setter == 0 || terminated) && !segment.is_empty() {
            segments.push(segment);
        }
        if setter != 0 || !terminated {
            break;
        }
        let remaining = bytes.count();
        tail = &tail[tail.len() - remaining..];
    }
    segments
}
