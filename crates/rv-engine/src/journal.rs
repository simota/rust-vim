use crate::{BufferId, Editor, Effect};

impl Editor {
    pub fn enable_journaling(&mut self) {
        self.journal_enabled = true;
        for buffer in self.buffers.values_mut() {
            buffer.set_journal_recording(true);
        }
    }

    pub(super) fn reset_journal(&mut self, buffer: BufferId) {
        if self
            .startup_journal_baseline
            .as_ref()
            .is_some_and(|(id, _)| *id == buffer)
        {
            self.startup_journal_baseline = None;
        }
        if self.journal_enabled {
            self.buffers[buffer].take_journal_notices();
            self.buffers[buffer].set_journal_recording(true);
            self.journal_resets.push(buffer);
        }
    }

    pub(super) fn with_journal_effects(
        &mut self,
        run: impl FnOnce(&mut Self) -> Vec<Effect>,
    ) -> Vec<Effect> {
        if !self.journal_enabled || self.journal_in_event {
            return run(self);
        }
        self.journal_in_event = true;
        let effects = run(self);
        self.journal_in_event = false;
        let mut journal_effects: Vec<_> = self
            .journal_resets
            .drain(..)
            .map(|buffer| Effect::ResetJournal { buffer })
            .collect();
        let pending: Vec<_> = self
            .buffers
            .iter_mut()
            .filter_map(|(buffer, state)| {
                let notices = state.take_journal_notices();
                (!notices.is_empty()).then_some((buffer, notices))
            })
            .collect();
        for (buffer, notices) in pending {
            let path = self.journal_path(buffer);
            journal_effects.push(Effect::AppendJournal {
                buffer,
                path,
                notices,
            });
        }
        if journal_effects.is_empty() {
            return effects;
        }
        journal_effects.extend(effects);
        journal_effects
    }
}

impl Editor {
    fn journal_path(&self, buffer: BufferId) -> Option<std::path::PathBuf> {
        self.files
            .get(&buffer)
            .map(|file| &file.path)
            .or_else(|| self.buffer_names.get(&buffer))
            .map(|path| {
                self.working_directory
                    .as_ref()
                    .map_or_else(|| path.clone(), |directory| directory.join(path))
            })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditJournalTarget {
    pub buffer: BufferId,
    pub path: Option<std::path::PathBuf>,
    pub baseline: rv_core::Snapshot,
    pub disk_baseline: Option<rv_core::Snapshot>,
}

pub(super) struct Proposal {
    target: EditJournalTarget,
    token: u64,
    snapshot: rv_core::Snapshot,
    cursor: rv_core::Pos,
}

impl Editor {
    pub fn take_edit_journal_target(&mut self) -> EditJournalTarget {
        let buffer = self.windows[self.active_window].buffer;
        EditJournalTarget {
            buffer,
            path: self.journal_path(buffer),
            baseline: self.buffers[buffer].snapshot(),
            disk_baseline: self
                .startup_journal_baseline
                .take()
                .filter(|(id, _)| *id == buffer)
                .map(|(_, snapshot)| snapshot),
        }
    }

    fn journal_target_has_current_text(&self, target: &EditJournalTarget) -> bool {
        if let Some(buffer) = self.buffers.get(target.buffer) {
            buffer.version() == target.baseline.version()
                && buffer.snapshot().shares_text(&target.baseline)
                && self.journal_path(target.buffer) == target.path
        } else {
            false
        }
    }

    pub(super) fn offer_edit_journal(
        &mut self,
        target: EditJournalTarget,
        token: u64,
        snapshot: rv_core::Snapshot,
        cursor: rv_core::Pos,
        torn_tail: bool,
    ) -> Vec<Effect> {
        if !self.journal_target_has_current_text(&target)
            || self
                .files
                .get(&target.buffer)
                .is_some_and(|file| file.recovery.is_some())
        {
            return Vec::new();
        }
        let buffer = target.buffer;
        self.journal_proposals.insert(
            buffer,
            Proposal {
                target,
                token,
                snapshot,
                cursor,
            },
        );
        if self.windows[self.active_window].buffer == buffer {
            let message = if torn_tail {
                "編集記録の末尾が途切れています。:recover で完全な記録までを復元"
            } else {
                "未保存の編集記録があります。:recover でバッファに復元"
            };
            self.message = Some(message.into());
        }
        Vec::new()
    }

    pub(super) fn recover_edit_journal(&mut self) -> Result<Option<Vec<Effect>>, String> {
        use rv_core::{Edit, MarkPolicy, Transaction, UndoSave};
        let buffer = self.windows[self.active_window].buffer;
        let Some(proposal) = self.journal_proposals.get(&buffer) else {
            return Ok(None);
        };
        if !self.journal_target_has_current_text(&proposal.target)
            || (self.is_modified() && proposal.target.disk_baseline.is_none())
        {
            return Err("現在のバッファに変更があるため編集記録を復元できません".into());
        }
        self.ensure_modifiable()?;
        let proposal = self
            .journal_proposals
            .remove(&buffer)
            .expect("recovery proposal");
        let cursor_before = self.windows[self.active_window].cursor;
        let mark_policy = if proposal.snapshot.is_empty_buffer() {
            MarkPolicy::Linewise {
                at: 0,
                deleted: self.buffer().line_count(),
                inserted: 0,
            }
        } else {
            MarkPolicy::Text
        };
        let edit = Edit {
            range: 0..self.buffer().len_bytes(),
            text: proposal.snapshot.byte_text(),
        };
        self.with_context_marks(|buffer| {
            buffer.close_undo_group();
            buffer.apply(Transaction {
                edits: vec![edit],
                mark_policy,
                undo_save: UndoSave::Save,
                cursor_before,
                cursor_after: proposal.cursor,
            });
            buffer.close_undo_group();
        });
        self.set_cursor(proposal.cursor);
        self.message = Some("未保存の編集を復元しました。:write で保存".into());
        Ok(Some(vec![Effect::AcceptEditJournal {
            buffer,
            token: proposal.token,
        }]))
    }
}
