//! Everyday editing commands beyond the M1/M2 stage table: the `>` and `<`
//! operators (Vim's `op_shift`/`shift_line`), `Ctrl-A`/`Ctrl-X`
//! (`do_addsub`), `gv`, `gi`, and the Visual mode `o`, `J`, `r` and `p`.
use crate::visual::VisualKind;
use crate::{Editor, Mode, OptionValue, Register, RegisterKind, RegisterName};
use rv_core::{Pos, Transaction};

/// Indent width of a line's leading blanks with `tabstop`.
pub(crate) fn indent_width(text: &str, tabstop: usize) -> usize {
    indent_width_chars(text.chars(), tabstop)
}

pub(crate) fn indent_width_chars(chars: impl Iterator<Item = char>, tabstop: usize) -> usize {
    let mut width = 0;
    for c in chars {
        match c {
            ' ' => width += 1,
            '\t' => width += tabstop - width % tabstop,
            _ => break,
        }
    }
    width
}

/// Leading blank bytes of a line.
pub(crate) fn indent_bytes(text: &str) -> usize {
    text.bytes()
        .take_while(|byte| matches!(byte, b' ' | b'\t'))
        .count()
}

/// The blanks Vim's `set_indent` writes for `width` columns.
pub(crate) fn indent_string(width: usize, tabstop: usize, expandtab: bool) -> String {
    if expandtab {
        " ".repeat(width)
    } else {
        let mut text = "\t".repeat(width / tabstop);
        text.push_str(&" ".repeat(width % tabstop));
        text
    }
}

impl Editor {
    /// Replaces bytes `begin..finish` of `line` by `text`, as one whole-line
    /// edit that keeps marks on the line (Vim's in-place line replacement).
    pub(crate) fn replace_in_line(
        &mut self,
        line: usize,
        begin: usize,
        finish: usize,
        text: &rv_core::ByteText,
        undo_save: rv_core::UndoSave,
    ) {
        let start = self
            .buffer()
            .pos_to_byte(Pos { line, byte: 0 })
            .expect("replaced line");
        let length = self
            .buffer()
            .line_content(line)
            .expect("replaced line")
            .len_bytes();
        let old = self.buffer().byte_text(start..start + length);
        let mut new = old.slice(0..begin);
        new.push_text(text);
        new.push_text(&old.slice(finish..length));
        let cursor = self.windows[self.active_window].cursor;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![rv_core::Edit {
                    range: start..start + length,
                    text: new,
                }],
                mark_policy: rv_core::MarkPolicy::Substitute,
                undo_save,
                cursor_before: cursor,
                cursor_after: cursor,
            })
        });
    }

    pub(crate) fn int_option(&self, name: &str) -> i64 {
        match self.option(name) {
            Some(OptionValue::Int(value)) => *value,
            _ => 0,
        }
    }

    pub(crate) fn bool_option(&self, name: &str) -> bool {
        matches!(self.option(name), Some(OptionValue::Bool(true)))
    }

    pub(crate) fn tab_width(&self) -> usize {
        self.tabstop().get()
    }

    /// `shiftwidth`, or `tabstop` when it is zero (Vim's `get_sw_value`).
    pub(crate) fn shift_width(&self) -> usize {
        match self.int_option("shiftwidth") {
            0 => self.tab_width(),
            width => width.max(1) as usize,
        }
    }

    pub(crate) fn line_string(&self, line: usize) -> String {
        let mut text = self.buffer().line(line).unwrap_or_default();
        if text.ends_with('\n') {
            text.pop();
        }
        text
    }

    /// Replaces the leading blanks of `line` with `width` columns of indent;
    /// returns the change in byte length, or `None` when nothing changed.
    pub(crate) fn set_line_indent(&mut self, line: usize, width: usize) -> Option<isize> {
        let text = self.line_string(line);
        let old = indent_bytes(&text);
        let new = indent_string(width, self.tab_width(), self.bool_option("expandtab"));
        if text[..old] == new {
            return None;
        }
        let delta = new.len() as isize - old as isize;
        self.replace_in_line(line, 0, old, &new.into(), rv_core::UndoSave::Continue);
        Some(delta)
    }

    /// Vim's `op_shift(oap, TRUE, amount)` over `start.line..=last`, `start`
    /// being `oap->start`, which becomes the '[ mark with its column.
    pub(super) fn shift_lines(&mut self, left: bool, start: Pos, last: usize, amount: u32) {
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        let first = start.line;
        let start_column = self.buffer().native_byte_column(start).unwrap_or(0);
        // op_shift() saves the lines for undo with the cursor where the
        // caller left it: on oap->start for an operator, on the first
        // non-blank of the first line for `:>`.
        let cursor = self.windows[self.active_window].cursor;
        self.with_context_marks(|buffer| buffer.save_undo_lines(first, last - first + 1, cursor));
        let width = self.shift_width();
        let round = self.bool_option("shiftround");
        let amount = amount as usize;
        let mut replacements = Vec::new();
        let tabstop = self.tab_width();
        let expandtab = self.bool_option("expandtab");
        for line in first..=last {
            let content = self.buffer().line_text(line).expect("shifted line");
            if content.is_empty() {
                continue;
            }
            let text = content.as_str();
            let count = indent_width(text, tabstop);
            let new = if round {
                let mut steps = count / width;
                let mut amount = amount;
                if !count.is_multiple_of(width) && left {
                    amount -= 1;
                }
                if left {
                    steps = steps.saturating_sub(amount);
                } else {
                    steps += amount;
                }
                steps * width
            } else if left {
                count.saturating_sub(width * amount)
            } else {
                count + width * amount
            };
            // set_line_indent() on each row, read from one copy of the line.
            let old = indent_bytes(text);
            let indent = indent_string(new, tabstop, expandtab);
            if text[..old] == indent {
                continue;
            }
            let mut replaced = rv_core::ByteText::from(indent);
            replaced.push_text(&content.slice(old..content.len()));
            replacements.push(rv_core::LineReplacement {
                line,
                text: replaced,
                cursor_after: cursor,
            });
        }
        // Each row's new indent depends only on that row, so the rows apply as
        // one batch equal to set_line_indent() on each.
        self.with_context_marks(|buffer| {
            buffer.apply_line_replacements(replacements, rv_core::UndoSave::Continue, cursor)
        });
        let id = self.windows[self.active_window].buffer;
        // b_op_end.col is STRLEN() - 1: the last byte of the line, which is
        // inside a multibyte character.
        let end_text = self.buffer().line_content(last).expect("shifted line");
        let end_column = self
            .buffer()
            .native_byte_column(Pos {
                line: last,
                byte: end_text.len_bytes(),
            })
            .unwrap_or(0)
            .saturating_sub(1);
        self.buffers[id].set_native_operation_marks(
            Pos {
                line: first,
                byte: start_column,
            },
            Pos {
                line: last,
                byte: end_column,
            },
        );
        self.buffers[id].set_change_mark(Pos {
            line: first,
            byte: 0,
        });
        let target = crate::motion::destination(
            self.buffer(),
            Pos {
                line: first,
                byte: 0,
            },
            '^',
            None,
            1,
        )
        .map_or(
            Pos {
                line: first,
                byte: 0,
            },
            |(pos, _)| pos,
        );
        self.set_cursor(target);
        let lines = last - first + 1;
        if lines as i64 > self.int_option("report") {
            let op = if left { '<' } else { '>' };
            let message = match (lines, amount) {
                (1, 1) => format!("1 line {op}ed 1 time"),
                (_, 1) => format!("{lines} lines {op}ed 1 time"),
                (1, _) => format!("1 line {op}ed {amount} times"),
                _ => format!("{lines} lines {op}ed {amount} times"),
            };
            self.report_text_cursor_message(message);
        }
    }

    /// Vim's `do_addsub()` for Normal mode `Ctrl-A` and `Ctrl-X`.
    pub(super) fn increment_number(&mut self, subtract: bool, count: u32) {
        let pos = self.windows[self.active_window].cursor;
        let text = self.line_string(pos.line);
        let bytes = text.as_bytes();
        let formats = match self.option("nrformats") {
            Some(OptionValue::Str(value)) => value.to_string_lossy().into_owned(),
            _ => String::new(),
        };
        let has = |name: &str| formats.split(',').any(|item| item == name);
        let (dohex, dooct, dobin, doalpha, unsigned) = (
            has("hex"),
            has("octal"),
            has("bin"),
            has("alpha"),
            has("unsigned"),
        );
        let at = |i: usize| bytes.get(i).copied().unwrap_or(0);
        // nv_addsub() prepares the redo buffer before do_addsub() searches
        // for a number, so a failed Ctrl-A still becomes the change that `.`
        // repeats; only the typeahead is flushed by the beep.
        // op_addsub() also saves the cursor line for undo before the search
        // (u_save_cursor()), so the failed command is an empty undo step, or
        // E21 in an unmodifiable buffer.
        let fail = |editor: &mut Editor| {
            if !editor.reject_unmodifiable() {
                editor.with_context_marks(|buffer| buffer.save_undo_lines(pos.line, 1, pos));
            }
            editor.flush_generated_input();
        };
        if bytes.is_empty() || pos.byte >= bytes.len() {
            fail(self);
            return;
        }
        let back = |col: usize| text.floor_char_boundary(col - 1);
        let mut col = pos.byte;
        if dobin {
            while col > 0 && matches!(at(col), b'0' | b'1') {
                col = back(col);
            }
        }
        if dohex {
            while col > 0 && at(col).is_ascii_hexdigit() {
                col = back(col);
            }
        }
        let hex_at = |col: usize| {
            col > 0
                && matches!(at(col), b'x' | b'X')
                && at(col - 1) == b'0'
                && at(col + 1).is_ascii_hexdigit()
        };
        let bin_at = |col: usize| {
            col > 0
                && matches!(at(col), b'b' | b'B')
                && at(col - 1) == b'0'
                && matches!(at(col + 1), b'0' | b'1')
        };
        if dobin && dohex && !hex_at(col) {
            col = pos.byte;
            while col > 0 && at(col).is_ascii_digit() {
                col = back(col);
            }
        }
        if (dohex && hex_at(col)) || (dobin && bin_at(col)) {
            col -= 1;
        } else {
            col = pos.byte;
            while col < bytes.len()
                && !at(col).is_ascii_digit()
                && !(doalpha && at(col).is_ascii_alphabetic())
            {
                col += text[col..].chars().next().map_or(1, char::len_utf8);
            }
            while col > 0
                && at(col - 1).is_ascii_digit()
                && !(doalpha && at(col).is_ascii_alphabetic())
            {
                col = back(col);
            }
        }
        let first = at(col);
        if !(first.is_ascii_digit() || doalpha && first.is_ascii_alphabetic()) {
            fail(self);
            return;
        }
        if self.reject_unmodifiable() {
            self.cancel_change();
            return;
        }
        let (start, replacement) = if doalpha && first.is_ascii_alphabetic() {
            let step = (count % 26) as u8;
            let c = if subtract {
                if first.is_ascii_uppercase() {
                    if first < b'A' + step {
                        b'A'
                    } else {
                        first - step
                    }
                } else if first < b'a' + step {
                    b'a'
                } else {
                    first - step
                }
            } else if first.is_ascii_uppercase() {
                if first > b'Z' - step {
                    b'Z'
                } else {
                    first + step
                }
            } else if first > b'z' - step {
                b'z'
            } else {
                first + step
            };
            (col, ((char::from(c)).to_string(), 1))
        } else {
            let mut negative = false;
            if col > 0 && at(col - 1) == b'-' && !unsigned {
                col -= 1;
                negative = true;
            }
            // vim_str2nr()
            let mut i = col;
            if at(i) == b'-' {
                i += 1;
            }
            let digits_start = i;
            let mut pre = 0u8;
            if at(i) == b'0' && at(i + 1) != b'8' && at(i + 1) != b'9' {
                let p = at(i + 1);
                if (dohex && matches!(p, b'x' | b'X') && at(i + 2).is_ascii_hexdigit())
                    || (dobin && matches!(p, b'b' | b'B') && matches!(at(i + 2), b'0' | b'1'))
                {
                    pre = p;
                    i += 2;
                } else if dooct {
                    let mut n = 1;
                    while at(i + n).is_ascii_digit() {
                        if at(i + n) > b'7' {
                            pre = 0;
                            break;
                        }
                        pre = b'0';
                        n += 1;
                    }
                }
            }
            let mut value: u64 = 0;
            let radix = match pre {
                b'x' | b'X' => 16,
                b'b' | b'B' => 2,
                b'0' => 8,
                _ => 10,
            };
            let digit_ok = |b: u8| match radix {
                16 => b.is_ascii_hexdigit(),
                2 => matches!(b, b'0' | b'1'),
                8 => (b'0'..=b'7').contains(&b),
                _ => b.is_ascii_digit(),
            };
            let mut saturated = false;
            while digit_ok(at(i)) {
                let digit = (at(i) as char).to_digit(16).expect("digit") as u64;
                match value.checked_mul(radix).and_then(|v| v.checked_add(digit)) {
                    Some(next) if !saturated => value = next,
                    _ => {
                        saturated = true;
                        value = u64::MAX;
                    }
                }
                i += 1;
            }
            let _ = digits_start;
            let mut length = i - col;
            if pre != 0 && negative {
                col += 1;
                length -= 1;
                negative = false;
            }
            let mut sub = subtract;
            if negative {
                sub = !sub;
            }
            let old = value;
            let mut n = if sub {
                value.wrapping_sub(u64::from(count))
            } else {
                value.wrapping_add(u64::from(count))
            };
            if pre == 0 {
                if sub {
                    if n > old {
                        n = 1u64.wrapping_add(!n);
                        negative = !negative;
                    }
                } else if n < old {
                    n = !n;
                    negative = !negative;
                }
                if n == 0 {
                    negative = false;
                }
            }
            if unsigned && negative {
                n = if subtract { 0 } else { u64::MAX };
                negative = false;
            }
            // Leading characters and digits.
            let mut hexupper = false;
            for &b in &bytes[col..col + length] {
                if b.is_ascii_alphabetic() {
                    hexupper = b.is_ascii_uppercase();
                }
            }
            let mut remaining = length as isize;
            if at(col) == b'-' {
                remaining -= 1;
            }
            let mut out = String::new();
            if negative {
                out.push('-');
            }
            if pre != 0 {
                out.push('0');
                remaining -= 1;
            }
            if matches!(pre, b'b' | b'B' | b'x' | b'X') {
                out.push(char::from(pre));
                remaining -= 1;
            }
            let digits = match pre {
                b'b' | b'B' => format!("{n:b}"),
                0 => n.to_string(),
                b'0' => format!("{n:o}"),
                _ if hexupper => format!("{n:X}"),
                _ => format!("{n:x}"),
            };
            remaining -= digits.len() as isize;
            if first == b'0' && !(dooct && pre == 0) {
                while remaining > 0 {
                    out.push('0');
                    remaining -= 1;
                }
            }
            out.push_str(&digits);
            (col, (out, length))
        };
        let (new, length) = replacement;
        let end_byte = start + new.len();
        self.replace_in_line(
            pos.line,
            start,
            start + length,
            &new.clone().into(),
            rv_core::UndoSave::Save,
        );
        let id = self.windows[self.active_window].buffer;
        let last = Pos {
            line: pos.line,
            byte: end_byte.saturating_sub(1),
        };
        self.buffers[id].set_operation_marks(
            Pos {
                line: pos.line,
                byte: start,
            },
            last,
        );
        // op_addsub() reports the change with changed_lines(lnum, 0, ...),
        // which leaves the '. mark in column 0 of the changed line.
        self.buffers[id].set_change_mark(Pos {
            line: pos.line,
            byte: 0,
        });
        self.set_cursor(last);
    }

    /// `gv`: select the previous Visual area again, exchanging it with the
    /// current one in Visual mode.
    pub(super) fn reselect_previous_visual(&mut self) {
        let Some((anchor, cursor, linewise)) = self.buffer().visual_area() else {
            self.flush_generated_input();
            return;
        };
        let previous_end = self.gv_end_of_line;
        if let Some((old_anchor, old_cursor, kind)) = self.visual_selection() {
            let id = self.windows[self.active_window].buffer;
            self.buffers[id].set_visual_marks(old_anchor, old_cursor, kind == VisualKind::Line);
            self.gv_end_of_line = matches!(
                self.windows[self.active_window].desired_column,
                Some(crate::motion::Column::End)
            );
        }
        let clamp = |editor: &Editor, pos: Pos| {
            let pos = editor.buffer().floor_pos(Pos {
                line: pos.line.min(editor.buffer().line_count() - 1),
                ..pos
            });
            let len = editor
                .buffer()
                .line_content(pos.line)
                .map_or(0, |l| l.len_bytes());
            Pos {
                byte: pos.byte.min(len),
                ..pos
            }
        };
        let anchor = clamp(self, anchor);
        let cursor = clamp(self, cursor);
        self.mode = Mode::Visual {
            anchor,
            kind: if linewise {
                VisualKind::Line
            } else {
                VisualKind::Character
            },
            replay: false,
        };
        self.set_cursor(cursor);
        if previous_end {
            self.windows[self.active_window].desired_column = Some(crate::motion::Column::End);
        }
    }

    /// `gi`: Insert mode where it was last stopped (the `^` mark).
    pub(super) fn insert_at_last_insert(&mut self, count: Option<u32>) {
        if let Some(mark) = self.buffer().mark('^') {
            let line = mark.line.min(self.buffer().line_count() - 1);
            let text = self.buffer().line_content(line).expect("insert line");
            let byte = text.floor_boundary(mark.byte.min(text.len_bytes()));
            self.windows[self.active_window].cursor = Pos { line, byte };
        }
        self.enter_insert('i');
        self.insert_count = count.unwrap_or(1);
    }

    /// Visual `o`: move to the other end of the selection.
    pub(super) fn visual_other_end(&mut self) {
        let Some((anchor, cursor, kind)) = self.visual_selection() else {
            return;
        };
        self.mode = Mode::Visual {
            anchor: cursor,
            kind,
            replay: false,
        };
        self.set_cursor(anchor);
    }

    fn visual_bounds(&self) -> Option<(Pos, Pos, VisualKind)> {
        let (anchor, cursor, kind) = self.visual_selection()?;
        Some(
            if (anchor.line, anchor.byte) <= (cursor.line, cursor.byte) {
                (anchor, cursor, kind)
            } else {
                (cursor, anchor, kind)
            },
        )
    }

    /// The position Vim's do_pending_operator() gives `oap->start` (and the
    /// cursor) for an operator applied to the current Visual area: the anchor
    /// when it precedes the cursor, in column 0 for linewise Visual, and the
    /// cursor itself otherwise. A repeated Visual operation (`.`) starts at
    /// the earlier of the old cursor (the replayed area's anchor) and the
    /// replayed end: linewise redo keeps the cursor column, characterwise
    /// redo moves it with coladvance(), possibly before the anchor.
    pub(super) fn visual_operator_start(&self) -> Option<Pos> {
        let (anchor, cursor, kind) = self.visual_selection()?;
        Some(if matches!(self.mode, Mode::Visual { replay: true, .. }) {
            if kind == VisualKind::Line || (anchor.line, anchor.byte) <= (cursor.line, cursor.byte)
            {
                anchor
            } else {
                cursor
            }
        } else {
            // oap->start = VIsual, moved to column 0 for linewise Visual
            // before it is compared with the cursor.
            let start = if kind == VisualKind::Line {
                Pos {
                    line: anchor.line,
                    byte: 0,
                }
            } else {
                anchor
            };
            if (start.line, start.byte) < (cursor.line, cursor.byte) {
                start
            } else {
                cursor
            }
        })
    }

    /// Visual `J` and `gJ`: join the selected lines (at least two).
    pub(super) fn visual_join(&mut self, spaces: bool) {
        let Some((first, last, _)) = self.visual_bounds() else {
            return;
        };
        let start = self.visual_operator_start().expect("visual area");
        self.last_visual = self.visual_shape();
        self.leave_visual();
        // The cursor is on oap->start when OP_JOIN runs; joining past the
        // last line only beeps and leaves it there.
        self.set_cursor(start);
        self.clamp_normal_cursor();
        let lines = (last.line - first.line + 1).max(2);
        if first.line + lines > self.buffer().line_count() {
            self.flush_generated_input();
            return;
        }
        // do_join() saves the lines for undo with the cursor still there.
        self.join_normal(spaces, Some(lines as u32));
    }

    /// Visual `r{char}`: replace every selected character.
    pub(super) fn visual_replace(&mut self, replacement: rv_core::NativeCodepoint) {
        let Some((first, last, kind)) = self.visual_bounds() else {
            return;
        };
        self.last_visual = self.visual_shape();
        self.leave_visual();
        // op_replace() returns before saving undo or setting marks when the
        // buffer is empty.
        if self.buffer().is_empty_buffer() {
            self.set_cursor(first);
            return;
        }
        if self.reject_unmodifiable() {
            self.set_cursor(first);
            self.cancel_change();
            return;
        }
        let new = rv_core::ByteText::from(replacement);
        let cursor = first;
        self.with_context_marks(|buffer| {
            buffer.save_undo_lines(first.line, last.line - first.line + 1, cursor)
        });
        let mut end_mark = last;
        for line in first.line..=last.line {
            let content = self.buffer().line_content(line).expect("replaced line");
            let (begin, finish) = match kind {
                VisualKind::Line => (0, content.len_bytes()),
                VisualKind::Character => (
                    if line == first.line { first.byte } else { 0 },
                    if line == last.line {
                        content
                            .editing_next_boundary(last.byte)
                            .unwrap_or(content.len_bytes())
                    } else {
                        content.len_bytes()
                    },
                ),
            };
            let units = content
                .graphemes()
                .filter(|(at, _)| *at >= begin && *at < finish)
                .count();
            if units == 0 {
                continue;
            }
            if line == last.line {
                end_mark = Pos {
                    line,
                    byte: begin + new.len() * (units - 1),
                };
            }
            self.replace_in_line(
                line,
                begin,
                finish,
                &new.repeat(units),
                rv_core::UndoSave::Continue,
            );
        }
        let id = self.windows[self.active_window].buffer;
        let start = if kind == VisualKind::Line {
            Pos {
                line: first.line,
                byte: 0,
            }
        } else {
            first
        };
        self.buffers[id].set_operation_marks(start, end_mark);
        // op_replace() reports the change with changed_lines() at oap->start.
        self.buffers[id].set_change_mark(start);
        self.set_cursor(start);
    }

    /// Visual `p` and `P` as in Vim 8.2 (`nv_put` with Visual active): the
    /// selection is deleted and replaced with the register, and the deleted
    /// text ends up in the unnamed register.
    /// nv_put(): `gv` after a Visual put selects the put text, so the
    /// Visual marks become the '[ and '] marks the put left.
    fn reselect_put_text(&mut self, kind: VisualKind) {
        let id = self.windows[self.active_window].buffer;
        let (Some(start), Some(end)) = (self.buffer().mark('['), self.buffer().mark(']')) else {
            return;
        };
        let valid = |editor: &Editor, pos: Pos| editor.buffer().native_position(pos).is_some();
        if valid(self, start) && valid(self, end) {
            self.buffers[id].set_visual_marks(start, end, kind == VisualKind::Line);
        }
    }

    pub(super) fn visual_put(&mut self, register: Option<RegisterName>, count: u32, advance: bool) {
        let Some((first, _, kind)) = self.visual_bounds() else {
            return;
        };
        let name = register.unwrap_or_else(|| RegisterName::new('"').expect("unnamed"));
        let before = self.registers.snapshot();
        let line_count = self.buffer().line_count();
        let start_line = first.line;
        self.operate_visual(crate::Operator::Delete, None);
        let empty = self.buffer().is_empty_buffer();
        let after_delete = self.registers.snapshot();
        // Put the value the register had before the deletion.
        self.registers.restore(before);
        let op_start = self.buffer().mark('[').unwrap_or(first);
        let cursor = self.windows[self.active_window].cursor;
        let after = if kind == VisualKind::Line {
            cursor.line < op_start.line
                || (line_count > 0 && start_line >= self.buffer().line_count())
        } else {
            cursor.byte < op_start.byte
        };
        let Some(value) = self.register(name).map(std::borrow::Cow::into_owned) else {
            // do_put() still sets '[ and '] to the cursor before E353.
            self.put(!after, count, Some(name), advance);
            self.registers.restore(after_delete);
            self.reselect_put_text(kind);
            return;
        };
        match (kind, value.kind) {
            (VisualKind::Line, RegisterKind::Charwise) => {
                let mut text = value.text.clone();
                text.push('\n');
                self.set_register(
                    name,
                    Register {
                        text,
                        kind: RegisterKind::Linewise,
                    },
                );
                self.put(!after, count, Some(name), advance);
            }
            (VisualKind::Character, RegisterKind::Linewise) => {
                // Split the line at the cursor and put the lines in between.
                let content = self.buffer().line_content(cursor.line).expect("put line");
                let split = if after && cursor.byte < content.len_bytes() {
                    content
                        .editing_next_boundary(cursor.byte)
                        .unwrap_or(content.len_bytes())
                } else {
                    cursor.byte
                };
                let at = self
                    .buffer()
                    .pos_to_byte(Pos {
                        line: cursor.line,
                        byte: split,
                    })
                    .expect("split position");
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        edits: vec![rv_core::Edit {
                            range: at..at,
                            text: "\n".into(),
                        }],
                        mark_policy: rv_core::MarkPolicy::Text,
                        undo_save: rv_core::UndoSave::Continue,
                        cursor_before: cursor,
                        cursor_after: cursor,
                    })
                });
                self.set_cursor(Pos {
                    line: cursor.line,
                    byte: 0,
                });
                self.put(false, count, Some(name), advance);
            }
            _ => self.put(!after, count, Some(name), advance),
        }
        self.registers.restore(after_delete);
        self.reselect_put_text(kind);
        if empty {
            let last = self.buffer().line_count() - 1;
            if last > 0
                && self
                    .buffer()
                    .line_content(last)
                    .is_some_and(|l| l.is_empty())
            {
                let start = self
                    .buffer()
                    .pos_to_byte(Pos {
                        line: last - 1,
                        byte: self
                            .buffer()
                            .line_content(last - 1)
                            .expect("line")
                            .len_bytes(),
                    })
                    .expect("last line");
                let end = self
                    .buffer()
                    .pos_to_byte(Pos {
                        line: last,
                        byte: 0,
                    })
                    .expect("last line");
                let cursor = self.windows[self.active_window].cursor;
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        edits: vec![rv_core::Edit {
                            range: start..end,
                            text: "".into(),
                        }],
                        mark_policy: rv_core::MarkPolicy::Text,
                        undo_save: rv_core::UndoSave::Continue,
                        cursor_before: cursor,
                        cursor_after: cursor,
                    })
                });
                if self.cursor().0 >= self.buffer().line_count() {
                    let line = self.buffer().line_count() - 1;
                    let text = self.buffer().line_content(line).expect("line");
                    let byte = text.previous_boundary(text.len_bytes()).unwrap_or(0);
                    self.set_cursor(Pos { line, byte });
                }
            }
        }
    }
}
