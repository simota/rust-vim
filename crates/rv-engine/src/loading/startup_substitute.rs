use super::*;
use crate::SubstituteOptions;
use std::ops::Range;

pub(super) struct StartupSubstitute {
    effects: Vec<Effect>,
    confirmation: Option<Box<crate::substitute::confirm::PendingSubstitute>>,
    saved: rv_core::PreparedLineUndo,
    lines: Range<usize>,
    planned: Vec<(usize, ByteText)>,
    matches: usize,
    options: SubstituteOptions,
}
impl Editor {
    pub(crate) fn defer_startup_substitute(
        &mut self,
        lines: Range<usize>,
        planned: &[(usize, ByteText)],
        matches: usize,
        options: SubstituteOptions,
    ) -> bool {
        let Some((buffer, path)) = self.startup_argument.clone() else {
            return false;
        };
        if buffer != self.windows[self.active_window].buffer
            || self.buffer().version() != 0
            || !self.buffer().is_empty_buffer()
        {
            return false;
        }
        let split = planned[0]
            .1
            .as_str()
            .bytes()
            .filter(|&b| b == b'\n')
            .count();
        let cursor = self.windows[self.active_window].cursor;
        let saved = self.with_context_marks(|b| {
            b.prepare_line_undo(0..usize::from(split == 0), Some(split.max(1)), cursor)
        });
        self.startup_argument = None;
        let effects = self.start_load(path, false, None);
        self.pending_load.as_mut().unwrap().startup_substitute = Some(StartupSubstitute {
            effects,
            confirmation: None,
            saved,
            lines,
            planned: planned.to_vec(),
            matches,
            options,
        });
        true
    }
    pub(crate) fn suspend_startup_confirmation(
        &mut self,
        task: crate::substitute::confirm::PendingSubstitute,
        after: ByteText,
    ) -> Vec<Effect> {
        let (request, effects) = {
            let load = self
                .pending_load
                .as_mut()
                .expect("prepared confirmation load");
            let prepared = load
                .startup_substitute
                .as_mut()
                .expect("prepared confirmed substitution");
            prepared.confirmation = Some(Box::new(task));
            (load.request, std::mem::take(&mut prepared.effects))
        };
        self.defer_ex_after_load(request, after)
            .expect("confirmation owns its original Ex continuation");
        effects
    }
    pub fn take_startup_substitute_load(
        &mut self,
        after: &str,
    ) -> Result<Option<Vec<Effect>>, String> {
        self.take_startup_substitute_load_text(&after.into())
    }
    pub fn take_startup_substitute_load_text(
        &mut self,
        after: &ByteText,
    ) -> Result<Option<Vec<Effect>>, String> {
        let Some(load) = self.pending_load.as_mut() else {
            return Ok(None);
        };
        let Some(task) = load.startup_substitute.as_mut() else {
            return Ok(None);
        };
        let effects = std::mem::take(&mut task.effects);
        let request = load.request;
        self.defer_ex_after_load(request, after.into())?;
        Ok(Some(effects))
    }
    pub fn take_startup_confirmation_read_report(
        &mut self,
    ) -> Option<StartupConfirmationReadReport> {
        self.startup_confirmation_read_report.take()
    }
    pub(super) fn finish_startup_substitute(
        &mut self,
        pending: PendingLoad,
        mut task: StartupSubstitute,
        result: Result<Loaded, IoError>,
    ) -> Vec<Effect> {
        let loaded = match result {
            Ok(loaded) => loaded,
            Err(e) => {
                self.buffer_names.insert(pending.buffer, pending.path);
                self.message = Some(e.0);
                return self.finish_ex_io(pending.request, false, Vec::new());
            }
        };
        if self.active_window != pending.window
            || self.windows[pending.window].buffer != pending.buffer
        {
            return self.finish_ex_io(pending.request, false, Vec::new());
        }
        let report_path = if task.confirmation.is_none() {
            self.startup_file_report_name
                .as_deref()
                .unwrap_or(&pending.path)
        } else {
            &pending.path
        };
        let is_new_file = loaded.meta.is_none();
        let report = if let Some(meta) = loaded.meta.as_ref() {
            let mut flags = String::new();
            if loaded.readonly {
                flags.push_str("[readonly]");
            }
            if !loaded.is_empty_file() && !loaded.options.endofline {
                flags.push_str("[noeol]");
            }
            match loaded.options.format {
                rv_core::FileFormat::Dos | rv_core::FileFormat::Empty => flags.push_str("[dos]"),
                rv_core::FileFormat::Mac => flags.push_str("[mac]"),
                rv_core::FileFormat::Unix => {}
            }
            if !flags.is_empty() {
                flags.push(' ');
            }
            let count = if loaded.is_empty_file() {
                0
            } else {
                loaded.text.split('\n').count()
            };
            self.file_report(report_path, &format!("{flags}{count}L, {}B", meta.len))
        } else {
            self.file_report(report_path, "[New]")
        };
        let cursor = self.windows[pending.window].cursor;
        let text = task.planned[0].1.clone();
        let split = text.as_str().rfind('\n');
        let tx = |range, text| Transaction {
            edits: vec![Edit { range, text }],
            mark_policy: MarkPolicy::Text,
            undo_save: UndoSave::Continue,
            cursor_before: cursor,
            cursor_after: cursor,
        };
        let modelines = self.file_modelines(&loaded.text);
        let first_end = loaded.text.as_str().find('\n').unwrap_or(loaded.text.len());
        let edit = if let Some(at) = split {
            tx(0..0, ByteText::from(&text.as_str()[..=at]))
        } else {
            Transaction {
                mark_policy: MarkPolicy::Substitute,
                ..tx(0..first_end, text.clone())
            }
        };
        self.with_context_marks(|b| {
            b.apply_with_line_undo(task.saved, vec![tx(0..0, loaded.text), edit])
        });
        if let Some(at) = split {
            let start = at + 1;
            self.with_context_marks(|b| {
                b.apply(Transaction {
                    undo_save: UndoSave::Save,
                    mark_policy: MarkPolicy::Substitute,
                    ..tx(
                        start..start + first_end,
                        ByteText::from(&text.as_str()[start..]),
                    )
                })
            });
        }
        self.set_buffer_binary(
            pending.buffer,
            pending.effective_binary,
            pending.binary_override.is_some(),
        );
        self.set_buffer_readonly(pending.buffer, loaded.readonly);
        if task.confirmation.is_none() && task.options.shows_reports() {
            self.record_startup_readonly_warning(
                pending.buffer,
                StartupReadonlyWarning::Substitute,
            );
        }
        self.buffer_names
            .insert(pending.buffer, pending.path.clone());
        let warning = if loaded.recovery.is_some() {
            Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
        } else {
            loaded
                .roundtrip_warning
                .then(|| "文字コードの往復変換が一致しません。上書きには :w! が必要です".into())
        };
        let confirmation_priority = loaded.roundtrip_warning || loaded.recovery.is_some();
        self.files.insert(
            pending.buffer,
            BufferFile {
                path: pending.path,
                options: loaded.options,
                meta: loaded.meta,
                recovery: loaded.recovery,
                roundtrip_warning: loaded.roundtrip_warning,
            },
        );
        self.unloaded_file_options.remove(&pending.buffer);
        self.sync_file_option_values(pending.buffer);
        self.record_saved_file_options(pending.buffer);
        self.initialize_recovery_modified(pending.buffer);
        self.message = warning;
        self.apply_file_modelines(modelines);
        if task.confirmation.is_some() {
            self.startup_confirmation_read_report = Some(if is_new_file {
                StartupConfirmationReadReport::New(report.clone())
            } else {
                StartupConfirmationReadReport::Existing(report.clone())
            });
        }
        if self.message.is_none() && task.confirmation.is_none() && task.options.shows_reports() {
            self.show_file_read_report(report);
        }
        if let Some(confirmation) = task.confirmation.take() {
            let kept = self.message.clone();
            let priority = confirmation_priority;
            let inserted = text.as_str().bytes().filter(|&byte| byte == b'\n').count();
            self.finish_startup_confirmation(*confirmation, inserted);
            if priority || self.message.is_none() {
                self.message = kept;
            }
            return self.finish_ex_io(pending.request, true, Vec::new());
        }
        self.record_global_substitute(task.matches, task.planned.len(), None);
        let last = text.as_str().bytes().filter(|&byte| byte == b'\n').count();
        self.buffers[pending.buffer].set_change_mark(Pos::default());
        self.buffers[pending.buffer].set_operation_marks(
            Pos {
                line: task.lines.start,
                byte: 0,
            },
            Pos {
                line: task.lines.end + last - 1,
                byte: 0,
            },
        );
        self.set_cursor(Pos {
            line: last,
            byte: 0,
        });
        self.execute_motion(crate::Motion::FirstNonBlank, None);
        if task.options.print && task.options.shows_reports() {
            self.report_current_line(task.options.numbered, task.options.list);
        }
        self.finish_ex_io(pending.request, true, Vec::new())
    }
}
