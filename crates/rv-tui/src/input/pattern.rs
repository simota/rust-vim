use crossterm::event::KeyModifiers;

pub(super) enum CodeMatch {
    No,
    Partial,
    Full(usize, KeyModifiers),
}

pub(super) fn match_code(code: &[u8], input: &[u8]) -> CodeMatch {
    if input.starts_with(code) {
        return CodeMatch::Full(code.len(), KeyModifiers::NONE);
    }
    if code.starts_with(input) {
        return CodeMatch::Partial;
    }
    let len = code.len();
    if len < 3 || code[len - 2] != b'*' {
        return CodeMatch::No;
    }
    let star = if len >= 5 && code[len - 3] == b';' {
        2
    } else {
        1
    };
    let mut prefix = len - 1 - star;
    if prefix > 0 && code[prefix - 1] == b'@' {
        prefix -= 1;
    }
    let common = prefix.min(input.len());
    if code[..common] != input[..common] {
        return CodeMatch::No;
    }
    if input.len() <= prefix {
        return CodeMatch::Partial;
    }
    let final_byte = code[len - 1];
    if input[prefix] == final_byte {
        return CodeMatch::Full(prefix + 1, KeyModifiers::NONE);
    }
    if (prefix == len - 3 && input[prefix] != b';')
        || (code[prefix] == b'@' && input[prefix] != b'1')
    {
        return CodeMatch::No;
    }
    let mut end = len - 2;
    while end < input.len() && (input[end].is_ascii_digit() || matches!(input[end], b'-' | b';')) {
        end += 1;
    }
    end += 1;
    if input.len() < end {
        return CodeMatch::Partial;
    }
    if input[end - 1] != final_byte {
        return CodeMatch::No;
    }
    let value = atoi(&input[len - 2..]).wrapping_sub(1);
    let mut modifiers = KeyModifiers::NONE;
    for (bit, flag) in [
        (1, KeyModifiers::SHIFT),
        (2, KeyModifiers::ALT),
        (4, KeyModifiers::CONTROL),
        (8, KeyModifiers::META),
    ] {
        if value & bit != 0 {
            modifiers |= flag;
        }
    }
    CodeMatch::Full(end, modifiers)
}

fn atoi(input: &[u8]) -> i32 {
    let negative = input.first() == Some(&b'-');
    let digits = if negative { &input[1..] } else { input };
    let maximum = i64::MAX as u64 + u64::from(negative);
    let mut value = 0u64;
    for byte in digits.iter().copied().take_while(u8::is_ascii_digit) {
        value = value
            .saturating_mul(10)
            .saturating_add(u64::from(byte - b'0'))
            .min(maximum);
    }
    let value = if negative {
        (value as i64).wrapping_neg()
    } else {
        value as i64
    };
    value as i32
}
