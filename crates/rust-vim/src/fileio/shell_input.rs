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
    encode_controlled(text, options, binary, || false)
        .map(|plan| plan.expect("uninterrupted encoding"))
}
pub(crate) fn encode_controlled(
    text: rv_core::ByteText,
    options: FileOptions,
    binary: bool,
    mut interrupted: impl FnMut() -> bool,
) -> Result<Option<ShellInput>, EncodeError> {
    let japanese = matches!(
        options.encoding,
        Encoding::Cp932
            | Encoding::Ms932(_)
            | Encoding::Windows31j(_)
            | Encoding::Sjis
            | Encoding::EucJp
    );
    let first_raw = (japanese && text.has_raw_bytes())
        .then(|| {
            text.as_str().char_indices().find_map(|(at, _)| {
                text.raw_byte_at(at).map(|_| {
                    at + if options.format == FileFormat::Dos {
                        text.as_str()[..at]
                            .bytes()
                            .filter(|byte| *byte == b'\n')
                            .count()
                    } else {
                        0
                    }
                })
            })
        })
        .flatten();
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
    let mut was_interrupted = false;
    let mut check = |index: usize| {
        if checks[index] && interrupted() {
            was_interrupted = true;
            Err(EncodeError)
        } else {
            Ok(())
        }
    };
    let converted: Result<Converted, EncodeError> = (|| {
        Ok(match &options.encoding {
            Encoding::Latin1 => super::latin1_shell::encode_chunked_controlled(&raw, &mut check)?,
            Encoding::Named(name) => {
                super::named::encode_shell_chunked_controlled(name, &raw, &mut check)?
            }
            encoding if japanese => {
                let mut output = Vec::new();
                let mut ends = Vec::new();
                for checking in [true, false] {
                    let mut start = 0;
                    for (index, chunk) in raw.chunks(8192).enumerate() {
                        let at = index * 8192 + chunk.len();
                        if first_raw.is_some_and(|bad| bad < at) {
                            return Err(EncodeError);
                        }
                        let end = match std::str::from_utf8(&raw[start..at]) {
                            Ok(_) => at,
                            Err(error) if error.error_len().is_none() => {
                                start + error.valid_up_to()
                            }
                            Err(_) => return Err(EncodeError),
                        };
                        let converted = super::encode_output(
                            std::str::from_utf8(&raw[start..end]).map_err(|_| EncodeError)?,
                            FileOptions {
                                encoding: encoding.clone(),
                                format: FileFormat::Unix,
                                endofline: false,
                                bom: false,
                            },
                            false,
                        )?;
                        if checking {
                            check(index)?;
                        } else {
                            output.extend(converted);
                            ends.push(output.len());
                        }
                        start = end;
                    }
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
        })
    })();
    let converted = match converted {
        Ok(converted) => converted,
        Err(_) if was_interrupted => return Ok(None),
        Err(error) => return Err(error),
    };
    let mut bytes = if options.bom && !binary {
        match &options.encoding {
            Encoding::Utf8 | Encoding::Internal => vec![0xef, 0xbb, 0xbf],
            Encoding::Named(name) => super::unicode::bom(name.as_str()).unwrap_or_default(),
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
    Ok(Some(ShellInput { bytes, chunks }))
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

#[cfg(test)]
mod checking_tests {
    use super::*;
    #[test]
    fn conversion_checking_stops_before_any_write_plan_is_returned() {
        for encoding in [
            Encoding::Latin1,
            Encoding::Cp932,
            Encoding::EucJp,
            Encoding::Sjis,
            Encoding::Named("utf-16le".into()),
            Encoding::Named("iso-2022-jp".into()),
        ] {
            let mut calls = 0;
            let result = encode_controlled(
                "A".repeat(8191).into(),
                FileOptions {
                    encoding: encoding.clone(),
                    ..Default::default()
                },
                false,
                || {
                    calls += 1;
                    true
                },
            )
            .unwrap();
            assert!(result.is_none(), "{encoding:?}");
            assert_eq!(calls, 1, "{encoding:?}");
        }
    }
    #[test]
    fn checking_uses_input_eol_chunks_and_does_not_reject_later_bad_input_first() {
        for encoding in [Encoding::Cp932, Encoding::EucJp, Encoding::Sjis] {
            let text = format!("{}\n😀", "A".repeat(8191));
            let stopped = encode_controlled(
                text.into(),
                FileOptions {
                    encoding: encoding.clone(),
                    ..Default::default()
                },
                false,
                || true,
            );
            assert!(matches!(stopped, Ok(None)), "{encoding:?}");
            let mut bytes = vec![b'A'; 8191];
            bytes.extend_from_slice(b"\n\xff");
            assert!(matches!(
                encode_controlled(
                    rv_core::ByteText::from_bytes(&bytes),
                    FileOptions {
                        encoding,
                        ..Default::default()
                    },
                    false,
                    || true
                ),
                Ok(None)
            ));
        }
    }
    #[test]
    fn checking_boundaries_skip_plain_utf8_bom_cr_flushes_and_short_tails() {
        for encoding in [
            Encoding::Utf8,
            Encoding::Internal,
            Encoding::Latin1,
            Encoding::Cp932,
            Encoding::EucJp,
            Encoding::Sjis,
            Encoding::Named("utf-16le".into()),
            Encoding::Named("iso-2022-jp".into()),
        ] {
            for (format, length, checkpoint) in [
                (FileFormat::Unix, 8191, true),
                (FileFormat::Unix, 8192, false),
                (FileFormat::Unix, 16383, true),
                (FileFormat::Unix, 140000, false),
                (FileFormat::Dos, 8190, true),
                (FileFormat::Dos, 8191, false),
                (FileFormat::Mac, 8191, true),
            ] {
                for bom in [false, true] {
                    let converted = !matches!(encoding, Encoding::Utf8 | Encoding::Internal);
                    let stops = converted && checkpoint;
                    let mut calls = 0;
                    let result = encode_controlled(
                        "A".repeat(length).into(),
                        FileOptions {
                            encoding: encoding.clone(),
                            format,
                            bom,
                            ..Default::default()
                        },
                        false,
                        || {
                            calls += 1;
                            true
                        },
                    )
                    .unwrap();
                    assert_eq!(
                        result.is_none(),
                        stops,
                        "{encoding:?}/{format:?}/{length}/{bom}"
                    );
                    assert_eq!(calls, usize::from(stops));
                }
            }
        }
    }
    #[test]
    fn an_error_in_the_current_conversion_chunk_precedes_its_interrupt_poll() {
        for encoding in [
            Encoding::Cp932,
            Encoding::EucJp,
            Encoding::Sjis,
            Encoding::Named("iso-2022-jp".into()),
        ] {
            let mut calls = 0;
            let text = format!("😀{}", "A".repeat(8187));
            assert!(
                encode_controlled(
                    text.into(),
                    FileOptions {
                        encoding,
                        ..Default::default()
                    },
                    false,
                    || {
                        calls += 1;
                        true
                    }
                )
                .is_err()
            );
            assert_eq!(calls, 0);
        }
    }
}
