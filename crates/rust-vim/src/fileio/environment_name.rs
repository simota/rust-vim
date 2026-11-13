use rv_engine::IdentifierCharacters;

pub(super) fn variable_name<'a>(
    input: &'a [u8],
    dollar: usize,
    limit: usize,
    identifiers: &IdentifierCharacters,
) -> Option<(&'a [u8], usize)> {
    let after_dollar = dollar + 1;
    let starts_brace = input.get(after_dollar) == Some(&b'{');
    let braced = starts_brace && !identifiers.contains(u32::from(b'{'));
    let start = after_dollar + usize::from(braced);
    let mut end = start;
    while end < input.len()
        && end - start < limit
        && if braced {
            input[end] != b'}'
        } else {
            identifiers.contains(u32::from(input[end]))
        }
    {
        end += 1;
    }
    if starts_brace && input.get(end) != Some(&b'}') {
        return None;
    }
    Some((&input[start..end], end + usize::from(starts_brace)))
}
