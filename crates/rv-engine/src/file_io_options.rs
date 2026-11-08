use crate::{Editor, Effect, FileCommand, ShellIoMode};
pub use rv_core::FileFormat;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileIoOptions {
    pub format: Option<FileFormat>,
}
impl Editor {
    pub fn execute_file_command_configured(
        &mut self,
        command: FileCommand,
        overrides: FileIoOptions,
    ) -> Result<Vec<Effect>, String> {
        let mut effects = self.execute_file_command(command)?;
        if let Some(format) = overrides.format {
            for effect in &mut effects {
                match effect {
                    Effect::LoadFile { request, path } => {
                        *effect = Effect::LoadFileConfigured {
                            request: *request,
                            path: path.clone(),
                            options: overrides,
                        };
                    }
                    Effect::SaveFile { options, .. } => options.format.format = format,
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
        Ok(effects)
    }
}
