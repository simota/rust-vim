use crate::{Editor, OptionValue};
use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubstituteOptions {
    pub global: bool,
    pub ignore_case: Option<bool>,
    pub suppress_error: bool,
    pub count_only: bool,
    pub print: bool,
    pub numbered: bool,
    pub list: bool,
}

#[derive(Clone)]
pub(super) struct PreviousSubstitute {
    pattern: String,
    replacement: String,
}

#[derive(Clone, Debug)]
enum ReplacementPart {
    Literal(String),
    Capture(usize),
}
struct Replacement {
    source: String,
    parts: Vec<ReplacementPart>,
}
impl Replacement {
    fn compile(source: &str, previous: Option<&str>) -> Result<Self, String> {
        if source.starts_with(r"\=") {
            return Err("式置換（\\=）は未対応です".into());
        }
        let mut expanded = String::new();
        let mut chars = source.chars();
        while let Some(c) = chars.next() {
            if c == '~' {
                expanded.push_str(previous.unwrap_or(""));
            } else {
                expanded.push(c);
                if c == '\\'
                    && let Some(next) = chars.next()
                {
                    expanded.push(next);
                }
            }
        }
        if expanded.starts_with(r"\=") {
            return Err("式置換（\\=）は未対応です".into());
        }
        let mut parts = Vec::new();
        let mut literal = String::new();
        let mut chars = expanded.chars();
        while let Some(c) = chars.next() {
            let capture = if c == '&' {
                Some(0)
            } else if c == '\\' {
                match chars.next() {
                    Some(c @ '0'..='9') => Some(c as usize - '0' as usize),
                    Some('r') => {
                        literal.push('\n');
                        None
                    }
                    Some('n') => {
                        literal.push('\0');
                        None
                    }
                    Some('t') => {
                        literal.push('\t');
                        None
                    }
                    Some('b') => {
                        literal.push('\x08');
                        None
                    }
                    Some('u' | 'U' | 'l' | 'L' | 'e' | 'E') => {
                        return Err("置換内の大小文字変換は未対応です".into());
                    }
                    Some(c) => {
                        literal.push(c);
                        None
                    }
                    None => {
                        literal.push('\\');
                        None
                    }
                }
            } else {
                literal.push(c);
                None
            };
            if let Some(group) = capture {
                if !literal.is_empty() {
                    parts.push(ReplacementPart::Literal(std::mem::take(&mut literal)));
                }
                parts.push(ReplacementPart::Capture(group));
            }
        }
        if !literal.is_empty() {
            parts.push(ReplacementPart::Literal(literal));
        }
        Ok(Self {
            source: expanded,
            parts,
        })
    }
    fn render(&self, found: &rv_regex::Match, snapshot: &rv_core::Snapshot) -> ByteText {
        let mut output = ByteText::from("");
        for part in &self.parts {
            match part {
                ReplacementPart::Literal(text) => output.push_text(&text.as_str().into()),
                ReplacementPart::Capture(group) => {
                    if let Some(text) = found.capture(snapshot, *group) {
                        output.push_text(&text);
                    }
                }
            }
        }
        output
    }
}

// Match endpoints may bisect UTF-8 under Native's literal fast path.
fn native_offset(text: &ByteText, at: usize) -> usize {
    let at = at.min(text.len());
    let mut boundary = at;
    while !text.as_str().is_char_boundary(boundary) {
        boundary -= 1;
    }
    text.native_offset(boundary)
        + if text.raw_byte_at(boundary).is_some() {
            (at - boundary).min(1)
        } else {
            at - boundary
        }
}

impl Editor {
    /// 解決済み行範囲（0始まり/半開区間）への同期置換。
    /// Noneのpattern/replacementは直前の:s、空patternは直前の検索を使う。
    pub fn substitute(
        &mut self,
        lines: std::ops::Range<usize>,
        pattern: Option<&str>,
        replacement: Option<&str>,
        options: SubstituteOptions,
    ) -> Result<(), String> {
        if lines.start >= lines.end || lines.end > self.buffer().line_count() {
            return Err("行番号が範囲外です".into());
        }
        let pattern = match pattern {
            Some("") => self.search_pattern.as_ref().map(|s| s.as_str()),
            Some(pattern) => Some(pattern),
            None => self
                .previous_substitute
                .as_ref()
                .map(|p| p.pattern.as_str()),
        }
        .ok_or("直前の置換・検索がありません")?
        .to_owned();
        let source = replacement
            .map(str::to_owned)
            .or_else(|| {
                self.previous_substitute
                    .as_ref()
                    .map(|p| p.replacement.clone())
            })
            .ok_or("直前の置換がありません")?;
        self.previous_substitute = Some(PreviousSubstitute {
            pattern: pattern.clone(),
            replacement: source.clone(),
        });
        self.set_search_pattern(pattern.clone());
        let enabled = |name| matches!(self.option(name), Some(OptionValue::Bool(true)));
        let regex = rv_regex::Regex::compile(
            &pattern,
            rv_regex::CompileOptions {
                ignore_case: options.ignore_case.unwrap_or_else(|| enabled("ignorecase")),
                smart_case: options.ignore_case.is_none() && enabled("smartcase"),
                ..Default::default()
            },
        )
        .map_err(|e| e.to_string())?;
        let replacement = Replacement::compile(&source, self.previous_replacement.as_deref())?;
        self.previous_replacement = Some(replacement.source.clone());
        let snapshot = self.buffer().snapshot();
        let visual = self.search_visual_range();
        let mut planned = Vec::new();
        let mut matches = 0;
        let mut pending = None;
        let mut exhausted = false;
        for line in lines.clone() {
            if exhausted {
                break;
            }
            let start = self
                .buffer()
                .pos_to_byte(Pos { line, byte: 0 })
                .expect("substitute line");
            let end = start
                + self
                    .buffer()
                    .line_content(line)
                    .expect("substitute line")
                    .len_bytes();
            let original = self.buffer().byte_text(start..end);
            let bytes = original.to_bytes();
            let mut output = Vec::new();
            let mut copied = 0;
            let mut at = start;
            let mut previous_end = None;
            let mut matched = false;
            loop {
                let next = match pending.take() {
                    Some(found) => Some(found),
                    None => regex
                        .find(&snapshot, at, visual.clone())
                        .map_err(|e| e.to_string())?,
                };
                let Some(found) = next else {
                    exhausted = true;
                    break;
                };
                if found.consumed.start > end || found.range.start > end {
                    pending = Some(found);
                    break;
                }
                if found.consumed.end > end || found.range.end > end {
                    return Err("複数行にまたがる置換は未実装です".into());
                }
                if previous_end == Some(found.range.end) && found.range.start == found.range.end {
                    let content = self.buffer().line_content(line).expect("substitute line");
                    let Some(next) = content.next_boundary(found.range.end - start) else {
                        break;
                    };
                    at = start + next;
                    if at >= end {
                        break;
                    }
                    continue;
                }
                let begin = native_offset(&original, found.range.start - start);
                let finish = native_offset(&original, found.range.end - start);
                output.extend_from_slice(&bytes[copied..begin]);
                output.extend_from_slice(&replacement.render(&found, &snapshot).to_bytes());
                copied = finish;
                matched = true;
                matches += 1;
                previous_end = Some(found.range.end);
                if !options.global || found.range.end >= end {
                    break;
                }
                at = found.next_start(&snapshot).unwrap_or(end);
            }
            if matched {
                output.extend_from_slice(&bytes[copied..]);
                planned.push((line, ByteText::from_bytes(&output)));
            }
        }
        if planned.is_empty() {
            return if options.suppress_error {
                Ok(())
            } else {
                Err("置換パターンが見つかりません".into())
            };
        }
        self.set_pcmark();
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: lines.start,
                byte: 0,
            },
            Pos {
                line: lines.end - 1,
                byte: 0,
            },
        );
        if options.count_only {
            self.report_message(format!("{matches} matches on {} lines", planned.len()));
            return Ok(());
        }
        let before = Pos {
            line: planned[0].0,
            byte: 0,
        };
        let mut added = 0;
        let mut last = lines.start;
        for (line, text) in planned {
            let line = line + added;
            let start = self
                .buffer()
                .pos_to_byte(Pos { line, byte: 0 })
                .expect("changed line");
            let end = start
                + self
                    .buffer()
                    .line_content(line)
                    .expect("changed line")
                    .len_bytes();
            let inserted = text.as_str().bytes().filter(|c| *c == b'\n').count();
            last = line + inserted;
            let after = Pos {
                line: last,
                byte: 0,
            };
            self.with_context_marks(|buffer| {
                buffer.apply(Transaction {
                    edits: vec![Edit {
                        range: start..end,
                        text,
                    }],
                    mark_policy: MarkPolicy::Substitute,
                    undo_save: UndoSave::Save,
                    cursor_before: before,
                    cursor_after: after,
                })
            });
            added += inserted;
        }
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_operation_marks(
            Pos {
                line: lines.start,
                byte: 0,
            },
            Pos {
                line: lines.end + added - 1,
                byte: 0,
            },
        );
        self.buffers[id].set_change_mark(before);
        self.set_cursor(Pos {
            line: last,
            byte: 0,
        });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
        if options.print {
            self.report_current_line(options.numbered, options.list);
        }
        Ok(())
    }
}
