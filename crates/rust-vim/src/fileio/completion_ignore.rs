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
    let (pattern, allow_dirs) = match rv_regex::convert_file_pattern(source, check) {
        Ok(value) => value,
        Err(rv_regex::FilePatternError::Io(error)) => return Err(error),
        Err(rv_regex::FilePatternError::Invalid(message)) => {
            return Ok(CompiledPattern::Invalid {
                message: message.into(),
                conversion_failed: true,
            });
        }
    };
    match rv_regex::Regex::compile_string(
        &pattern.buffer_text(),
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
