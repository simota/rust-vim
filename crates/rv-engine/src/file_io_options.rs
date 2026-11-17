use crate::{Editor, Effect, FileCommand, ShellIoMode};
pub use rv_core::{Encoding, EncodingPrefix, FileFormat};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadCharBehavior {
    Keep,
    Drop,
    Replace(u8),
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileIoOptions {
    pub binary: Option<bool>,
    pub default_binary: bool,
    pub keep_bom: bool,
    pub encoding: Option<Encoding>,
    pub missing_encoding: Option<Encoding>,
    pub format: Option<FileFormat>,
    pub bad_char: Option<BadCharBehavior>,
    pub read_edit: bool,
}
impl FileIoOptions {
    pub fn is_binary(&self) -> bool {
        self.binary.unwrap_or(self.default_binary)
    }
}
impl Editor {
    pub fn readonly(&self) -> bool {
        matches!(
            self.option("readonly"),
            Some(crate::OptionValue::Bool(true))
        )
    }
    pub(super) fn set_buffer_readonly(&mut self, buffer: crate::BufferId, value: bool) {
        self.readonly_warned.remove(&buffer);
        self.buffer_options
            .get_mut(&buffer)
            .expect("buffer options")
            .insert("readonly", crate::OptionValue::Bool(value));
    }
    pub(super) fn record_read_eol(&mut self, buffer: crate::BufferId, line: Option<usize>) {
        if let Some(line) = line {
            self.no_eol_lines.insert(buffer, line);
        } else {
            self.no_eol_lines.remove(&buffer);
        }
    }
    pub(super) fn write_endofline(&self, end: usize, binary: bool) -> bool {
        !((end == self.buffer().line_count() && !self.file_options().endofline)
            || (binary
                && self
                    .no_eol_lines
                    .get(&self.windows[self.active_window].buffer)
                    == Some(&end)))
    }
    pub fn binary(&self) -> bool {
        self.binary_for(self.windows[self.active_window].buffer)
    }
    pub(super) fn binary_for(&self, buffer: crate::BufferId) -> bool {
        matches!(
            self.buffer_options
                .get(&buffer)
                .and_then(|values| values.get("binary")),
            Some(crate::OptionValue::Bool(true))
        )
    }
    pub(super) fn set_buffer_binary(&mut self, buffer: crate::BufferId, value: bool) {
        self.buffer_options
            .get_mut(&buffer)
            .expect("buffer options")
            .insert("binary", crate::OptionValue::Bool(value));
    }
    pub fn execute_file_command_configured(
        &mut self,
        command: FileCommand,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.execute_file_command(command)?;
        if effects
            .iter()
            .any(|effect| matches!(effect, Effect::WarnReadonly { .. }))
        {
            self.configure_readonly_io(overrides.clone());
        }
        for effect in &mut effects {
            match effect {
                Effect::LoadFile { request, path }
                | Effect::LoadFileConfigured { request, path, .. } => {
                    let options = self.configure_file_read(*request, overrides.clone());
                    if options != FileIoOptions::default() {
                        *effect = Effect::LoadFileConfigured {
                            request: *request,
                            path: path.clone(),
                            options,
                        };
                    }
                }
                Effect::SaveFile {
                    options,
                    request,
                    snapshot,
                    ..
                } => {
                    options.binary = overrides.binary.unwrap_or(options.binary);
                    options.format.format = overrides.format.unwrap_or(if options.binary {
                        FileFormat::Unix
                    } else {
                        self.file_options().format
                    });
                    if let Some(encoding) = overrides.encoding.clone() {
                        options.format.encoding = encoding;
                    }
                    if let Some(end) = self
                        .pending_save
                        .as_ref()
                        .filter(|p| p.request == *request)
                        .map(|p| p.end_line)
                    {
                        options.format.endofline = self.write_endofline(end, options.binary)
                            && !snapshot.is_empty_buffer();
                    }
                }
                _ => {}
            }
        }
        Ok(effects)
    }
    pub fn execute_shell_io_os_configured(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.execute_shell_io_os(command, lines, mode, diagnostic)?;
        for effect in &mut effects {
            let effect = match effect {
                Effect::PrepareFilter { filter, .. } => filter.as_mut(),
                effect => effect,
            };
            if let Effect::RunFilter { shell_io, .. } = effect {
                shell_io.file_options = FileIoOptions {
                    default_binary: self.binary(),
                    ..overrides.clone()
                };
            }
        }
        self.configure_readonly_io(FileIoOptions {
            default_binary: self.binary(),
            ..overrides.clone()
        });
        self.configure_filter_options(overrides);
        Ok(effects)
    }
}
