/// Vimの順序制約に従い、文字列だけで解決できる修飾子を消費する。
pub(crate) fn lexical_modifiers(name: &str, modifiers: &str) -> (String, usize) {
    let mut name = name.to_owned();
    let mut used = 0;
    while modifiers[used..].starts_with(":h") {
        used += 2;
        name = match name.rfind('/') {
            Some(at) => {
                let head = name[..at].trim_end_matches('/');
                if head.is_empty() {
                    "/".into()
                } else {
                    head.into()
                }
            }
            None => ".".into(),
        };
    }
    let tail = name.rfind('/').map_or(0, |at| at + 1);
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
        let dot = name.as_bytes()[..search_end]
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
    (name[start..end].into(), used)
}
