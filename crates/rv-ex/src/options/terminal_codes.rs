mod modifiers;
mod names;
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
        "nul" => [255, b'X'],
        "xup" => [253, 65],
        "xdown" => [253, 66],
        "xleft" => [253, 67],
        "xright" => [253, 68],
        "xf1" => [253, 57],
        "xf2" => [253, 58],
        "xf3" => [253, 59],
        "xf4" => [253, 60],
        "xend" => [253, 61],
        "zend" => [253, 62],
        "xhome" => [253, 63],
        "zhome" => [253, 64],
        "kdel" => [253, 80],
        "focusgained" => [253, 98],
        "focuslost" => [253, 99],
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
            if c == 0 {
                return None;
            }
            [242, c as u8]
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
pub(super) fn execute(
    editor: &mut Editor,
    raw: &str,
    messages: &mut Vec<String>,
) -> Result<bool, String> {
    let Some((name, suffix)) = split(raw) else {
        return Ok(false);
    };
    if OUTPUT_CODES.contains(&name) {
        return Ok(false);
    }
    if matches!(suffix, "&" | "&vi" | "&vim") {
        editor.reset_terminal_code(name)?;
        return Ok(true);
    }
    if matches!(suffix, "" | "?") {
        let code = editor
            .terminal_code(name)
            .filter(|code| !code.is_empty())
            .ok_or("E846: Key code not set")?;
        let mut label = if name[0] > b'~' {
            "     ".to_owned()
        } else {
            format!("t_{}{} ", char::from(name[0]), char::from(name[1]))
        };
        let (prefix, display_name) = modifiers::alias(name).unwrap_or(("", name));
        let key_name = if display_name[0] == 242 {
            Some(
                names::character(display_name[1])
                    .map(str::to_owned)
                    .unwrap_or_else(|| match name[1] {
                        0..=31 => format!("C-{}", char::from(name[1] + b'@')),
                        127 => "^?".into(),
                        value => char::from(value).to_string(),
                    }),
            )
        } else {
            names::special(display_name).map(str::to_owned)
        };
        let key_name = key_name.or_else(|| {
            (!prefix.is_empty()).then(|| {
                format!(
                    "t_{}{}",
                    char::from(display_name[0]),
                    char::from(display_name[1])
                )
            })
        });
        if let Some(key_name) = key_name {
            label.push('<');
            label.push_str(prefix);
            label.push_str(&key_name);
            label.push('>');
        }
        label.push(' ');
        while label.len() < 17 {
            label.push(' ');
        }
        label.push_str(&display_code(code));
        messages.push(label);
        return Ok(true);
    }
    let value = assignment_value(suffix);
    let Some(value) = value else {
        return Err("E488: Trailing characters".into());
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

fn display_code(bytes: &[u8]) -> String {
    let mut text = String::new();
    let mut offset = 0;
    while offset < bytes.len() {
        let remaining = &bytes[offset..];
        let valid = match std::str::from_utf8(remaining) {
            Ok(value) => value,
            Err(error) if error.valid_up_to() > 0 => {
                std::str::from_utf8(&remaining[..error.valid_up_to()]).expect("valid prefix")
            }
            Err(_) => {
                text.push_str(&format!("<{:02x}>", remaining[0]));
                offset += 1;
                continue;
            }
        };
        for c in valid.chars() {
            match c {
                '\n' => text.push_str("^@"),
                '\0'..='\u{1f}' => {
                    text.push('^');
                    text.push(char::from(c as u8 + b'@'));
                }
                '\u{7f}' => text.push_str("^?"),
                '\u{80}'..='\u{9f}' => text.push_str(&format!("<{:02x}>", c as u32)),
                _ if rv_engine::native_unprintable(c as u32) => {
                    text.push_str(&format!("<{:04x}>", c as u32));
                }
                _ => text.push(c),
            }
        }
        offset += valid.len();
    }
    text
}
