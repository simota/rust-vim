use crate::{Editor, Effect, FileCommand, ShellIoMode};
pub use rv_core::{Encoding, FileFormat};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadCharBehavior {
    Keep,
    Drop,
    Replace(u8),
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileIoOptions {
    pub encoding: Option<Encoding>,
    pub format: Option<FileFormat>,
    pub bad_char: Option<BadCharBehavior>,
    pub read_edit: bool,
}
impl Editor {
    pub fn execute_file_command_configured(
        &mut self,
        command: FileCommand,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.execute_file_command(command)?;
        if overrides != FileIoOptions::default() {
            for effect in &mut effects {
                match effect {
                    Effect::LoadFile { request, path } => {
                        self.configure_read_edit(*request, overrides.read_edit);
                        *effect = Effect::LoadFileConfigured {
                            request: *request,
                            path: path.clone(),
                            options: overrides,
                        };
                    }
                    Effect::SaveFile { options, .. } => {
                        if let Some(format) = overrides.format {
                            options.format.format = format;
                        }
                        if let Some(encoding) = overrides.encoding {
                            options.format.encoding = encoding;
                        }
                    }
                    _ => {}
                }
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
            if let Effect::RunFilter { shell_io, .. } = effect {
                shell_io.file_options = overrides;
            }
        }
        self.configure_filter_read_edit(overrides.read_edit);
        Ok(effects)
    }
}
