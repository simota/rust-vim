use super::{EncodeError, SHIFT_JIS, decode_euc_jp, encode_euc_jp};

pub(super) fn decode_unit(unit: &[u8]) -> Option<String> {
    match unit {
        [0x5c] => Some("¥".into()),
        [0x7e] => Some("‾".into()),
        [byte] if *byte < 0x80 || (0xa1..=0xdf).contains(byte) => SHIFT_JIS
            .decode_without_bom_handling_and_without_replacement(unit)
            .map(|text| text.into_owned()),
        [first, second]
            if matches!(first, 0x81..=0x9f | 0xe0..=0xea)
                && matches!(second, 0x40..=0x7e | 0x80..=0xfc) =>
        {
            let mut row = (first - if *first < 0xa0 { 0x81 } else { 0xc1 }) * 2 + 0x21;
            let column = if *second >= 0x9f {
                row += 1;
                second - 0x7e
            } else {
                second - 0x1f - u8::from(*second > 0x7e)
            };
            decode_euc_jp(&[row | 0x80, column | 0x80])
        }
        _ => None,
    }
}

pub(super) fn encode(text: &str) -> Result<Vec<u8>, EncodeError> {
    let mut output = Vec::new();
    for c in text.chars() {
        match c {
            '\0'..='\u{7f}' => output.push(c as u8),
            '¥' => output.push(0x5c),
            '‾' => output.push(0x7e),
            '￠' => output.extend_from_slice(&[0x81, 0x91]),
            '￡' => output.extend_from_slice(&[0x81, 0x92]),
            '￢' => output.extend_from_slice(&[0x81, 0xca]),
            _ => {
                let mut buffer = [0; 4];
                let encoded = encode_euc_jp(c.encode_utf8(&mut buffer))?;
                match encoded.as_slice() {
                    [0x8e, byte] => output.push(*byte),
                    [first, second]
                        if (0xa1..=0xf4).contains(first) && (0xa1..=0xfe).contains(second) =>
                    {
                        let row = first - 0xa1;
                        output.push(row / 2 + if row < 62 { 0x81 } else { 0xc1 });
                        let column = second - 0xa1;
                        output.push(if row % 2 == 0 {
                            column + 0x40 + u8::from(column >= 63)
                        } else {
                            column + 0x9f
                        });
                    }
                    _ => return Err(EncodeError),
                }
            }
        }
    }
    Ok(output)
}
