use super::{EncodeError, Encoding, FileFormat, FileOptions};
use std::io::{self, Write};

pub(super) struct Converted {
    pub bytes: Vec<u8>,
    pub ends: Vec<usize>,
}
#[derive(Debug)]
struct Chunk {
    end: usize,
    check: bool,
}
pub(crate) struct ShellInput {
    pub bytes: Vec<u8>,
    chunks: Vec<Chunk>,
}
impl ShellInput {
    pub(crate) fn single(bytes: Vec<u8>) -> Self {
        let end = bytes.len();
        Self {
            bytes,
            chunks: vec![Chunk { end, check: false }],
        }
    }
    pub(crate) fn write_to(
        &self,
        writer: &mut impl Write,
        mut interrupted: impl FnMut() -> bool,
    ) -> io::Result<bool> {
        let mut start = 0;
        for chunk in &self.chunks {
            writer.write_all(&self.bytes[start..chunk.end])?;
            if chunk.check && interrupted() {
                return Ok(true);
            }
            start = chunk.end;
        }
        Ok(false)
    }
}

pub(crate) fn encode(
    text: rv_core::ByteText,
    options: FileOptions,
    binary: bool,
) -> Result<ShellInput, EncodeError> {
    let japanese = matches!(
        options.encoding,
        Encoding::Cp932
            | Encoding::Ms932(_)
            | Encoding::Windows31j(_)
            | Encoding::Sjis
            | Encoding::EucJp
    );
    if japanese && text.has_raw_bytes() {
        return Err(EncodeError);
    }
    let raw = super::encode_shell_output(
        text,
        FileOptions {
            encoding: Encoding::Internal,
            bom: false,
            ..options.clone()
        },
        binary,
    )?;
    let eol = if options.format == FileFormat::Mac {
        b'\r'
    } else {
        b'\n'
    };
    let checks: Vec<_> = raw
        .chunks(8192)
        .map(|chunk| chunk.len() == 8192 && chunk.last() == Some(&eol))
        .collect();
    let converted = match &options.encoding {
        Encoding::Latin1 => super::latin1_shell::encode_chunked(&raw),
        Encoding::Named(name) => super::named::encode_chunked(name, &raw)?,
        encoding if japanese => {
            let input = std::str::from_utf8(&raw).map_err(|_| EncodeError)?;
            let mut output = Vec::new();
            let mut ends = Vec::new();
            let mut start = 0;
            for chunk in raw.chunks(8192) {
                let at = ends.len() * 8192 + chunk.len();
                let mut end = at;
                while !input.is_char_boundary(end) {
                    end -= 1;
                }
                output.extend(super::encode_output(
                    &input[start..end],
                    FileOptions {
                        encoding: encoding.clone(),
                        format: FileFormat::Unix,
                        endofline: false,
                        bom: false,
                    },
                    false,
                )?);
                ends.push(output.len());
                start = end;
            }
            Converted {
                bytes: output,
                ends,
            }
        }
        _ => Converted {
            ends: raw
                .chunks(8192)
                .scan(0, |at, chunk| {
                    *at += chunk.len();
                    Some(*at)
                })
                .collect(),
            bytes: raw,
        },
    };
    let mut bytes = if options.bom && !binary {
        match &options.encoding {
            Encoding::Utf8 | Encoding::Internal => vec![0xef, 0xbb, 0xbf],
            Encoding::Named(name) => super::unicode::bom(name).unwrap_or_default(),
            _ => Vec::new(),
        }
    } else {
        Vec::new()
    };
    let prefix = bytes.len();
    let mut chunks = Vec::new();
    if prefix > 0 {
        chunks.push(Chunk {
            end: prefix,
            check: false,
        });
    }
    for (end, check) in converted.ends.into_iter().zip(checks) {
        chunks.push(Chunk {
            end: prefix + end,
            check,
        });
    }
    if prefix == 0 {
        bytes = converted.bytes;
    } else {
        bytes.extend(converted.bytes);
    }
    Ok(ShellInput { bytes, chunks })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interrupt_check_follows_a_full_line_ending_flush_not_the_encoded_size() {
        for (format, length, stops) in [
            (FileFormat::Unix, 8191, true),
            (FileFormat::Unix, 8192, false),
            (FileFormat::Unix, 16383, true),
            (FileFormat::Unix, 140000, false),
            (FileFormat::Dos, 8190, true),
            (FileFormat::Dos, 8191, false),
            (FileFormat::Mac, 8191, true),
        ] {
            for encoding in [
                Encoding::Utf8,
                Encoding::Latin1,
                Encoding::Named("utf-16le".into()),
            ] {
                for bom in [false, true] {
                    let plan = encode(
                        "A".repeat(length).into(),
                        FileOptions {
                            encoding: encoding.clone(),
                            format,
                            endofline: true,
                            bom,
                        },
                        false,
                    )
                    .unwrap();
                    let mut calls = 0;
                    let mut written = Vec::new();
                    assert_eq!(
                        plan.write_to(&mut written, || {
                            calls += 1;
                            true
                        })
                        .unwrap(),
                        stops
                    );
                    assert_eq!(calls, usize::from(stops));
                    // One-line fixtures either stop after the final full chunk
                    // or finish with a short suffix; neither loses any bytes.
                    assert_eq!(written, plan.bytes);
                }
            }
        }
    }

    #[test]
    fn converted_write_lengths_match_the_native_six_chunk_observation() {
        for (encoding, full, tail, prefix) in [
            (Encoding::Utf8, 8192, 7040, 3),
            (Encoding::Latin1, 5120, 4400, 0),
            (Encoding::Cp932, 6656, 5720, 0),
            (Encoding::EucJp, 6656, 5720, 0),
            (Encoding::Sjis, 6656, 5720, 0),
            (Encoding::Named("utf-16le".into()), 10240, 8800, 2),
            (Encoding::Named("ucs-4".into()), 20480, 17600, 4),
            (Encoding::Named("iso-2022-jp".into()), 9728, 8360, 0),
        ] {
            let plan = encode(
                "abcdef日本語\n".repeat(3000).trim_end_matches('\n').into(),
                FileOptions {
                    encoding,
                    format: FileFormat::Unix,
                    endofline: true,
                    bom: true,
                },
                false,
            )
            .unwrap();
            let mut start = 0;
            let lengths: Vec<_> = plan
                .chunks
                .iter()
                .map(|chunk| {
                    let size = chunk.end - start;
                    start = chunk.end;
                    size
                })
                .collect();
            let mut expected = vec![full; 5];
            expected.push(tail);
            if prefix > 0 {
                expected.insert(0, prefix);
            }
            assert_eq!(lengths, expected);
            let mut written = Vec::new();
            let mut polls = 0;
            assert!(
                plan.write_to(&mut written, || {
                    polls += 1;
                    true
                })
                .unwrap()
            );
            assert_eq!(polls, 1);
            assert_eq!(written.len(), prefix + full);
        }
    }

    #[test]
    fn a_failed_write_does_not_poll_or_masquerade_as_an_interrupt() {
        struct Fails;
        impl Write for Fails {
            fn write(&mut self, _: &[u8]) -> io::Result<usize> {
                Err(io::Error::other("write failed"))
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let plan = encode("A".repeat(8191).into(), FileOptions::default(), false).unwrap();
        let mut polls = 0;
        let error = plan
            .write_to(&mut Fails, || {
                polls += 1;
                true
            })
            .unwrap_err();
        assert_eq!(error.to_string(), "write failed");
        assert_eq!(polls, 0);
    }
}
