use crate::{BufferId, Editor, Effect};

impl Editor {
    pub fn enable_journaling(&mut self) {
        self.journal_enabled = true;
        for buffer in self.buffers.values_mut() {
            buffer.set_journal_recording(true);
        }
    }

    pub(super) fn reset_journal(&mut self, buffer: BufferId) {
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
        for (buffer, state) in &mut self.buffers {
            let notices = state.take_journal_notices();
            if notices.is_empty() {
                continue;
            }
            let path = self
                .files
                .get(&buffer)
                .map(|file| &file.path)
                .or_else(|| self.buffer_names.get(&buffer))
                .map(|path| {
                    self.working_directory
                        .as_ref()
                        .map_or_else(|| path.clone(), |directory| directory.join(path))
                });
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
