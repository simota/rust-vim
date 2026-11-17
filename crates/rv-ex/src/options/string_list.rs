pub(super) fn modify(old: &[u8], new: &[u8], operator: u8, unique: bool) -> Vec<u8> {
    let found = find_item(old, new);
    if operator == b'-' {
        let mut value = old.to_vec();
        if let Some(mut at) = found {
            let mut length = new.len();
            if at == 0 {
                if old.get(length) == Some(&b',') {
                    length += 1;
                }
            } else {
                at -= 1;
                length += 1;
            }
            value.drain(at..at + length);
        }
        return value;
    }
    if unique && found.is_some() {
        return old.to_vec();
    }
    let comma = !old.is_empty() && !new.is_empty();
    let separator = if comma { b",".as_slice() } else { b"" };
    if operator == b'+' {
        let mut length = old.len();
        if comma && length > 1 && old[length - 1] == b',' && old[length - 2] != b'\\' {
            length -= 1;
        }
        [&old[..length], separator, new].concat()
    } else {
        [new, separator, old].concat()
    }
}

fn find_item(old: &[u8], new: &[u8]) -> Option<usize> {
    // Vim 8.2 option.c find_dup_item: escaped commas do not start a new item.
    let mut backslashes = 0;
    for at in 0..old.len() {
        if (at == 0 || old[at - 1] == b',' && backslashes % 2 == 0)
            && old[at..].starts_with(new)
            && (at + new.len() == old.len() || old[at + new.len()] == b',')
        {
            return Some(at);
        }
        if (at > 1 && old[at - 1] == b'\\' && old[at - 2] != b',') || (at == 1 && old[0] == b'\\') {
            backslashes += 1;
        } else {
            backslashes = 0;
        }
    }
    None
}
