use rv_engine::Editor;

fn character(name: &str) -> Option<u32> {
    let lower = name.to_ascii_lowercase();
    Some(match lower.as_str() {
        "esc" => 27,
        "cr" | "return" | "enter" => 13,
        "tab" => 9,
        "nl" | "lf" => 10,
        "space" => 32,
        "bar" => 124,
        "bslash" => 92,
        "lt" => 60,
        "nul" => 0,
        _ if lower.starts_with("char-") => {
            u32::try_from(super::number_value(&name[5..]).ok()?).ok()?
        }
        _ if name.chars().count() == 1 => u32::from(name.chars().next()?),
        _ => return None,
    })
}
fn name_id(name: &str) -> Option<[u8; 2]> {
    let lower = name.to_ascii_lowercase();
    let code = match lower.as_str() {
        "up" => *b"ku",
        "down" => *b"kd",
        "left" => *b"kl",
        "right" => *b"kr",
        "home" => *b"kh",
        "end" => *b"@7",
        "khome" => *b"K1",
        "kend" => *b"K4",
        "insert" | "ins" => *b"kI",
        "delete" | "del" => *b"kD",
        "pageup" => *b"kP",
        "pagedown" => *b"kN",
        "bs" | "backspace" => *b"kb",
        "s-tab" => *b"kB",
        _ if lower.starts_with('f') => {
            let n = lower[1..].parse::<u8>().ok()?;
            match n {
                1..=9 => [b'k', b'0' + n],
                10 => *b"k;",
                11..=19 => [b'F', b'0' + n - 10],
                20..=37 => [b'F', b'A' + n - 20],
                _ => return None,
            }
        }
        _ if lower.starts_with("m-") || lower.starts_with("a-") => {
            let c = character(&name[2..])?;
            if c == 0 || c > 127 {
                return None;
            }
            [242, (c + 128) as u8]
        }
        _ if lower.starts_with("c-") => {
            let c = char::from_u32(character(&name[2..])?)?.to_ascii_uppercase();
            let value = match c {
                '@'..='_' => c as u8 & 31,
                ' ' => 0,
                '?' => 127,
                _ => return None,
            };
            if value == 0 {
                [255, b'X']
            } else {
                [242, value]
            }
        }
        _ => {
            if name.chars().count() == 1 {
                return None;
            }
            let c = character(name)?;
            if c == 0 { [255, b'X'] } else { [242, c as u8] }
        }
    };
    Some(code)
}
fn split(raw: &str) -> Option<([u8; 2], &str)> {
    let bytes = raw.as_bytes();
    if bytes.starts_with(b"t_") && bytes.len() >= 4 {
        return Some(([bytes[2], bytes[3]], raw.get(4..)?));
    }
    if bytes.starts_with(b"<t_") && bytes.get(5) == Some(&b'>') {
        return Some(([bytes[3], bytes[4]], raw.get(6..)?));
    }
    let inner = raw.strip_prefix('<')?;
    let end = inner.find('>')?;
    Some((name_id(&inner[..end])?, &inner[end + 1..]))
}
fn assignment_value(suffix: &str) -> Option<&str> {
    suffix
        .strip_prefix("+=")
        .or_else(|| suffix.strip_prefix("^="))
        .or_else(|| suffix.strip_prefix("-="))
        .or_else(|| suffix.strip_prefix('='))
        .or_else(|| suffix.strip_prefix(':'))
}
pub(super) fn accepts_quoted_tab(raw: &str) -> bool {
    split(raw).is_some_and(|(name, suffix)| {
        !OUTPUT_CODES.contains(&name) && assignment_value(suffix).is_some()
    })
}
pub(super) fn execute(editor: &mut Editor, raw: &str) -> Result<bool, String> {
    let Some((name, suffix)) = split(raw) else {
        return Ok(false);
    };
    if OUTPUT_CODES.contains(&name) {
        return Ok(false);
    }
    let value = assignment_value(suffix);
    let Some(value) = value else {
        return Err("termcodeの照会・termcap既定値への復帰は未対応です".into());
    };
    editor.set_terminal_code(name, value.as_bytes().to_vec());
    Ok(true)
}

// These names are ordinary output capability options, not input key codes.
const OUTPUT_CODES: &[[u8; 2]] = &[
    *b"AB", *b"AF", *b"AU", *b"AL", *b"al", *b"bc", *b"BE", *b"BD", *b"cd", *b"ce", *b"cl", *b"cm",
    *b"Ce", *b"Co", *b"CS", *b"Cs", *b"cs", *b"CV", *b"da", *b"db", *b"DL", *b"dl", *b"EC", *b"EI",
    *b"fs", *b"fd", *b"fe", *b"GP", *b"IE", *b"IS", *b"ke", *b"ks", *b"le", *b"mb", *b"md", *b"me",
    *b"mr", *b"ms", *b"nd", *b"op", *b"RF", *b"RB", *b"RC", *b"RI", *b"Ri", *b"RS", *b"RT", *b"RV",
    *b"Sb", *b"SC", *b"se", *b"Sf", *b"SH", *b"SI", *b"Si", *b"so", *b"SR", *b"sr", *b"ST", *b"Te",
    *b"te", *b"TE", *b"ti", *b"TI", *b"Ts", *b"ts", *b"u7", *b"ue", *b"us", *b"ut", *b"vb", *b"ve",
    *b"vi", *b"VS", *b"vs", *b"WP", *b"WS", *b"xn", *b"xs", *b"ZH", *b"ZR", *b"8f", *b"8b", *b"8u",
];
