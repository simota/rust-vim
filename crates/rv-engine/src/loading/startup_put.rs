use super::*;
use crate::{block_put::BlockPutPlan, put::PutPlan};

pub(super) enum StartupPut {
    Regular(PutPlan),
    Block(BlockPutPlan),
}

impl Editor {
    pub(crate) fn defer_startup_put(&mut self, plan: &PutPlan) -> bool {
        self.defer_startup_put_operation(|| StartupPut::Regular(plan.clone()))
    }
    pub(crate) fn defer_startup_block_put(&mut self, plan: &BlockPutPlan) -> bool {
        self.defer_startup_put_operation(|| StartupPut::Block(plan.clone()))
    }
    fn defer_startup_put_operation(&mut self, plan: impl FnOnce() -> StartupPut) -> bool {
        let Some((buffer, _)) = self.startup_argument.as_ref() else {
            return false;
        };
        if *buffer != self.windows[self.active_window].buffer
            || self.buffer().version() != 0
            || !self.buffer().is_empty_buffer()
            || self.buffer_names.contains_key(buffer)
        {
            self.disarm_startup_argument();
            return false;
        }
        let (_, path) = self.startup_argument.take().expect("armed argument");
        self.startup_load_effects = self.start_load(path, false, None);
        let pending = self.pending_load.as_mut().expect("startup put load");
        pending.startup = true;
        pending.startup_put = Some(plan());
        true
    }

    pub(super) fn finish_startup_put(
        &mut self,
        pending: PendingLoad,
        operation: StartupPut,
        loaded: Loaded,
        report: Option<ByteText>,
    ) -> Vec<Effect> {
        if self.active_window != pending.window
            || self.windows[pending.window].buffer != pending.buffer
        {
            self.flush_generated_input();
            return self.drain_input();
        }
        let modelines = self.file_modelines(&loaded.text);
        let first_end = loaded
            .text
            .split_ranges('\n')
            .next()
            .expect("first line")
            .end;
        self.with_context_marks(|buffer| {
            buffer.apply(Transaction {
                edits: vec![Edit {
                    range: 0..0,
                    text: loaded.text.clone(),
                }],
                mark_policy: MarkPolicy::Text,
                undo_save: UndoSave::Save,
                cursor_before: Pos::default(),
                cursor_after: Pos::default(),
            })
        });
        match operation {
            StartupPut::Regular(mut plan) => {
                let end = match plan.policy {
                    MarkPolicy::Linewise { at, .. } => {
                        plan.start = if at == 0 { 0 } else { first_end };
                        plan.start
                    }
                    _ => first_end,
                };
                self.apply_put_plan(plan, end, UndoSave::Continue);
            }
            StartupPut::Block(plan) => {
                // 最初の行は読込前の空行で準備し、後続行は読込済み本文へ挿入する。
                self.with_context_marks(|buffer| {
                    buffer.apply(Transaction {
                        edits: vec![Edit {
                            range: 0..first_end,
                            text: "".into(),
                        }],
                        mark_policy: MarkPolicy::Text,
                        undo_save: UndoSave::Continue,
                        cursor_before: Pos::default(),
                        cursor_after: Pos::default(),
                    })
                });
                self.apply_block_put(plan, true);
            }
        }
        let target = pending.buffer;
        self.set_buffer_binary(
            target,
            pending.effective_binary,
            pending.binary_override.is_some(),
        );
        self.set_buffer_readonly(target, loaded.readonly);
        self.record_read_eol(
            target,
            (!loaded.is_empty_file() && !loaded.options.endofline)
                .then_some(loaded.text.split_count('\n')),
        );
        self.buffer_names.insert(target, pending.path.clone());
        self.files.insert(
            target,
            BufferFile {
                path: pending.path,
                options: loaded.options,
                meta: loaded.meta,
                recovery: loaded.recovery.clone(),
                roundtrip_warning: loaded.roundtrip_warning,
            },
        );
        self.unloaded_file_options.remove(&target);
        self.sync_file_option_values(target);
        self.record_saved_file_options(target);
        self.initialize_recovery_modified(target);
        self.message = if loaded.recovery.is_some() {
            Some("未完了の保存を検出しました。保存前の内容です。:recover で元ファイルを復元してください".into())
        } else {
            loaded
                .roundtrip_warning
                .then(|| "文字コードの往復変換が一致しません。上書きには :w! が必要です".into())
        };
        self.apply_file_modelines(modelines);
        if self.message.is_none()
            && let Some(report) = report
        {
            self.show_file_read_report(report);
        }
        self.drain_input()
    }
}
