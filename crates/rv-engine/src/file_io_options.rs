mod formats;
use crate::{Editor, Effect, FileCommand, ShellIoMode};
pub use formats::FileFormats;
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
    pub encodings: Option<Box<[Encoding]>>,
    pub missing_encoding: Option<Encoding>,
    pub format: Option<FileFormat>,
    pub formats: Option<FileFormats>,
    pub bad_char: Option<BadCharBehavior>,
    pub read_edit: bool,
}
impl FileIoOptions {
    pub fn read_default_format(&self) -> FileFormat {
        self.format
            .unwrap_or_else(|| self.formats.map_or(FileFormat::Unix, FileFormats::first))
    }
    pub fn is_binary(&self) -> bool {
        self.binary.unwrap_or(self.default_binary)
    }
}
impl Editor {
    pub(super) fn inherited_file_format(&self, buffer: Option<crate::BufferId>) -> FileFormat {
        use std::os::unix::ffi::OsStrExt;
        if let Some(buffer) = buffer {
            return self.file_options_for(buffer).format;
        }
        let Some(crate::OptionValue::Str(value)) = self.global_option("fileformat") else {
            unreachable!("fileformat type")
        };
        match value.as_bytes() {
            b"" => FileFormat::Empty,
            b"unix" => FileFormat::Unix,
            b"dos" => FileFormat::Dos,
            b"mac" => FileFormat::Mac,
            _ => unreachable!("validated format"),
        }
    }
    pub(super) fn new_file_format(&self) -> FileFormat {
        let Some(crate::OptionValue::Str(value)) = self.global_option("fileformats") else {
            unreachable!("fileformats type")
        };
        FileFormats::parse(value)
            .expect("validated formats")
            .map_or_else(|| self.inherited_file_format(None), FileFormats::first)
    }
    pub(super) fn configure_file_formats(
        &self,
        options: &mut FileIoOptions,
        buffer: Option<crate::BufferId>,
    ) {
        if options.format.is_some() || options.formats.is_some() {
            return;
        }
        let Some(crate::OptionValue::Str(value)) = self.global_option("fileformats") else {
            unreachable!("fileformats type")
        };
        let formats = FileFormats::parse(value)
            .expect("validated formats")
            .unwrap_or_else(|| FileFormats::fixed(self.inherited_file_format(buffer)));
        if formats != FileFormats::default() {
            options.formats = Some(formats);
        }
    }
    pub(super) fn configure_file_encodings(
        &self,
        options: &mut FileIoOptions,
        buffer: Option<crate::BufferId>,
    ) {
        use std::os::unix::ffi::OsStrExt;
        if options.encodings.is_some() {
            return;
        }
        let Some(crate::OptionValue::Str(value)) = self.global_option("fileencodings") else {
            unreachable!("fileencodings type")
        };
        let default = &crate::option_definition("fileencodings")
            .expect("fileencodings definition")
            .default;
        if self.global_option("fileencodings") == Some(default) {
            return;
        }
        if value.is_empty() {
            let fallback = buffer
                .map(|buffer| &self.buffer_options[&buffer]["fileencoding"])
                .unwrap_or_else(|| self.global_option("fileencoding").expect("fileencoding"));
            let crate::OptionValue::Str(name) = fallback else {
                unreachable!("fileencoding type")
            };
            options.encodings = Some(
                vec![Encoding::from_name(&rv_core::ByteText::from_bytes(
                    name.as_bytes(),
                ))]
                .into_boxed_slice(),
            );
            return;
        }
        let encodings: Vec<_> = value
            .as_bytes()
            .split(|&byte| byte == b',')
            .map(|name| Encoding::from_name(&rv_core::ByteText::from_bytes(name)))
            .collect();
        if encodings.as_slice()
            != [
                Encoding::Utf8,
                Encoding::Cp932,
                Encoding::EucJp,
                Encoding::Latin1,
            ]
        {
            options.encodings = Some(encodings.into_boxed_slice());
        }
    }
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
    pub(super) fn write_endofline(
        &self,
        buffer: crate::BufferId,
        end: usize,
        binary: bool,
    ) -> bool {
        !((end == self.buffers[buffer].line_count() && !self.file_options_for(buffer).endofline)
            || (binary && self.no_eol_lines.get(&buffer) == Some(&end)))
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
    pub(super) fn set_buffer_binary(
        &mut self,
        buffer: crate::BufferId,
        value: bool,
        explicit: bool,
    ) {
        let was_binary = self.binary_for(buffer);
        let values = self
            .buffer_options
            .get_mut(&buffer)
            .expect("buffer options");
        if explicit {
            crate::options::update_options_for_binary(values, was_binary, value);
        }
        values.insert("binary", crate::OptionValue::Bool(value));
    }
    pub fn execute_file_command_configured(
        &mut self,
        command: FileCommand,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        self.execute_file_command_configured_with_silence(
            command,
            overrides,
            crate::ExSilence::Inherit,
        )
    }

    pub fn execute_file_command_configured_with_silence(
        &mut self,
        command: FileCommand,
        overrides: FileIoOptions,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        if let FileCommand::Edit { path, force: false } = &command
            && self.autowrite_all()
            && self.is_modified()
            && !self.current_buffer_is_shared()
            && !self.keep_hidden_buffers()
        {
            return self.begin_autowrite(crate::saving::AfterAutoWrite::Edit(
                path.clone(),
                overrides,
                silence,
            ));
        }
        let effects = self.dispatch_file_command(command, silence)?;
        Ok(self.configure_file_effects(effects, overrides))
    }

    pub(super) fn configure_file_effects(
        &mut self,
        mut effects: Vec<Effect>,
        overrides: FileIoOptions,
    ) -> Vec<Effect> {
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
                    if let Some(encoding) = overrides.encoding.clone() {
                        options.format.encoding = encoding;
                    }
                    if let Some(pending) =
                        self.pending_save.as_ref().filter(|p| p.request == *request)
                    {
                        options.format.format = overrides.format.unwrap_or_else(|| {
                            if options.binary {
                                FileFormat::Unix
                            } else {
                                self.file_options_for(pending.buffer).format
                            }
                        });
                        options.format.endofline =
                            self.write_endofline(pending.buffer, pending.end_line, options.binary)
                                && !snapshot.is_empty_buffer();
                        self.pending_save
                            .as_mut()
                            .expect("matching pending save")
                            .set_output_format(&options.format);
                    }
                }
                _ => {}
            }
        }
        effects
    }
    pub fn execute_shell_io_os_configured(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        self.execute_shell_io_configured_with_silence(
            command,
            lines,
            mode,
            diagnostic,
            overrides,
            crate::ExSilence::Inherit,
        )
    }

    pub fn execute_shell_io_configured_with_silence(
        &mut self,
        command: &std::ffi::OsStr,
        lines: std::ops::Range<usize>,
        mode: ShellIoMode,
        diagnostic: Option<String>,
        mut overrides: FileIoOptions,
        silence: crate::ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.configure_file_encodings(
            &mut overrides,
            Some(self.windows[self.active_window].buffer),
        );
        self.configure_file_formats(
            &mut overrides,
            Some(self.windows[self.active_window].buffer),
        );
        let mut effects =
            self.execute_shell_io_with_silence(command, lines, mode, diagnostic, silence, false)?;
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
