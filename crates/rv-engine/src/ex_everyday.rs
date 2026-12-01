//! Everyday Ex commands that edit, list, or close things in place:
//! `:sort`, `:join`, `:>`/`:<`, `:retab`, `:nohlsearch`, `:registers`,
//! `:marks`, `:delmarks`, `:mark`, `:ls`, `:bdelete`, `:qall`, `:close`,
//! `:only`, `:tabclose`, and `:tabonly`.
//!
//! Line numbers are 0-based and inclusive (`first..=last`); the Ex layer
//! resolves addresses before calling in.

use crate::{BufferId, Editor, Effect, MessageLine, OptionValue, WindowId};
use rv_core::{ByteText, Edit, MarkPolicy, Pos, Transaction, UndoSave};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alignment {
    Left,
    Center,
    Right,
}

/// The numeric interpretation `:sort n`, `x`, `o`, `b`, and `f` select.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortNumber {
    Decimal,
    Hex,
    Octal,
    Binary,
    Float,
}

/// Arguments of `:sort[!] [b][f][i][n][o][r][u][x] [/{pattern}/]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SortOptions {
    /// `!`: reverse the final order.
    pub reverse: bool,
    /// `i`: compare ignoring ASCII case.
    pub ignore_case: bool,
    /// `n`, `x`, `o`, `b`, or `f`.
    pub number: Option<SortNumber>,
    /// `u`: keep only the first of each run of equal lines.
    pub unique: bool,
    /// `/{pattern}/`; empty means the last search pattern.
    pub pattern: Option<ByteText>,
    /// `r`: sort on the matched text instead of what follows it.
    pub use_match: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum NumberKey {
    Missing,
    Integer(i128),
    Float(f64),
}

struct SortLine {
    index: usize,
    text: Vec<u8>,
    key: std::ops::Range<usize>,
    number: NumberKey,
}

fn lower(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().map(u8::to_ascii_lowercase).collect()
}

fn integer_key(key: &[u8], kind: SortNumber) -> NumberKey {
    let digit = |byte: u8| match kind {
        SortNumber::Hex => byte.is_ascii_hexdigit(),
        SortNumber::Octal => (b'0'..=b'7').contains(&byte),
        SortNumber::Binary => matches!(byte, b'0' | b'1'),
        _ => byte.is_ascii_digit(),
    };
    let Some(start) = key.iter().position(|&byte| digit(byte)) else {
        return NumberKey::Missing;
    };
    let negative = start > 0 && key[start - 1] == b'-';
    let mut rest = &key[start..];
    let radix = match kind {
        SortNumber::Hex => {
            if rest.len() > 2
                && rest[0] == b'0'
                && matches!(rest[1], b'x' | b'X')
                && rest[2].is_ascii_hexdigit()
            {
                rest = &rest[2..];
            }
            16
        }
        SortNumber::Binary => {
            if rest.len() > 2
                && rest[0] == b'0'
                && matches!(rest[1], b'b' | b'B')
                && matches!(rest[2], b'0' | b'1')
            {
                rest = &rest[2..];
            }
            2
        }
        SortNumber::Octal => 8,
        _ => 10,
    };
    let mut value: i128 = 0;
    for &byte in rest.iter().take_while(|&&byte| digit(byte)) {
        let digit = char::from(byte).to_digit(radix).expect("digit") as i128;
        value = value.saturating_mul(radix as i128).saturating_add(digit);
    }
    NumberKey::Integer(if negative { -value } else { value })
}

fn float_key(key: &[u8]) -> NumberKey {
    let text = String::from_utf8_lossy(key);
    let mut text = text.trim_start_matches([' ', '\t']);
    if let Some(rest) = text.strip_prefix('+') {
        text = rest.trim_start_matches([' ', '\t']);
    }
    if text.is_empty() {
        // An empty line sorts before any number.
        return NumberKey::Float(f64::MIN);
    }
    // strtod(): the longest prefix that parses, otherwise 0.
    let bytes = text.as_bytes();
    let mut end = 0;
    let mut best = 0.0;
    while end < bytes.len() && end < 64 {
        end += 1;
        if text.is_char_boundary(end)
            && let Ok(value) = text[..end].parse::<f64>()
        {
            best = value;
        }
    }
    NumberKey::Float(best)
}

fn compare_numbers(left: NumberKey, right: NumberKey) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    match (left, right) {
        (NumberKey::Missing, NumberKey::Missing) => Ordering::Equal,
        (NumberKey::Missing, _) => Ordering::Less,
        (_, NumberKey::Missing) => Ordering::Greater,
        (NumberKey::Integer(a), NumberKey::Integer(b)) => a.cmp(&b),
        (NumberKey::Float(a), NumberKey::Float(b)) => a.partial_cmp(&b).unwrap_or(Ordering::Equal),
        _ => Ordering::Equal,
    }
}

/// Columns a tab advances from virtual column `vcol`.
fn tab_advance(vcol: usize, tabstop: usize) -> usize {
    tabstop - vcol % tabstop
}

/// Vim's `:retab` on one line: `None` when nothing changes.
fn retab_line(
    text: &str,
    old_tabstop: usize,
    new_tabstop: usize,
    expandtab: bool,
    all: bool,
    width: impl Fn(char) -> usize,
) -> Option<String> {
    let mut output = String::with_capacity(text.len());
    let mut changed = false;
    let mut vcol = 0;
    let mut run_start = None::<(usize, usize)>;
    let mut got_tab = false;
    let mut spaces = 0;
    let mut chars = text.char_indices().peekable();
    loop {
        let next = chars.peek().copied();
        match next {
            Some((at, c @ (' ' | '\t'))) => {
                if run_start.is_none() {
                    run_start = Some((vcol, at));
                }
                if c == ' ' {
                    spaces += 1;
                    vcol += 1;
                } else {
                    got_tab = true;
                    vcol += tab_advance(vcol, old_tabstop);
                }
                chars.next();
                // Composing marks ride on the blank (Vim's mb_ptr2len) and
                // go with the run.
                while chars.next_if(|&(_, c)| rv_core::is_composing(c)).is_some() {}
                continue;
            }
            _ => {
                if let Some((start_vcol, start_byte)) = run_start.take() {
                    let end_byte = next.map_or(text.len(), |(at, _)| at);
                    let original = &text[start_byte..end_byte];
                    if got_tab || (all && spaces > 1) {
                        let length = vcol - start_vcol;
                        let mut pad = length;
                        let mut tabs = 0;
                        if !expandtab {
                            let first = new_tabstop - start_vcol % new_tabstop;
                            if pad >= first {
                                pad -= first;
                                tabs += 1;
                            }
                            tabs += pad / new_tabstop;
                            pad %= new_tabstop;
                        }
                        let replacement = "\t".repeat(tabs) + &" ".repeat(pad);
                        if replacement != original {
                            changed = true;
                        }
                        output.push_str(&replacement);
                    } else {
                        output.push_str(original);
                    }
                }
                got_tab = false;
                spaces = 0;
                let Some((_, c)) = next else { break };
                output.push(c);
                vcol += width(c);
                chars.next();
                // Composing marks take no column of their own.
                while let Some((_, mark)) = chars.next_if(|&(_, c)| rv_core::is_composing(c)) {
                    output.push(mark);
                }
            }
        }
    }
    changed.then_some(output)
}

impl Editor {
    fn ex_line_bytes(&self, line: usize) -> ByteText {
        let buffer = self.buffer();
        let start = buffer
            .pos_to_byte(Pos { line, byte: 0 })
            .expect("Ex line start");
        let length = buffer.line_content(line).expect("Ex line").len_bytes();
        buffer.byte_text(start..start + length)
    }

    /// Replaces lines `first..=last` with `lines` as one undoable change that
    /// keeps marks on their lines.
    fn replace_ex_lines(&mut self, first: usize, last: usize, lines: &[ByteText]) {
        let buffer = self.buffer();
        let start = buffer
            .pos_to_byte(Pos {
                line: first,
                byte: 0,
            })
            .expect("first replaced line");
        let end = buffer
            .pos_to_byte(Pos {
                line: last,
                byte: 0,
            })
            .expect("last replaced line")
            + buffer.line_content(last).expect("last line").len_bytes();
        let mut text = ByteText::default();
        for (index, line) in lines.iter().enumerate() {
            if index > 0 {
                text.push('\n');
            }
            text.push_text(line);
        }
        let cursor = self.windows[self.active_window].cursor;
        let deleted = last - first + 1;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![Edit {
                    range: start..end,
                    text,
                }],
                mark_policy: MarkPolicy::Filter {
                    at: first,
                    deleted,
                    inserted: lines.len(),
                    keep_marks: true,
                },
                undo_save: UndoSave::Save,
                cursor_before: cursor,
                cursor_after: Pos {
                    line: first,
                    byte: 0,
                },
            })
        });
        let id = self.windows[self.active_window].buffer;
        self.buffers[id].set_linewise_operation_marks(first, first + lines.len() - 1);
        self.buffers[id].set_change_mark(Pos {
            line: first,
            byte: 0,
        });
    }

    pub(super) fn first_non_blank(&mut self, line: usize) {
        self.set_cursor(Pos { line, byte: 0 });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
    }

    /// `:[range]sort`: sorts lines `first..=last` (default the whole buffer).
    pub fn sort_lines(
        &mut self,
        first: usize,
        last: usize,
        options: &SortOptions,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        if last <= first {
            return Ok(());
        }
        let regex = match &options.pattern {
            None => None,
            Some(pattern) => {
                let (pattern, magic) = if pattern.is_empty() {
                    (
                        self.search_pattern
                            .clone()
                            .ok_or("E35: No previous regular expression")?,
                        self.search_pattern_magic,
                    )
                } else {
                    (pattern.clone(), self.magic())
                };
                let regex = rv_regex::Regex::compile_text(
                    &pattern,
                    rv_regex::CompileOptions {
                        ignore_case: self.option("ignorecase") == Some(&OptionValue::Bool(true)),
                        smart_case: self.option("smartcase") == Some(&OptionValue::Bool(true)),
                        magic,
                        ..Default::default()
                    },
                )
                .map_err(|error| {
                    error
                        .native_message()
                        .map_or_else(|| error.to_string(), str::to_owned)
                })?;
                Some(regex)
            }
        };
        let mut lines = Vec::with_capacity(last - first + 1);
        for (index, line) in (first..=last).enumerate() {
            let text = self.ex_line_bytes(line);
            let bytes = text.to_bytes();
            let key = match &regex {
                None => 0..bytes.len(),
                Some(regex) => {
                    let empty = text.is_empty();
                    let snapshot =
                        rv_core::Buffer::with_empty_buffer(text.clone(), empty).snapshot();
                    let found = regex
                        .find(&snapshot, 0, None)
                        .map_err(|error| error.to_string())?;
                    match found {
                        Some(found) => {
                            // The match is reported in internal UTF-8 offsets.
                            let start = text.native_offset(found.range.start.min(text.len()));
                            let end = text.native_offset(found.range.end.min(text.len()));
                            if options.use_match {
                                start..end
                            } else {
                                end..bytes.len()
                            }
                        }
                        // Vim sorts lines without a match on an empty key.
                        None => 0..0,
                    }
                }
            };
            let number = match options.number {
                None => NumberKey::Missing,
                Some(SortNumber::Float) => float_key(&bytes[key.clone()]),
                Some(kind) => integer_key(&bytes[key.clone()], kind),
            };
            lines.push(SortLine {
                index,
                text: bytes,
                key,
                number,
            });
        }
        lines.sort_by(|left, right| {
            let order = if options.number.is_some() {
                compare_numbers(left.number, right.number)
            } else if options.ignore_case {
                lower(&left.text[left.key.clone()]).cmp(&lower(&right.text[right.key.clone()]))
            } else {
                left.text[left.key.clone()].cmp(&right.text[right.key.clone()])
            };
            order.then(left.index.cmp(&right.index))
        });
        if options.reverse {
            lines.reverse();
        }
        let original_count = lines.len();
        if options.unique {
            lines.dedup_by(|current, previous| {
                if options.ignore_case {
                    lower(&current.text) == lower(&previous.text)
                } else {
                    current.text == previous.text
                }
            });
        }
        let deleted = original_count - lines.len();
        let unchanged = deleted == 0 && lines.iter().enumerate().all(|(at, line)| line.index == at);
        if !unchanged {
            let replacement: Vec<ByteText> = lines
                .iter()
                .map(|line| ByteText::from_bytes(&line.text))
                .collect();
            self.replace_ex_lines(first, last, &replacement);
        } else {
            // Vim rewrites the lines even when their order holds: undo then
            // returns the cursor, though nothing changed.
            let cursor = self.windows[self.active_window].cursor;
            self.with_context_marks(|buffer| {
                buffer.close_undo_group();
                buffer.save_undo_lines(first, last - first + 1, cursor);
            });
        }
        self.first_non_blank(first);
        if deleted as i64 > self.int_option("report") {
            self.report_text_cursor_message(if deleted == 1 {
                "1 line less".to_owned()
            } else {
                format!("{deleted} fewer lines")
            });
        }
        Ok(())
    }

    /// `:[range]join[!]`: joins `first..=last` (at least two lines).
    pub fn join_lines(&mut self, first: usize, last: usize, spaces: bool) -> Result<(), String> {
        self.ensure_modifiable()?;
        let count = last.saturating_sub(first) + 1;
        // Vim's ex_join moves to the first line keeping the column, which
        // undo restores.
        let column = self.windows[self.active_window].cursor.byte;
        let content = self.buffer().line_content(first).expect("joined line");
        let byte = if column >= content.len_bytes() {
            content.previous_boundary(content.len_bytes()).unwrap_or(0)
        } else {
            content.previous_boundary(column + 1).unwrap_or(0)
        };
        self.set_cursor(Pos { line: first, byte });
        if count < 2 {
            return Ok(());
        }
        self.join_normal(spaces, Some(u32::try_from(count).unwrap_or(u32::MAX)));
        self.first_non_blank(first);
        Ok(())
    }

    /// `:[range]>` and `:[range]<`, `amount` being the number of `>`/`<`.
    pub fn shift_lines_ex(
        &mut self,
        first: usize,
        last: usize,
        left: bool,
        amount: u32,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        // ex_operators(): the jump list and undo see the first line.
        self.set_pcmark();
        self.first_non_blank(first);
        self.shift_lines(
            left,
            rv_core::Pos {
                line: first,
                byte: 0,
            },
            last,
            amount,
        );
        self.first_non_blank(last);
        Ok(())
    }

    /// Align inclusive zero-based lines using unwrapped display columns.
    pub fn align_lines(
        &mut self,
        first: usize,
        last: usize,
        alignment: Alignment,
        width: Option<u16>,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        let width = match (alignment, width) {
            (Alignment::Left, width) => usize::from(width.unwrap_or(0)),
            (_, Some(n)) if n > 0 => usize::from(n),
            _ => match self.int_option("textwidth") {
                0 => 80,
                n => u16::try_from(n)
                    .map(usize::from)
                    .map_err(|_| "E475: Invalid argument: textwidth")?,
            },
        };
        let metrics = crate::TextMetrics {
            tabstop: self.tabstop(),
            ambiwidth: self.ambiwidth(),
            ..Default::default()
        };
        let cursor = self.windows[self.active_window].cursor;
        self.with_context_marks(|buffer| buffer.save_undo_lines(first, last - first + 1, cursor));
        for index in first..=last {
            let indent = if alignment == Alignment::Left {
                width
            } else {
                let line = self.buffer().line_content(index).expect("addressed line");
                let mut column = 0;
                let mut leading = 0;
                let mut end = 0;
                let mut first_tab = None;
                for (byte, g) in line.graphemes() {
                    let blank = matches!(g.as_ref(), " " | "\t");
                    if g == "\t" && end > 0 {
                        first_tab.get_or_insert(column);
                    }
                    column += metrics.cells(line, byte, &g, column).width;
                    if !blank {
                        end = column;
                    } else if end == 0 {
                        leading = column;
                    }
                }
                if end == 0 {
                    continue;
                }
                let content_width = end - leading;
                if alignment == Alignment::Center {
                    width.saturating_sub(content_width) / 2
                } else if let Some(tab) = first_tab.filter(|&tab| tab < end) {
                    // Moving the first internal tab across a stop shifts the
                    // entire suffix by one tabstop, including subsequent tabs.
                    let stop = metrics.tabstop.get();
                    let prefix = tab - leading;
                    let end_at_zero = end - (tab / stop - prefix / stop) * stop;
                    if end_at_zero > width {
                        0
                    } else {
                        (width - end_at_zero) / stop * stop + stop - 1 - prefix % stop
                    }
                } else {
                    width.saturating_sub(content_width)
                }
            };
            self.set_line_indent(index, indent);
        }
        self.first_non_blank(cursor.line);
        Ok(())
    }

    /// `:[range]retab[!] [new_tabstop]`.
    pub fn retab_lines(
        &mut self,
        first: usize,
        last: usize,
        new_tabstop: Option<usize>,
        all: bool,
    ) -> Result<(), String> {
        self.ensure_modifiable()?;
        let old_tabstop = self.tab_width().max(1);
        let new_tabstop = new_tabstop.filter(|&ts| ts > 0).unwrap_or(old_tabstop);
        let expandtab = self.bool_option("expandtab");
        let ambiwidth = self.ambiwidth();
        // Like Vim, save and rewrite each changed line on its own, so undo
        // returns to the first changed line.
        let mut changed = false;
        for line in first..=last {
            let text = self.ex_line_bytes(line);
            if text.has_raw_bytes() {
                continue;
            }
            let Some(converted) = retab_line(
                text.as_str(),
                old_tabstop,
                new_tabstop,
                expandtab,
                all,
                |c| {
                    let mut buffer = [0; 4];
                    ambiwidth.width(c.encode_utf8(&mut buffer)).max(1)
                },
            ) else {
                continue;
            };
            let cursor = self.windows[self.active_window].cursor;
            self.with_context_marks(|buffer| buffer.save_undo_lines(line, 1, cursor));
            self.replace_in_line(
                line,
                0,
                text.len(),
                &ByteText::from(converted),
                UndoSave::Continue,
            );
            changed = true;
        }
        if changed {
            let cursor = self.windows[self.active_window].cursor;
            let line = cursor.line.min(self.buffer().line_count() - 1);
            self.first_non_blank(line);
        }
        if new_tabstop != old_tabstop {
            self.set_option("tabstop", OptionValue::Int(new_tabstop as i64))?;
        }
        Ok(())
    }

    /// `:nohlsearch`: hides search highlighting until the next search.
    pub fn suppress_search_highlights(&mut self) -> Vec<Effect> {
        self.hlsearch_suppressed = true;
        if self.search_highlights.take().is_some() {
            vec![Effect::CancelSearchHighlights]
        } else {
            Vec::new()
        }
    }

    /// Whether `:nohlsearch` is in effect.
    pub fn search_highlights_suppressed(&self) -> bool {
        self.hlsearch_suppressed
    }

    pub(crate) fn resume_search_highlights(&mut self) {
        self.hlsearch_suppressed = false;
    }

    /// Display of a register or mark text: control characters as `^X`,
    /// truncated to `room` cells.
    fn listing_text(&self, bytes: &[u8], room: usize) -> Vec<u8> {
        let mut output = Vec::new();
        let mut width = 0;
        let mut at = 0;
        while at < bytes.len() {
            let (_, length) = crate::native_message::decode_native_character(&bytes[at..]);
            let piece = &bytes[at..at + length];
            let shown: Vec<u8> = match piece {
                [byte] if *byte < 0x20 || *byte == 0x7f => vec![b'^', byte ^ 0x40],
                _ => piece.to_vec(),
            };
            let cells = self
                .ambiwidth()
                .width(crate::format_native_message(&shown, false).display());
            if width + cells > room {
                break;
            }
            width += cells;
            output.extend(shown);
            at += length;
        }
        output
    }

    /// `:registers [names]` (also `:display`).
    pub fn show_registers(&mut self, names: &str, output: &mut Vec<MessageLine>) {
        let initial = output.len();
        let wanted = |name: char| {
            names.is_empty() || names.contains(name) || names.contains(name.to_ascii_uppercase())
        };
        self.push_listing_echo(output);
        output.push("Type Name Content".to_owned().into());
        let room = usize::from(self.cols).saturating_sub(10).max(1);
        for name in "\"0123456789abcdefghijklmnopqrstuvwxyz-*+.:%#/".chars() {
            if !wanted(name) {
                continue;
            }
            let Some(register) = crate::RegisterName::new(name).and_then(|reg| self.register(reg))
            else {
                continue;
            };
            if register.text.is_empty() {
                continue;
            }
            let kind = match register.kind {
                crate::RegisterKind::Charwise => 'c',
                crate::RegisterKind::Linewise => 'l',
                crate::RegisterKind::Blockwise { .. } => 'b',
            };
            let mut line = format!("  {kind}  \"{name}   ").into_bytes();
            line.extend(self.listing_text(&register.text.to_bytes(), room));
            output.push(crate::format_native_message(&line, false));
        }
        self.show_print_output(output.clone(), self.cursor(), initial != 0);
    }

    /// `:marks [names]`.
    pub fn show_marks(&mut self, names: &str, output: &mut Vec<MessageLine>) -> Result<(), String> {
        let initial = output.len();
        let wanted = |name: char| names.is_empty() || names.contains(name);
        let mut rows = Vec::new();
        let room = usize::from(self.cols).saturating_sub(18).max(1);
        let current = self.windows[self.active_window].buffer;
        for name in "'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ\"[]^.<>".chars() {
            if !wanted(name) {
                continue;
            }
            let (pos, text) = if name.is_ascii_uppercase() {
                match self.file_marks.get(&name).copied() {
                    Some(crate::marks::FileMark::InBuffer(id)) => {
                        let Some(pos) = self.buffers.get(id).and_then(|buffer| buffer.mark(name))
                        else {
                            continue;
                        };
                        if id == current {
                            (pos, self.mark_line_text(pos.line, room))
                        } else {
                            let path = self
                                .buffer_number(id)
                                .and_then(|number| self.buffer_name_by_number(number));
                            let name = self.format_status_file_name(path);
                            (pos, name.as_encoded_bytes().to_vec())
                        }
                    }
                    Some(crate::marks::FileMark::RemovedBuffer { number, position }) => {
                        let path = self.buffer_name_by_number(number);
                        let name = self.format_status_file_name(path);
                        (
                            Pos {
                                line: position.line,
                                byte: position.column,
                            },
                            name.as_encoded_bytes().to_vec(),
                        )
                    }
                    None => continue,
                }
            } else {
                let Some(pos) = self.mark(name) else {
                    continue;
                };
                if pos.line >= self.buffer().line_count() {
                    continue;
                }
                (pos, self.mark_line_text(pos.line, room))
            };
            let column = if name.is_ascii_uppercase() {
                pos.byte
            } else {
                self.buffer().native_byte_column(pos).unwrap_or(pos.byte)
            };
            let mut line = format!(" {name} {:6} {:4} ", pos.line + 1, column).into_bytes();
            line.extend(text);
            rows.push(crate::format_native_message(&line, false));
        }
        if rows.is_empty() {
            return Err(if names.is_empty() {
                "E283: No marks matching \"\"".to_owned()
            } else {
                format!("E283: No marks matching \"{names}\"")
            });
        }
        self.push_listing_echo(output);
        output.push("mark line  col file/text".to_owned().into());
        output.extend(rows);
        self.show_print_output(output.clone(), self.cursor(), initial != 0);
        Ok(())
    }

    fn mark_line_text(&self, line: usize, room: usize) -> Vec<u8> {
        let bytes = self.ex_line_bytes(line).to_bytes();
        let start = bytes
            .iter()
            .position(|byte| !matches!(byte, b' ' | b'\t'))
            .unwrap_or(bytes.len());
        self.listing_text(&bytes[start..], room)
    }

    /// `:delmarks {marks}` and `:delmarks!`.
    pub fn delete_marks(&mut self, arguments: &str, all_lowercase: bool) -> Result<(), String> {
        let arguments = arguments.trim();
        if all_lowercase {
            if !arguments.is_empty() {
                return Err("E474: Invalid argument".into());
            }
            let id = self.windows[self.active_window].buffer;
            for name in 'a'..='z' {
                self.buffers[id].remove_mark(name);
            }
            return Ok(());
        }
        if arguments.is_empty() {
            return Err("E471: Argument required".into());
        }
        let chars: Vec<char> = arguments.chars().collect();
        let mut names = Vec::new();
        let mut at = 0;
        while at < chars.len() {
            let c = chars[at];
            if c == ' ' || c == '\t' {
                at += 1;
                continue;
            }
            if at + 2 < chars.len() && chars[at + 1] == '-' {
                let end = chars[at + 2];
                let valid = (c.is_ascii_lowercase() && end.is_ascii_lowercase())
                    || (c.is_ascii_uppercase() && end.is_ascii_uppercase())
                    || (c.is_ascii_digit() && end.is_ascii_digit());
                if !valid || end < c {
                    return Err(format!("E475: Invalid argument: {arguments}"));
                }
                names.extend(c..=end);
                at += 3;
                continue;
            }
            if !(c.is_ascii_alphanumeric() || "\"^.[]<>".contains(c)) {
                return Err(format!("E475: Invalid argument: {arguments}"));
            }
            names.push(c);
            at += 1;
        }
        let id = self.windows[self.active_window].buffer;
        for name in names {
            if name.is_ascii_uppercase() || name.is_ascii_digit() {
                if let Some(crate::marks::FileMark::InBuffer(owner)) = self.file_marks.remove(&name)
                    && let Some(buffer) = self.buffers.get_mut(owner)
                {
                    buffer.remove_mark(name);
                }
            } else {
                self.buffers[id].remove_mark(name);
            }
        }
        Ok(())
    }

    /// `:[line]mark {a-zA-Z'}` and `:k{a-zA-Z'}`: sets a mark on `line`
    /// (0-based), column 0.
    pub fn set_line_mark(&mut self, name: &str, line: usize) -> Result<(), String> {
        let name = name.trim();
        let mut chars = name.chars();
        let Some(mark) = chars.next() else {
            return Err("E471: Argument required".into());
        };
        if chars.next().is_some() {
            return Err("E488: Trailing characters".into());
        }
        if !(mark.is_ascii_alphabetic() || matches!(mark, '\'' | '`')) {
            return Err("E191: Argument must be a letter or forward/backward quote".into());
        }
        // ex_mark(): the first non-blank of the line.
        let line = line.min(self.buffer().line_count() - 1);
        let cursor = self.windows[self.active_window].cursor;
        let context = self.windows[self.active_window].context_marks;
        self.first_non_blank(line);
        let pos = self.windows[self.active_window].cursor;
        self.set_cursor(cursor);
        self.windows[self.active_window].context_marks = context;
        self.set_mark(mark, pos);
        Ok(())
    }

    /// Buffer numbers in the buffer list (`:bnext` and friends), ascending.
    pub fn listed_buffer_numbers(&self) -> Vec<u32> {
        let mut numbers: Vec<u32> = self
            .buffer_numbers
            .iter()
            .filter(|(id, _)| !self.unlisted_buffers.contains(id))
            .map(|(_, &number)| number)
            .collect();
        numbers.sort_unstable();
        numbers
    }

    /// Puts a buffer back in the list, as `:buffer N` does in Vim.
    pub fn relist_buffer(&mut self, id: BufferId) {
        self.unlisted_buffers.remove(&id);
    }

    /// `:ls`, `:buffers`, `:files`; `all` (the `!` form) includes unlisted
    /// buffers.
    pub fn show_buffers(&mut self, all: bool, output: &mut Vec<MessageLine>) {
        self.show_buffers_filtered(all, "", output);
    }

    pub fn show_buffers_filtered(&mut self, all: bool, flags: &str, output: &mut Vec<MessageLine>) {
        let initial = output.len();
        let pane = &self.windows[self.active_window];
        let (current, alternate) = (pane.buffer, pane.alternate);
        let mut entries: Vec<(u32, BufferId)> = self
            .buffer_numbers
            .iter()
            .filter(|(id, _)| all || flags.contains('u') || !self.unlisted_buffers.contains(id))
            .map(|(&id, &number)| (number, id))
            .collect();
        entries.sort_unstable();
        for (number, id) in entries {
            let listed = if self.unlisted_buffers.contains(&id) {
                'u'
            } else {
                ' '
            };
            let which = if id == current {
                '%'
            } else if alternate == Some(id) {
                '#'
            } else {
                ' '
            };
            let shown = self.windows.values().any(|pane| pane.buffer == id);
            let loaded = id == current
                || shown
                || self.files.contains_key(&id)
                || (self.buffers[id].version() != 0 && !self.buffers[id].is_empty_buffer());
            let state = if !loaded {
                ' '
            } else if shown {
                'a'
            } else {
                'h'
            };
            let options = self.buffer_options.get(&id);
            let flag = |name: &str| {
                options.and_then(|values| values.get(name)) == Some(&OptionValue::Bool(true))
            };
            let locked = options.is_some() && !flag("modifiable");
            let readonly = flag("readonly");
            let modified = self.buffer_is_modified(id);
            if !flags.bytes().all(|flag| match flag {
                b'%' => which == '%',
                b'#' => which == '#',
                b'a' => state == 'a',
                b'h' => state == 'h',
                b'-' => locked,
                b'=' => readonly,
                b'+' => modified,
                b'u' => listed == 'u',
                b'R' | b'F' | b'?' | b'x' => false,
                _ => true,
            }) {
                continue;
            }
            let protection = if locked {
                '-'
            } else if readonly {
                '='
            } else {
                ' '
            };
            let changed = if modified { '+' } else { ' ' };
            let path = self.buffer_name_by_number(number);
            let name = path.map_or_else(
                || b"[No Name]".to_vec(),
                |path| {
                    self.format_status_file_name(Some(path))
                        .as_encoded_bytes()
                        .to_vec()
                },
            );
            let mut line =
                format!("{number:3}{listed}{which}{state}{protection}{changed} \"").into_bytes();
            line.extend(name);
            line.push(b'"');
            let width = self
                .ambiwidth()
                .width(crate::format_native_message(&line, false).display());
            line.extend(std::iter::repeat_n(
                b' ',
                40usize.saturating_sub(width).max(1),
            ));
            let cursor_line = if id == current {
                self.cursor().0 + 1
            } else {
                pane_position(&self.windows[self.active_window], id)
                    .or_else(|| self.buffers[id].mark('"'))
                    .or_else(|| {
                        self.initial_buffer_lines
                            .get(&id)
                            .map(|&line| Pos { line, byte: 0 })
                    })
                    .map_or(if loaded { 1 } else { 0 }, |pos| pos.line + 1)
            };
            line.extend(format!("line {cursor_line}").into_bytes());
            // buflist_list() starts every entry with a line break.
            if output.len() == initial {
                self.push_listing_echo(output);
            }
            output.push(crate::format_native_message(&line, false));
        }
        if output.len() != initial {
            self.show_print_output(output.clone(), self.cursor(), initial != 0);
        }
    }

    fn buffer_windows(&self, id: BufferId) -> Vec<WindowId> {
        self.windows
            .iter()
            .filter(|(_, pane)| pane.buffer == id)
            .map(|(window, _)| window)
            .collect()
    }

    /// `:bdelete[!]`: unlists `target` and unloads it, closing the other
    /// windows of the current tab page that show it and showing another
    /// buffer in the current window.
    pub fn delete_buffer(&mut self, target: BufferId, force: bool) -> Result<Vec<Effect>, String> {
        let number = self
            .buffer_number(target)
            .ok_or("E516: No buffers were deleted")?;
        if self.pending_load.is_some() || self.pending_save.is_some() {
            return Err("ファイルのI/O完了をお待ちください".into());
        }
        if !force && self.buffer_is_modified(target) {
            return Err(format!(
                "E89: No write since last change for buffer {number} (add ! to override)"
            ));
        }
        let tab_windows: Vec<WindowId> =
            self.window_areas().iter().map(|area| area.window).collect();
        let elsewhere = self
            .buffer_windows(target)
            .into_iter()
            .any(|window| !tab_windows.contains(&window));
        if elsewhere {
            return Err(format!(
                "E89: Buffer {number} is shown in another tab page; close it there first"
            ));
        }
        for window in self.buffer_windows(target) {
            if window != self.active_window && self.windows.len() > 1 {
                self.close_window_with(window, false);
            }
        }
        self.unlisted_buffers.insert(target);
        let mut effects = Vec::new();
        if self.windows[self.active_window].buffer == target {
            let alternate = self.windows[self.active_window]
                .alternate
                .filter(|id| *id != target && !self.unlisted_buffers.contains(id));
            let mut candidates: Vec<(u32, BufferId)> = self
                .buffer_numbers
                .iter()
                .filter(|(id, _)| **id != target && !self.unlisted_buffers.contains(id))
                .map(|(&id, &number)| (number, id))
                .collect();
            candidates.sort_unstable();
            // Vim prefers the alternate buffer, then the next one in the list.
            let next = candidates
                .iter()
                .find(|(other, _)| *other > number)
                .or_else(|| candidates.last())
                .map(|&(_, id)| id);
            let replacement = alternate.or(next);
            match replacement {
                Some(next) => {
                    // Entering another buffer never refuses on changes; a
                    // forced delete abandons them below.
                    let result = self.enter_buffer(next, crate::ExSilence::Inherit);
                    effects = result.inspect_err(|_| {
                        self.unlisted_buffers.remove(&target);
                    })?;
                    if self.windows[self.active_window].buffer != target {
                        self.windows[self.active_window].alternate = None;
                    }
                }
                None => {
                    // Nothing else to show: start an empty buffer, as Vim does.
                    effects = self.execute_empty_file(true).inspect_err(|_| {
                        self.unlisted_buffers.remove(&target);
                    })?;
                    if self.windows[self.active_window].buffer == target {
                        // An empty unnamed buffer is reused rather than
                        // replaced: it stays, listed, as in Vim.
                        self.unlisted_buffers.remove(&target);
                        return Ok(effects);
                    }
                }
            }
        }
        if self.buffer_windows(target).is_empty() {
            self.unload_buffer(target);
        } else {
            self.pending_buffer_delete = Some(target);
        }
        for pane in self.windows.values_mut() {
            if pane.alternate == Some(target) {
                pane.alternate = None;
            }
        }
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Ok(effects)
    }

    /// Finishes a `:bdelete` whose replacement buffer loaded asynchronously.
    pub(crate) fn finish_pending_buffer_delete(&mut self) {
        if self.pending_load.is_some() {
            return;
        }
        if let Some(target) = self.pending_buffer_delete
            && self.buffers.contains_key(target)
            && self.buffer_windows(target).is_empty()
        {
            self.pending_buffer_delete = None;
            self.unload_buffer(target);
        } else if self
            .pending_buffer_delete
            .is_some_and(|target| !self.buffers.contains_key(target))
        {
            self.pending_buffer_delete = None;
        }
    }

    /// `:qall[!]`: quits unless a buffer has unsaved changes.
    pub fn quit_all(&mut self, force: bool) -> Result<Vec<Effect>, String> {
        if !force {
            let mut changed: Vec<(u32, BufferId)> = self
                .buffer_numbers
                .iter()
                .filter(|(id, _)| self.buffer_is_modified(**id))
                .map(|(&id, &number)| (number, id))
                .collect();
            changed.sort_unstable();
            let current = self.windows[self.active_window].buffer;
            if let Some(&(number, id)) = changed
                .iter()
                .find(|(_, id)| *id == current)
                .or_else(|| changed.first())
            {
                let message = if id == current {
                    crate::saving::NO_WRITE_SINCE_LAST_CHANGE.to_owned()
                } else {
                    let path = self.buffer_name_by_number(number);
                    let name = path.map_or_else(
                        || "[No Name]".to_owned(),
                        |path| {
                            self.format_status_file_name(Some(path))
                                .to_string_lossy()
                                .into_owned()
                        },
                    );
                    format!("E162: No write since last change for buffer \"{name}\"")
                };
                return Err(message);
            }
        }
        Ok(vec![Effect::Quit])
    }

    /// Removes `window` from the current tab page; its buffer is unloaded
    /// only when no other window shows it, 'hidden' is off, and it is not
    /// modified (a forced close leaves a modified buffer hidden).
    pub(super) fn close_window_with(&mut self, window: WindowId, _force: bool) -> Vec<Effect> {
        let buffer = self.windows[window].buffer;
        let unload = !self.keep_hidden_buffers() && !self.buffer_is_modified(buffer);
        self.remove_window(window, unload)
    }

    fn window_needs_write(&self, window: WindowId, closing: &[WindowId]) -> bool {
        let buffer = self.windows[window].buffer;
        self.buffer_is_modified(buffer)
            && !self.keep_hidden_buffers()
            && !self
                .windows
                .iter()
                .any(|(other, pane)| pane.buffer == buffer && !closing.contains(&other))
    }

    /// `:close[!]`: closes the current window unless it is the last one.
    pub fn close_window(&mut self, force: bool) -> Result<Vec<Effect>, String> {
        if self.windows.len() == 1 {
            return Err("E444: Cannot close last window".into());
        }
        let window = self.active_window;
        if !force && self.window_needs_write(window, &[window]) {
            return Err(self.unsaved_file_change_error());
        }
        Ok(self.close_window_with(window, force))
    }

    /// `:only[!]`: closes every other window of the current tab page.
    pub fn only_window(&mut self, force: bool) -> Result<(), String> {
        let others: Vec<WindowId> = self
            .window_areas()
            .iter()
            .map(|area| area.window)
            .filter(|window| *window != self.active_window)
            .collect();
        let mut kept = false;
        for window in others.iter().copied() {
            if !force && self.window_needs_write(window, &others) {
                kept = true;
                continue;
            }
            self.close_window_with(window, force);
        }
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        if kept {
            return Err("E445: Other window contains changes".into());
        }
        Ok(())
    }

    /// `:tabclose[!]`: closes the current tab page.
    pub fn close_tab(&mut self, force: bool) -> Result<(), String> {
        self.close_tab_at(self.active_tab, force)
    }

    pub fn close_tab_at(&mut self, index: usize, force: bool) -> Result<(), String> {
        if index >= self.tabs.len() {
            return Err("E16: Invalid range".into());
        }
        if self.tabs.len() == 1 {
            return Err("E784: Cannot close last tab page".into());
        }
        let windows: Vec<WindowId> = self
            .tab_window_areas(index)
            .iter()
            .map(|area| area.window)
            .collect();
        if !force
            && windows
                .iter()
                .any(|&window| self.window_needs_write(window, &windows))
        {
            return Err(self.unsaved_file_change_error());
        }
        let previous_tab_line = self.tab_line_rows();
        let active = index == self.active_tab;
        if !active {
            self.tabs[self.active_tab].window = self.active_window;
        }
        self.tabs.remove(index);
        if active {
            self.previous_tab = None;
            self.active_tab = index.min(self.tabs.len() - 1);
        } else if index < self.active_tab {
            self.active_tab -= 1;
        }
        let hidden = self.keep_hidden_buffers();
        for window in windows {
            let pane = self.windows.remove(window).expect("closed tab window");
            let buffer = pane.buffer;
            if !hidden
                && !self.buffer_is_modified(buffer)
                && !self.windows.values().any(|other| other.buffer == buffer)
            {
                self.unload_buffer(buffer);
            }
        }
        if active {
            let next = self.tabs[self.active_tab].window;
            self.active_window = next;
            self.clamp_active_window_cursor();
            self.note_buffer_used(self.windows[next].buffer);
        }
        self.update_tab_line(previous_tab_line);
        if active {
            self.reset_active_tab_scroll();
        }
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Ok(())
    }

    /// `:tabonly[!]`: closes every other tab page.
    pub fn only_tab(&mut self, force: bool) -> Result<(), String> {
        let mut index = 0;
        let mut kept = false;
        while index < self.tabs.len() {
            if index == self.active_tab {
                index += 1;
                continue;
            }
            match self.close_tab_at(index, force) {
                Ok(()) => {}
                Err(_) => {
                    kept = true;
                    index += 1;
                }
            }
        }
        if kept {
            self.clear_message();
            return Err(crate::saving::NO_WRITE_SINCE_LAST_CHANGE.into());
        }
        Ok(())
    }
}

fn pane_position(pane: &crate::Window, id: BufferId) -> Option<Pos> {
    pane.buffer_positions.get(&id).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn retab(text: &str, old: usize, new: usize, et: bool, all: bool) -> String {
        retab_line(text, old, new, et, all, |_| 1).unwrap_or_else(|| text.to_owned())
    }

    #[test]
    fn retab_converts_tabs_and_space_runs() {
        assert_eq!(retab("\tx", 8, 4, false, false), "\t\tx");
        assert_eq!(retab("\tx", 8, 8, true, false), "        x");
        assert_eq!(retab("        x", 8, 8, false, false), "        x");
        assert_eq!(retab("        x", 8, 8, false, true), "\tx");
        assert_eq!(retab("a \tb", 8, 4, false, false), "a\t\tb");
        assert_eq!(retab("x\t", 8, 8, true, false), "x       ");
    }

    #[test]
    fn integer_keys_follow_vim() {
        assert_eq!(
            integer_key(b"a-12b", SortNumber::Decimal),
            NumberKey::Integer(-12)
        );
        assert_eq!(integer_key(b"x", SortNumber::Decimal), NumberKey::Missing);
        assert_eq!(
            integer_key(b"0x1F", SortNumber::Hex),
            NumberKey::Integer(31)
        );
        assert_eq!(integer_key(b"ff", SortNumber::Hex), NumberKey::Integer(255));
        assert_eq!(
            integer_key(b"0b101", SortNumber::Binary),
            NumberKey::Integer(5)
        );
        assert_eq!(float_key(b" +1.5e1x"), NumberKey::Float(15.0));
        assert_eq!(float_key(b""), NumberKey::Float(f64::MIN));
    }
}
