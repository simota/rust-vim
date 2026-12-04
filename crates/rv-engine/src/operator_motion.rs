use crate::{Motion, Operator};
use rv_core::{Buffer, Pos};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionKind {
    Exclusive,
    Inclusive,
    Linewise,
}
impl Motion {
    pub(super) fn kind(self) -> MotionKind {
        match self {
            Self::Up
            | Self::Down
            | Self::FirstLine
            | Self::LastLine
            | Self::RelativeMark { linewise: true, .. }
            | Self::Mark { linewise: true, .. }
            | Self::ConditionalBoundary { .. }
            | Self::Percent
            | Self::ScreenTop
            | Self::ScreenMiddle
            | Self::ScreenBottom => MotionKind::Linewise,
            Self::LineEnd
            | Self::LastLineEnd
            | Self::WordEnd
            | Self::WordEndBig
            | Self::WordEndBack
            | Self::WordEndBackBig
            | Self::MatchPair
            | Self::Find { forward: true, .. } => MotionKind::Inclusive,
            _ => MotionKind::Exclusive,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MotionResult {
    /// Ordered start and end of the motion. Whether `end` is covered depends
    /// on `kind`, unlike a half-open `Range`: Exclusive stops before it,
    /// Inclusive covers the grapheme at it, and Linewise covers whole lines
    /// from `start.line` through `end.line`. Do not use `is_empty`/`contains`.
    pub range: Range<Pos>,
    pub kind: MotionKind,
}
fn order(pos: Pos) -> (usize, usize) {
    (pos.line, pos.byte)
}
fn indent(buffer: &Buffer, pos: Pos) -> bool {
    buffer
        .line_content(pos.line)
        .expect("motion line")
        .char_indices()
        .take_while(|(byte, _)| *byte < pos.byte)
        .all(|(_, c)| matches!(c, ' ' | '\t'))
}
/// 範囲は順方向へ正規化する。Inclusiveは終端書記素、Linewiseは終端行を含む。
/// 既定の`TextMetrics`（tabstop 8、ambiwidth single）を使い、Editorのオプションは
/// 反映しない。
pub fn resolve_operator_motion(
    buffer: &Buffer,
    pos: Pos,
    motion: Motion,
    count: Option<u32>,
    op: Operator,
) -> Option<MotionResult> {
    resolve_operator_motion_with_metrics(
        buffer,
        pos,
        motion,
        count,
        op,
        crate::TextMetrics::default(),
    )
}

pub(super) fn resolve_operator_motion_with_metrics(
    buffer: &Buffer,
    pos: Pos,
    motion: Motion,
    count: Option<u32>,
    op: Operator,
    metrics: crate::TextMetrics,
) -> Option<MotionResult> {
    let repeats = count.unwrap_or(1);
    if repeats == 0 {
        return None;
    }
    let line = buffer.line_content(pos.line)?;
    let mut next = pos;
    let mut kind = MotionKind::Exclusive;
    match motion {
        Motion::SearchRepeat { .. } => return None,
        Motion::Find { .. }
        | Motion::RepeatFind { .. }
        | Motion::WordEndBack
        | Motion::WordEndBackBig
        | Motion::MatchPair
        | Motion::Percent
        | Motion::ParagraphForward
        | Motion::ParagraphBack
        | Motion::ScreenTop
        | Motion::ScreenMiddle
        | Motion::ScreenBottom => return None,
        Motion::Section { .. } => {
            let (destination, inclusive) = crate::extra_motion::paragraph_or_section(
                buffer,
                pos.line,
                motion,
                repeats,
                true,
                crate::extra_motion::ParagraphMacros::DEFAULT,
            )?;
            next = destination;
            if inclusive {
                kind = MotionKind::Inclusive;
            }
        }
        Motion::UnmatchedParen { .. }
        | Motion::UnmatchedBrace { .. }
        | Motion::CommentBoundary { .. }
        | Motion::ConditionalBoundary { .. } => {
            next = crate::extra_motion::find_match(buffer, pos, motion, repeats)?.0;
            kind = motion.kind();
        }
        Motion::RelativeMark { forward, linewise } => {
            next = crate::marks::relative_mark(buffer, pos, forward, linewise, repeats)?;
            kind = motion.kind();
        }
        Motion::Mark { name, linewise } => {
            next = crate::motion::mark_destination(buffer, name, linewise)?;
            if linewise {
                kind = MotionKind::Linewise;
            }
        }
        Motion::WordForward | Motion::WordForwardBig | Motion::WordEnd | Motion::WordEndBig => {
            let (end, inclusive) = crate::word::operator_destination(
                buffer,
                pos,
                motion,
                repeats,
                op == Operator::Change,
            );
            next = end;
            if inclusive {
                kind = MotionKind::Inclusive;
            }
        }
        Motion::WordBack | Motion::WordBackBig => {
            for _ in 0..repeats {
                if next == Pos::default() {
                    return None;
                }
                let key = if motion == Motion::WordBackBig {
                    'B'
                } else {
                    'b'
                };
                let end = crate::word::destination(buffer, next, key);
                if end == next {
                    break;
                }
                next = end;
                if next == Pos::default() && !buffer.line_content(0)?.is_empty() {
                    break;
                }
            }
        }
        Motion::SpaceRight => {
            for _ in 0..repeats {
                let text = buffer.line_content(next.line)?;
                if let Some(byte) = text
                    .editing_next_boundary(next.byte)
                    .filter(|&byte| byte < text.len_bytes())
                {
                    next.byte = byte;
                } else if next.line + 1 < buffer.line_count() {
                    if kind != MotionKind::Inclusive && !text.is_empty() {
                        kind = MotionKind::Inclusive;
                    } else {
                        next = Pos {
                            line: next.line + 1,
                            byte: 0,
                        };
                        kind = MotionKind::Exclusive;
                    }
                } else {
                    if !text.is_empty() {
                        kind = MotionKind::Inclusive;
                    }
                    break;
                }
            }
        }
        Motion::Left | Motion::Right => {
            for _ in 0..repeats {
                let end = if motion == Motion::Left {
                    line.editing_previous_boundary(next.byte)
                } else {
                    line.editing_next_boundary(next.byte)
                };
                let Some(byte) = end else {
                    break;
                };
                next.byte = byte;
            }
        }
        Motion::LineStart => next.byte = 0,
        Motion::Column => {
            next.byte =
                crate::motion::byte_at_column(line, repeats.saturating_sub(1) as usize, metrics);
        }
        Motion::FirstNonBlank => {
            next.byte = line
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || {
                        line.editing_previous_boundary(line.len_bytes())
                            .unwrap_or(0)
                    },
                    |(byte, _)| byte,
                )
        }
        Motion::LineEnd | Motion::LastLineEnd => {
            if motion == Motion::LineEnd && repeats > 1 && pos.line == buffer.line_count() - 1 {
                return None;
            }
            next.line = if motion == Motion::LastLineEnd {
                count
                    .map_or(buffer.line_count() - 1, |n| n as usize - 1)
                    .min(buffer.line_count() - 1)
            } else {
                pos.line
                    .saturating_add(repeats as usize - 1)
                    .min(buffer.line_count() - 1)
            };
            let text = buffer.line_content(next.line)?;
            next.byte = text
                .editing_previous_boundary(text.len_bytes())
                .unwrap_or(0);
            kind = MotionKind::Inclusive;
        }
        Motion::Up | Motion::Down => {
            if (motion == Motion::Up && pos.line == 0)
                || (motion == Motion::Down && pos.line == buffer.line_count() - 1)
            {
                return None;
            }
            next = crate::motion::destination(
                buffer,
                pos,
                if motion == Motion::Up { 'k' } else { 'j' },
                None,
                repeats,
            )?
            .0;
            kind = MotionKind::Linewise;
        }
        Motion::FirstLine | Motion::LastLine => {
            next.line = count
                .map(|n| n as usize - 1)
                .unwrap_or_else(|| {
                    if motion == Motion::FirstLine {
                        0
                    } else {
                        buffer.line_count() - 1
                    }
                })
                .min(buffer.line_count() - 1);
            let text = buffer.line_content(next.line)?;
            next.byte = text
                .char_indices()
                .find(|(_, c)| !matches!(c, ' ' | '\t'))
                .map_or_else(
                    || {
                        text.editing_previous_boundary(text.len_bytes())
                            .unwrap_or(0)
                    },
                    |(byte, _)| byte,
                );
            kind = MotionKind::Linewise;
        }
    }
    // Operator-pending l consumes its unit before normal cursor head correction.
    let next = if matches!(motion, Motion::Left | Motion::Right) {
        next
    } else {
        buffer.editing_floor_pos(next)
    };
    normalize(buffer, pos, next, kind, op)
}
pub(super) fn normalize(
    buffer: &Buffer,
    pos: Pos,
    next: Pos,
    mut kind: MotionKind,
    op: Operator,
) -> Option<MotionResult> {
    let (start, mut end) = if order(pos) <= order(next) {
        (pos, next)
    } else {
        (next, pos)
    };
    if kind == MotionKind::Exclusive && end.line > start.line && end.byte == 0 {
        end.line -= 1;
        end.byte = buffer.line_content(end.line)?.len_bytes();
        if indent(buffer, start) {
            kind = MotionKind::Linewise;
        }
    }
    if op == Operator::Delete
        && kind != MotionKind::Linewise
        && end.line > start.line
        && indent(buffer, start)
    {
        let text = buffer.line_content(end.line)?;
        let byte = if kind == MotionKind::Inclusive {
            text.editing_next_boundary(end.byte).unwrap_or(end.byte)
        } else {
            end.byte
        };
        if text
            .char_indices()
            .filter(|(at, _)| *at >= byte)
            .all(|(_, c)| matches!(c, ' ' | '\t'))
        {
            kind = MotionKind::Linewise;
        }
    }
    Some(MotionResult {
        range: start..end,
        kind,
    })
}
