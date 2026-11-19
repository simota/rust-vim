use rv_core::{Buffer, ByteText, IoError};
use std::{os::unix::ffi::OsStrExt, path::Path};

pub(super) struct IgnorePatterns {
    patterns: Vec<IgnorePattern>,
    ignore_case: bool,
}
struct IgnorePattern {
    source: Vec<u8>,
    compiled: Option<CompiledPattern>,
}
pub(super) enum CompiledPattern {
    Matching {
        regex: Box<rv_regex::Regex>,
        allow_dirs: bool,
    },
    Invalid {
        message: String,
        conversion_failed: bool,
    },
}
impl CompiledPattern {
    pub(super) fn matches_name(
        &self,
        name: &[u8],
        check: &mut impl FnMut() -> Result<(), IoError>,
    ) -> Result<bool, IoError> {
        let Self::Matching { regex, .. } = self else {
            return Ok(false);
        };
        check()?;
        let snapshot = Buffer::with_empty_buffer(ByteText::from_bytes(name), false).snapshot();
        let result = regex.find(&snapshot, 0, None).map_err(regex_error)?;
        check()?;
        Ok(result.is_some())
    }
}
enum PatternError {
    Io(IoError),
    Invalid(String),
}
impl From<IoError> for PatternError {
    fn from(error: IoError) -> Self {
        Self::Io(error)
    }
}
impl IgnorePatterns {
    pub(super) fn from_setting(
        mut setting: &[u8],
        ignore_case: bool,
        check: &mut impl FnMut() -> Result<(), IoError>,
    ) -> Result<Self, IoError> {
        let mut patterns = Vec::new();
        while !setting.is_empty() {
            check()?;
            patterns.push(super::completion::option_part(&mut setting, b",", 99));
        }
        Ok(Self::new(patterns, ignore_case))
    }

    fn new(patterns: Vec<Vec<u8>>, ignore_case: bool) -> Self {
        Self {
            ignore_case,
            patterns: patterns
                .into_iter()
                .map(|source| IgnorePattern {
                    source,
                    compiled: None,
                })
                .collect(),
        }
    }
    pub fn matches(
        &mut self,
        full: &Path,
        short: &[u8],
        diagnostics: &mut Vec<String>,
        check: &mut impl FnMut() -> Result<(), IoError>,
    ) -> Result<bool, IoError> {
        for IgnorePattern { source, compiled } in &mut self.patterns {
            check()?;
            if compiled.is_none() {
                *compiled = Some(compile_pattern(source, self.ignore_case, check)?);
            }
            let compiled = compiled.as_ref().unwrap();
            let allow_dirs = match compiled {
                CompiledPattern::Matching { allow_dirs, .. } => allow_dirs,
                CompiledPattern::Invalid {
                    message,
                    conversion_failed,
                } => {
                    diagnostics.push(message.clone());
                    if *conversion_failed {
                        return Ok(false);
                    }
                    continue;
                }
            };
            let mut matches = |name: &[u8]| compiled.matches_name(name, check);
            if if *allow_dirs {
                matches(full.as_os_str().as_bytes())? || matches(short)?
            } else {
                matches(short.rsplit(|b| *b == b'/').next().unwrap())?
            } {
                return Ok(true);
            }
        }
        Ok(false)
    }
}
pub(super) fn compile_pattern(
    source: &[u8],
    ignore_case: bool,
    check: &mut impl FnMut() -> Result<(), IoError>,
) -> Result<CompiledPattern, IoError> {
    let (pattern, allow_dirs) = match file_pattern(source, check) {
        Ok(value) => value,
        Err(PatternError::Io(error)) => return Err(error),
        Err(PatternError::Invalid(message)) => {
            return Ok(CompiledPattern::Invalid {
                message,
                conversion_failed: true,
            });
        }
    };
    match rv_regex::Regex::compile_string(
        &pattern,
        rv_regex::CompileOptions {
            ignore_case,
            ..Default::default()
        },
    ) {
        Ok(regex) => Ok(CompiledPattern::Matching {
            regex: Box::new(regex),
            allow_dirs,
        }),
        Err(
            error @ rv_regex::Error::Parse {
                kind: rv_regex::ParseErrorKind::Invalid,
                ..
            },
        ) => Ok(CompiledPattern::Invalid {
            message: regex_error(error).0,
            conversion_failed: false,
        }),
        Err(error) => Err(regex_error(error)),
    }
}

fn regex_error(error: rv_regex::Error) -> IoError {
    IoError(
        error
            .native_message()
            .map_or_else(|| error.to_string(), str::to_owned),
    )
}

fn file_pattern(
    input: &[u8],
    check: &mut impl FnMut() -> Result<(), IoError>,
) -> Result<(String, bool), PatternError> {
    // Vim 8.2 fileio.c file_pat_to_reg_pat, Unix/UTF-8 branch.
    let mut result = Vec::new();
    let mut start = 0;
    if input.first() == Some(&b'*') {
        while input.get(start) == Some(&b'*') && start + 1 < input.len() {
            start += 1;
        }
    } else {
        result.push(b'^');
    }
    let mut end = input.len();
    let add_dollar = input.last() != Some(&b'*');
    if !add_dollar {
        while end > start + 1 && input[end - 1] == b'*' {
            end -= 1;
        }
    }
    let mut at = start;
    let mut nested = 0i32;
    let mut allow_dirs = false;
    while at < end && nested >= 0 {
        check()?;
        let byte = input[at];
        at += 1;
        match byte {
            b'*' => {
                result.extend_from_slice(b".*");
                while input.get(at) == Some(&b'*') {
                    at += 1;
                }
            }
            b'.' | b'~' => {
                result.push(b'\\');
                result.push(byte);
            }
            b'?' => result.push(b'.'),
            b'\\' => {
                let Some(&next) = input.get(at) else { break };
                at += 1;
                if next == b'?' || b",%# \t\r\n\x0b\x0c{}".contains(&next) {
                    result.push(next);
                } else if next == b'\\' && input.get(at..at + 2) == Some(b"\\{") {
                    result.extend_from_slice(b"\\{");
                    at += 2;
                } else {
                    allow_dirs |= next == b'/';
                    result.push(b'\\');
                    result.push(next);
                }
            }
            b'{' => {
                result.extend_from_slice(b"\\(");
                nested += 1;
            }
            b'}' => {
                result.extend_from_slice(b"\\)");
                nested -= 1;
            }
            b',' if nested != 0 => result.extend_from_slice(b"\\|"),
            _ => {
                allow_dirs |= byte == b'/';
                result.push(byte);
            }
        }
    }
    if nested != 0 {
        return Err(PatternError::Invalid(
            if nested < 0 {
                "E219: Missing {."
            } else {
                "E220: Missing }."
            }
            .into(),
        ));
    }
    if add_dollar {
        result.push(b'$');
    }
    Ok((
        ByteText::from_bytes(&result).buffer_text().into_owned(),
        allow_dirs,
    ))
}
