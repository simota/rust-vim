use super::*;

pub(super) struct StartupRead {
    pending: PendingLoad,
    loaded: Loaded,
    empty_buffer: Option<bool>,
}

pub(super) struct StartupReadDone {
    pub(super) additional_lines: usize,
    pub(super) warning: Option<String>,
    pub(super) retain_read_name: bool,
}

impl Editor {
    pub(crate) fn file_report_text(&self, path: &std::path::Path) -> ByteText {
        if let Some(tail) = self
            .home_directory
            .as_ref()
            .filter(|home| !home.as_os_str().is_empty())
            .and_then(|home| path.strip_prefix(home).ok())
        {
            let mut name = ByteText::from("~");
            if !tail.as_os_str().is_empty() {
                name.push_text(&ByteText::from("/"));
                name.push_bytes(tail.as_os_str().as_encoded_bytes());
            }
            name
        } else {
            ByteText::from_bytes(path.as_os_str().as_encoded_bytes())
        }
    }
    pub(crate) fn file_report(&self, path: &std::path::Path, suffix: &str) -> ByteText {
        let mut report = ByteText::from("\"");
        report.push_text(&self.file_report_text(path));
        report.push_text(&ByteText::from("\" "));
        report.push_text(&ByteText::from(suffix));
        report
    }
    pub(crate) fn new_file_report_flag(&self) -> &'static str {
        if self.short_message(b'n') {
            "[New]"
        } else {
            "[New File]"
        }
    }
    pub(crate) fn file_report_flags(
        &self,
        format: rv_core::FileFormat,
        missing_eol: bool,
        readonly: bool,
    ) -> String {
        let mut flags = String::new();
        if readonly {
            flags.push_str(if self.short_message(b'r') {
                "[RO]"
            } else {
                "[readonly]"
            });
        }
        if missing_eol {
            flags.push_str(if self.short_message(b'i') {
                "[noeol]"
            } else {
                "[Incomplete last line]"
            });
        }
        flags.push_str(match (format, self.short_message(b'x')) {
            (rv_core::FileFormat::Dos | rv_core::FileFormat::Empty, true) => "[dos]",
            (rv_core::FileFormat::Dos | rv_core::FileFormat::Empty, false) => "[dos format]",
            (rv_core::FileFormat::Mac, true) => "[mac]",
            (rv_core::FileFormat::Mac, false) => "[mac format]",
            (rv_core::FileFormat::Unix, _) => "",
        });
        flags
    }
    pub(crate) fn file_report_details(
        &self,
        mut flags: String,
        lines: usize,
        bytes: u64,
    ) -> String {
        if !flags.is_empty() {
            flags.push(' ');
        }
        if self.short_message(b'l') {
            format!("{flags}{lines}L, {bytes}B")
        } else {
            let line_unit = if lines == 1 { "line" } else { "lines" };
            let byte_unit = if bytes == 1 { "byte" } else { "bytes" };
            format!("{flags}{lines} {line_unit}, {bytes} {byte_unit}")
        }
    }
    pub(super) fn loaded_file_report(
        &self,
        path: &std::path::Path,
        loaded: &Loaded,
    ) -> Option<ByteText> {
        if self.short_message(b'F') {
            return None;
        }
        let Some(meta) = loaded.meta.as_ref() else {
            return Some(self.file_report(path, self.new_file_report_flag()));
        };
        let empty = loaded.is_empty_file();
        let count = if empty {
            0
        } else {
            loaded.text.split('\n').count()
        };
        let flags = self.file_report_flags(
            loaded.options.format,
            !empty && !loaded.options.endofline,
            loaded.readonly,
        );
        Some(self.file_report(path, &self.file_report_details(flags, count, meta.len)))
    }
    pub fn take_startup_read_missing(&mut self) -> Option<PathBuf> {
        self.startup_read_missing.take()
    }
    pub(super) fn defer_startup_read(
        &mut self,
        pending: PendingLoad,
        loaded: Loaded,
        empty_buffer: Option<bool>,
    ) -> Vec<Effect> {
        let (_, path) = self.startup_argument.take().expect("reserved argument");
        let effects = self.start_load(path, false, None);
        let load = self.pending_load.as_mut().expect("argument load");
        load.startup = true;
        load.startup_read = Some(Box::new(StartupRead {
            pending,
            loaded,
            empty_buffer,
        }));
        effects
    }

    pub(super) fn finish_startup_read(
        &mut self,
        argument: PendingLoad,
        mut read: StartupRead,
        result: Result<Loaded, IoError>,
        empty: Option<bool>,
    ) -> Vec<Effect> {
        let target = read.pending.buffer;
        if self.active_window != read.pending.window
            || self
                .windows
                .get(read.pending.window)
                .is_none_or(|window| window.buffer != target)
        {
            return self.finish_ex_io(read.pending.request, false, Vec::new());
        }
        let loaded = match result {
            Ok(loaded) => loaded,
            Err(error) => {
                self.buffer_names.entry(target).or_insert(argument.path);
                let after = read.pending.after.expect("read address");
                return self.finish_read(read.pending, after, Err(error), read.empty_buffer, None);
            }
        };
        let modelines = self.file_modelines(&loaded.text);
        let warning_report = (self.script_ex_active
            && read.pending.silence == ExSilence::Inherit
            && !read.pending.read_warning
            && loaded.readonly)
            .then(|| {
                let path = self
                    .startup_file_report_name
                    .as_deref()
                    .unwrap_or(&argument.path);
                self.loaded_file_report(path, &loaded).unwrap_or_default()
            });
        let after = read.pending.after.expect("read address");
        let count = read.loaded.text.split('\n').count();
        assert!(
            !empty.unwrap_or_else(|| loaded.is_empty_file()) || loaded.text.is_empty(),
            "empty buffer contains text"
        );
        let argument_lines = loaded
            .text
            .as_str()
            .bytes()
            .filter(|&byte| byte == b'\n')
            .count()
            + 1;
        let first_end = loaded.text.as_str().find('\n').unwrap_or(loaded.text.len());
        let (at, text) = if after == argument_lines {
            let mut text = ByteText::from("\n");
            text.push_text(&read.loaded.text);
            (loaded.text.len(), text)
        } else {
            let mut text = read.loaded.text.clone();
            text.push('\n');
            (if after == 0 { 0 } else { first_end + 1 }, text)
        };
        let cursor = self.windows[read.pending.window].cursor;
        let saved = read.pending.read_undo.take().expect("saved read lines");
        let disk_empty =
            loaded.text.is_empty() && (!loaded.options.endofline || loaded.is_empty_file());
        self.reset_journal(target);
        let baseline = self.with_context_marks(|buffer| {
            buffer.apply_loaded_with_line_undo(
                saved,
                vec![
                    Transaction {
                        edits: vec![Edit {
                            range: 0..0,
                            text: loaded.text,
                        }],
                        mark_policy: MarkPolicy::Text,
                        undo_save: UndoSave::Continue,
                        cursor_before: cursor,
                        cursor_after: Pos::default(),
                    },
                    Transaction {
                        edits: vec![Edit {
                            range: at..at,
                            text,
                        }],
                        mark_policy: MarkPolicy::Linewise {
                            at: after,
                            deleted: 0,
                            inserted: count,
                        },
                        undo_save: UndoSave::Continue,
                        cursor_before: cursor,
                        cursor_after: Pos {
                            line: after,
                            byte: 0,
                        },
                    },
                ],
                disk_empty,
            )
        });
        self.startup_journal_baseline = baseline.map(|snapshot| (target, snapshot));
        self.set_buffer_binary(
            target,
            argument.effective_binary,
            argument.binary_override.is_some(),
        );
        self.set_buffer_readonly(target, loaded.readonly);
        if read.pending.read_warning {
            self.readonly_warned.insert(target);
        } else if let Some(report) = warning_report {
            self.record_startup_readonly_warning(target, StartupReadonlyWarning::Read(report));
        }
        self.buffer_names.insert(target, argument.path.clone());
        let warning = if loaded.recovery.is_some() {
            Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
        } else {
            loaded
                .roundtrip_warning
                .then(|| "文字コードの往復変換が一致しません。上書きには :w! が必要です".into())
        };
        self.files.insert(
            target,
            BufferFile {
                path: argument.path,
                options: loaded.options,
                meta: loaded.meta,
                recovery: loaded.recovery,
                roundtrip_warning: loaded.roundtrip_warning,
            },
        );
        self.unloaded_file_options.remove(&target);
        self.sync_file_option_values(target);
        self.record_saved_file_options(target);
        self.initialize_recovery_modified(target);
        self.report_script_hook(crate::ScriptEvent::BufRead);
        let retain_read_name = self.short_message(b'F');
        self.apply_file_modelines(modelines);
        read.pending.startup_read_done = Some(StartupReadDone {
            additional_lines: argument_lines - 1,
            warning,
            retain_read_name,
        });
        self.finish_read(
            read.pending,
            after,
            Ok(read.loaded),
            read.empty_buffer,
            None,
        )
    }

    pub(crate) fn file_report_name(&self, path: &std::path::Path) -> String {
        self.home_directory
            .as_ref()
            .filter(|home| !home.as_os_str().is_empty())
            .and_then(|home| path.strip_prefix(home).ok())
            .map(|tail| {
                if tail.as_os_str().is_empty() {
                    "~".into()
                } else {
                    format!("~/{}", tail.display())
                }
            })
            .unwrap_or_else(|| path.display().to_string())
    }
}
