//! Numeric terminfo expansion for parameterized terminal capabilities.

use std::io::Write;

#[derive(Default)]
struct Conditional {
    parent_active: bool,
    branch_taken: bool,
}

pub(super) fn cursor_address(format: &[u8], col: u16, row: u16) -> Option<Vec<u8>> {
    let (col, row) = (i32::from(col), i32::from(row));
    expand(format, &[row, col], [col, row].into_iter())
}

pub(super) fn color_sequence(format: &[u8], index: u8) -> Option<Vec<u8>> {
    let index = i32::from(index);
    expand(format, &[index], [index].into_iter())
}

fn expand(
    format: &[u8],
    parameters: &[i32],
    mut implicit: impl Iterator<Item = i32>,
) -> Option<Vec<u8>> {
    let explicit = has_parameter_reference(format);
    let mut stack = Vec::new();
    let mut variables = [0_i32; 52];
    let mut conditions = Vec::<Conditional>::new();
    let mut result = Vec::with_capacity(format.len());
    let mut active = true;
    let mut increment = 0;
    let mut bytes = format.iter().copied().peekable();
    while let Some(byte) = bytes.next() {
        if byte != b'%' {
            if active {
                result.push(byte);
            }
            continue;
        }
        let code = bytes.next()?;
        match code {
            b'?' => conditions.push(Conditional {
                parent_active: active,
                branch_taken: false,
            }),
            b't' => {
                let condition = conditions.last_mut()?;
                active = active && stack.pop()? != 0;
                condition.branch_taken |= active;
            }
            b'e' => {
                let condition = conditions.last()?;
                active = condition.parent_active && !condition.branch_taken;
            }
            b';' => active = conditions.pop()?.parent_active,
            b'p' => {
                let parameter = usize::from(bytes.next()?.checked_sub(b'1')?);
                if parameter >= 9 {
                    return None;
                }
                let value = parameters.get(parameter).copied().unwrap_or_default();
                if active {
                    stack.push(value + if parameter < 2 { increment } else { 0 });
                }
            }
            b'P' | b'g' => {
                let name = bytes.next()?;
                let index = match name {
                    b'a'..=b'z' => name - b'a',
                    b'A'..=b'Z' => name - b'A' + 26,
                    _ => return None,
                };
                if active {
                    let variable = &mut variables[usize::from(index)];
                    if code == b'P' {
                        *variable = stack.pop()?;
                    } else {
                        stack.push(*variable);
                    }
                }
            }
            b'{' => {
                let mut literal = Vec::new();
                loop {
                    let byte = bytes.next()?;
                    if byte == b'}' {
                        break;
                    }
                    literal.push(byte);
                }
                if active {
                    stack.push(std::str::from_utf8(&literal).ok()?.parse().ok()?);
                }
            }
            b'\'' => {
                let literal = bytes.next()?;
                if bytes.next()? != b'\'' {
                    return None;
                }
                if active {
                    stack.push(i32::from(literal));
                }
            }
            b'i' if active => increment = 1,
            b'i' | b'r' => {}
            b'%' if active => result.push(b'%'),
            b'%' => {}
            b'!' | b'~' => {
                if active {
                    let value = stack.pop()?;
                    stack.push(if code == b'!' {
                        i32::from(value == 0)
                    } else {
                        !value
                    });
                }
            }
            b'+' | b'-' | b'*' | b'/' | b'm' | b'&' | b'|' | b'^' | b'=' | b'<' | b'>' | b'A'
            | b'O' => {
                if active {
                    let right = stack.pop()?;
                    let left = stack.pop()?;
                    stack.push(binary(code, left, right));
                }
            }
            _ => {
                let mut field = Vec::new();
                let mut next = code;
                while matches!(next, b':' | b'0'..=b'9' | b'.' | b' ' | b'#' | b'+' | b'-') {
                    field.push(next);
                    next = bytes.next()?;
                }
                if !matches!(next, b'd' | b'o' | b'x' | b'X' | b'c') {
                    return None;
                }
                if active {
                    let value = stack.pop().or_else(|| {
                        if explicit {
                            None
                        } else {
                            implicit.next().map(|value| value + increment)
                        }
                    })?;
                    write_number(&mut result, next, &field, value)?;
                }
            }
        }
    }
    conditions.is_empty().then_some(result)
}

fn has_parameter_reference(mut format: &[u8]) -> bool {
    while let Some(percent) = format.iter().position(|&byte| byte == b'%') {
        let Some((code, rest)) = format[percent + 1..].split_first() else {
            break;
        };
        if *code == b'p' {
            return true;
        }
        format = rest;
    }
    false
}

fn binary(code: u8, left: i32, right: i32) -> i32 {
    match code {
        b'+' => left.wrapping_add(right),
        b'-' => left.wrapping_sub(right),
        b'*' => left.wrapping_mul(right),
        b'/' => left.checked_div(right).unwrap_or_default(),
        b'm' => left.checked_rem(right).unwrap_or_default(),
        b'&' => left & right,
        b'|' => left | right,
        b'^' => left ^ right,
        b'=' => i32::from(left == right),
        b'<' => i32::from(left < right),
        b'>' => i32::from(left > right),
        b'A' => i32::from(left != 0 && right != 0),
        b'O' => i32::from(left != 0 || right != 0),
        _ => unreachable!("operator was checked"),
    }
}

fn write_number(out: &mut Vec<u8>, code: u8, format: &[u8], value: i32) -> Option<()> {
    if code == b'c' {
        let byte = value as u8;
        out.push(if byte == 0 { 0x80 } else { byte });
        return Some(());
    }
    let format = std::str::from_utf8(format).ok()?.trim_start_matches(':');
    let flags_end = format
        .find(|c: char| !matches!(c, '0' | '-' | '+' | ' ' | '#'))
        .unwrap_or(format.len());
    let (flags, dimensions) = format.split_at(flags_end);
    let (width, precision) = dimensions.split_once('.').unwrap_or((dimensions, ""));
    let dimension = |digits: &str| {
        let value = if digits.is_empty() {
            0
        } else {
            digits.parse::<usize>().ok()?
        };
        (value <= 4096).then_some(value)
    };
    let width = dimension(width)?;
    let precision = dimension(precision)?;
    let unsigned = value as u32;
    let mut digits = Vec::new();
    match code {
        b'd' => write!(digits, "{}", value.unsigned_abs()).ok()?,
        b'o' => write!(digits, "{unsigned:o}").ok()?,
        b'x' => write!(digits, "{unsigned:x}").ok()?,
        b'X' => write!(digits, "{unsigned:X}").ok()?,
        _ => return None,
    }
    let prefix: &[u8] = match code {
        b'd' if value < 0 => b"-",
        b'd' if flags.contains('+') => b"+",
        b'd' if flags.contains(' ') => b" ",
        b'o' if flags.contains('#') && value != 0 && precision <= digits.len() => b"0",
        b'x' if flags.contains('#') && value != 0 => b"0x",
        b'X' if flags.contains('#') && value != 0 => b"0X",
        _ => b"",
    };
    if value == 0
        && dimensions.contains('.')
        && precision == 0
        && !(code == b'o' && flags.contains('#'))
    {
        digits.clear();
    }
    let zeros = precision.saturating_sub(digits.len());
    let padding = width.saturating_sub(prefix.len() + zeros + digits.len());
    let left = flags.contains('-');
    let zero_padding = flags.contains('0') && !left && !dimensions.contains('.');
    if !left && !zero_padding {
        out.resize(out.len() + padding, b' ');
    }
    out.extend_from_slice(prefix);
    out.resize(
        out.len() + zeros + if zero_padding { padding } else { 0 },
        b'0',
    );
    out.extend(digits);
    if left {
        out.resize(out.len() + padding, b' ');
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::cursor_address;

    #[test]
    fn expands_terminfo_and_implicit_tgoto_coordinates() {
        assert_eq!(
            cursor_address(b"\x1b[%i%p1%02d;%p2%03dH", 4, 12).as_deref(),
            Some(b"\x1b[13;005H".as_slice())
        );
        assert_eq!(
            cursor_address(b"\x1b[%i%d;%dH", 4, 12).as_deref(),
            Some(b"\x1b[5;13H".as_slice())
        );
    }

    #[test]
    fn expands_conditionals_and_variables_without_evaluating_skipped_branches() {
        let format = b"%i%p1%Pa%?%ga%{10}%<%t%ga%02d%e%ga%d%;;%p2%d%%";
        assert_eq!(
            cursor_address(format, 2, 4).as_deref(),
            Some(b"05;3%".as_slice())
        );
        assert_eq!(
            cursor_address(format, 4, 12).as_deref(),
            Some(b"13;5%".as_slice())
        );
    }

    #[test]
    fn rejects_incomplete_and_non_numeric_programs() {
        for format in [
            b"%".as_slice(),
            b"%{1",
            b"%p1%s",
            b"%p1%999999d",
            b"%?%p1%t",
        ] {
            assert!(cursor_address(format, 0, 0).is_none(), "{format:?}");
        }
    }
}
