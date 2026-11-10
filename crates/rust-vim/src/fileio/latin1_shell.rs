// Vim's tempfile writer retains its UTF-8 remainder across the checking pass.
// Latin1 conversion is in-place, including when that remainder is malformed.
pub(super) fn encode(bytes: &[u8]) -> Vec<u8> {
    encode_chunked(bytes).bytes
}
pub(super) fn encode_chunked(bytes: &[u8]) -> super::shell_input::Converted {
    encode_chunked_controlled(bytes, |_| Ok(())).expect("uninterrupted Latin1 conversion")
}
pub(super) fn encode_chunked_controlled(
    bytes: &[u8],
    mut check: impl FnMut(usize) -> Result<(), super::EncodeError>,
) -> Result<super::shell_input::Converted, super::EncodeError> {
    let mut ends = Vec::new();
    let mut rest = Vec::new();
    let mut output = Vec::with_capacity(bytes.len());
    for checking in [true, false] {
        for (index, chunk) in bytes.chunks(8192).enumerate() {
            let length = chunk.len();
            let mut buffer = chunk.to_vec();
            buffer.resize(length + 30, 0);
            let mut at = 0;
            let mut to = 0;
            while at < length {
                let (consumed, value) = if at == 0 && !rest.is_empty() {
                    let previous = rest.len();
                    let mut combined = rest.clone();
                    combined.extend_from_slice(&buffer[..(30 - previous).min(length)]);
                    let (consumed, value) = unit(&combined);
                    if consumed > previous + length {
                        rest.extend_from_slice(&buffer[..length]);
                        break;
                    }
                    if consumed >= previous {
                        rest.clear();
                        (consumed - previous, value)
                    } else {
                        rest.drain(..consumed);
                        (0, value)
                    }
                } else {
                    let (consumed, value) = unit(&buffer[at..length]);
                    if consumed > length - at {
                        rest = buffer[at..length].to_vec();
                        break;
                    }
                    (consumed, value)
                };
                buffer[to] = u8::try_from(value).unwrap_or(0xbf);
                to += 1;
                at += consumed;
            }
            if checking {
                check(index)?;
            } else {
                output.extend_from_slice(&buffer[..to]);
                ends.push(output.len());
            }
        }
    }
    Ok(super::shell_input::Converted {
        bytes: output,
        ends,
    })
}

fn unit(bytes: &[u8]) -> (usize, u32) {
    let first = bytes[0];
    let length = match first {
        0xc0..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf7 => 4,
        0xf8..=0xfb => 5,
        0xfc..=0xfd => 6,
        _ => return (1, u32::from(first)),
    };
    if bytes[1..length.min(bytes.len())]
        .iter()
        .any(|byte| byte & 0xc0 != 0x80)
    {
        return (1, u32::from(first));
    }
    if length > bytes.len() {
        return (length, 0);
    }
    let mut value = u32::from(first & (0x7f >> length));
    for byte in &bytes[1..length] {
        value = (value << 6) | u32::from(byte & 0x3f);
    }
    (length, value)
}
