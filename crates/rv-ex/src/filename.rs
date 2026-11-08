/// Vimの順序制約に従い、文字列だけで解決できる修飾子を消費する。
pub(crate) fn lexical_modifiers(name: &str, modifiers: &str) -> (String, usize) {
    let (value, used) = lexical_modifiers_bytes(name.as_bytes(), modifiers);
    (
        String::from_utf8(value).expect("ASCII path delimiters preserve UTF-8"),
        used,
    )
}

pub(crate) fn lexical_modifiers_bytes(name: &[u8], modifiers: &str) -> (Vec<u8>, usize) {
    let mut name = name.to_vec();
    let mut used = 0;
    while modifiers[used..].starts_with(":h") {
        used += 2;
        name = match name.iter().rposition(|&b| b == b'/') {
            Some(at) => {
                let end = name[..at]
                    .iter()
                    .rposition(|&b| b != b'/')
                    .map_or(0, |n| n + 1);
                let head = &name[..end];
                if head.is_empty() {
                    b"/".to_vec()
                } else {
                    head.to_vec()
                }
            }
            None => b".".to_vec(),
        };
    }
    if modifiers[used..].starts_with(":8") {
        used += 2;
    }
    let tail = name.iter().rposition(|&b| b == b'/').map_or(0, |at| at + 1);
    let mut start = 0;
    let mut end = name.len();
    if modifiers[used..].starts_with(":t") {
        used += 2;
        start = tail;
    }
    while modifiers[used..].starts_with(":e") || modifiers[used..].starts_with(":r") {
        let extension = modifiers.as_bytes()[used + 1] == b'e';
        let search_end = if extension && start > tail {
            start - 1
        } else {
            end
        };
        let dot = name[..search_end]
            .iter()
            .rposition(|&b| b == b'.')
            .filter(|&at| at > tail);
        if extension {
            if let Some(dot) = dot {
                start = dot + 1;
            } else if start <= tail {
                end = start;
            }
        } else if let Some(dot) = dot.filter(|&at| at > start.max(tail)) {
            end = dot;
        }
        used += 2;
    }
    (name[start..end].to_vec(), used)
}
