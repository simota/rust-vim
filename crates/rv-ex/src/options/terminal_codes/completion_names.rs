use rv_engine::{ByteText, Editor};

pub(crate) fn names(editor: &Editor, bracket: bool) -> Vec<ByteText> {
    let mut input: Vec<_> = editor
        .effective_terminal_codes()
        .filter(|(name, bytes)| {
            !bytes.is_empty()
                && name
                    .iter()
                    .all(|byte| byte.is_ascii_graphic() || *byte == b' ')
                && !super::OUTPUT_CODES.contains(name)
        })
        .map(|(name, _)| name)
        .collect();
    input.sort_unstable();
    let mut names: Vec<_> = super::OUTPUT_CODES
        .iter()
        .copied()
        .chain(input)
        .map(|name| {
            let mut bytes = Vec::new();
            if bracket {
                bytes.push(b'<');
            }
            bytes.extend_from_slice(b"t_");
            bytes.extend_from_slice(&name);
            if bracket {
                bytes.push(b'>');
            }
            ByteText::from_bytes(&bytes)
        })
        .collect();
    if bracket {
        names.extend(
            include_str!("completion_names.txt")
                .lines()
                .map(ByteText::from),
        );
    }
    names
}
