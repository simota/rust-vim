use crate::{
    BufferId, ByteText, Editor, Effect, ExSilence, FileIoOptions, QueuedKey, WindowId,
    input_queue::InputAction,
};
use std::{collections::VecDeque, ops::RangeInclusive, path::PathBuf, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExBatchKind {
    Arguments,
    Buffers,
    Windows,
    Tabs,
}

enum Target {
    Argument { index: usize, path: PathBuf },
    Buffer(BufferId),
    Quickfix(usize),
    Window(WindowId),
    Tab { index: usize, identity: u64 },
}

enum BatchContext {
    Window(WindowId),
    Tab(u64),
}

pub(super) struct ExBatch {
    targets: VecDeque<Target>,
    ready: Option<BufferId>,
    command: Rc<ByteText>,
    context: BatchContext,
    quickfix_revision: Option<u64>,
    input: Option<QueuedKey>,
    force: bool,
    silence: ExSilence,
}

impl Editor {
    pub fn start_ex_batch(
        &mut self,
        kind: ExBatchKind,
        range: RangeInclusive<usize>,
        command: ByteText,
        force: bool,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.check_ex_batch(kind == ExBatchKind::Windows)?;
        let targets = match kind {
            ExBatchKind::Arguments => self
                .argument_list()
                .iter()
                .enumerate()
                .skip(range.start().saturating_sub(1))
                .take_while(|&(index, _)| index < *range.end())
                .map(|(index, path)| Target::Argument {
                    index,
                    path: path.clone(),
                })
                .collect(),
            ExBatchKind::Windows => self
                .window_areas()
                .into_iter()
                .enumerate()
                .filter(|(index, _)| range.contains(&(index + 1)))
                .map(|(_, area)| Target::Window(area.window))
                .collect(),
            ExBatchKind::Tabs => self
                .tabs
                .iter()
                .enumerate()
                .filter(|(index, _)| range.contains(&(index + 1)))
                .map(|(index, page)| Target::Tab {
                    index,
                    identity: page.identity,
                })
                .collect(),
            ExBatchKind::Buffers => {
                let mut listed: Vec<_> = self
                    .buffer_numbers
                    .iter()
                    .filter(|&(id, number)| {
                        !self.unlisted_buffers.contains(id) && range.contains(&(*number as usize))
                    })
                    .collect();
                listed.sort_unstable_by_key(|&(_, number)| *number);
                listed
                    .into_iter()
                    .map(|(&id, _)| Target::Buffer(id))
                    .collect()
            }
        };
        let context = if kind == ExBatchKind::Tabs {
            BatchContext::Tab(self.tabs[self.active_tab].identity)
        } else {
            BatchContext::Window(self.active_window_id())
        };
        self.queue_ex_batch(ExBatch {
            targets,
            command: Rc::new(command),
            context,
            quickfix_revision: None,
            ready: None,
            input: self.current_input,
            force,
            silence,
        });
        Ok(vec![Effect::ContinueInput])
    }

    pub fn start_quickfix_batch(
        &mut self,
        files: bool,
        range: RangeInclusive<usize>,
        command: ByteText,
        force: bool,
        silence: ExSilence,
    ) -> Result<Vec<Effect>, String> {
        self.check_ex_batch(false)?;
        let targets = self
            .quickfix_batch_indices(files)
            .enumerate()
            .filter(|(ordinal, _)| range.contains(&(ordinal + 1)))
            .map(|(_, index)| Target::Quickfix(index))
            .collect();
        // Vim checks whether the starting buffer can be abandoned before
        // running even the first command, including a jump within that buffer.
        let effects = if !force
            && self.is_modified()
            && !self.keep_hidden_buffers()
            && !self.current_buffer_is_shared()
        {
            if !self.autowrite_all()
                && self.global_option("autowrite") != Some(&crate::OptionValue::Bool(true))
            {
                return Err(self.unsaved_file_change_error());
            }
            let effects =
                self.begin_autowrite(crate::saving::AfterAutoWrite::QuickfixBatch(silence))?;
            if let [Effect::SaveFile { request, .. }] = effects.as_slice() {
                self.defer_ex_after_save(*request, ByteText::default())?;
            }
            effects
        } else {
            vec![Effect::ContinueInput]
        };
        self.queue_ex_batch(ExBatch {
            targets,
            command: Rc::new(command),
            context: BatchContext::Window(self.active_window),
            quickfix_revision: Some(self.quickfix.revision),
            ready: None,
            input: self.current_input,
            force,
            silence,
        });
        Ok(effects)
    }

    fn check_ex_batch(&self, windows: bool) -> Result<(), String> {
        if self.global_is_active()
            || self
                .input
                .innermost_ex_batch()
                .is_some_and(|parent| !(windows && matches!(parent.context, BatchContext::Tab(_))))
        {
            return Err("E147: Cannot do a batch command inside another batch or :global".into());
        }
        Ok(())
    }

    fn queue_ex_batch(&mut self, batch: ExBatch) {
        self.input
            .prepend_action(InputAction::ExBatch(Box::new(batch)));
        self.input_scheduled = true;
    }

    pub(super) fn advance_ex_batch(&mut self, mut batch: Box<ExBatch>) -> Vec<Effect> {
        let result = self.ex_batch_step(&mut batch);
        match result {
            Ok(Some(ExBatchStep::Run)) => {
                let command = Rc::clone(&batch.command);
                let silence = batch.silence;
                self.input.prepend_action(InputAction::ExBatch(batch));
                self.with_ex_silence(silence, |editor| {
                    editor.execute_ex_text_retaining_output(&command)
                })
            }
            Ok(Some(ExBatchStep::Switch(effects))) => {
                self.input.prepend_action(InputAction::ExBatch(batch));
                effects
            }
            Ok(None) => Vec::new(),
            Err(error) => {
                if batch.silence != ExSilence::MessagesAndErrors {
                    self.report_text_cursor_message(error);
                }
                self.flush_generated_input();
                Vec::new()
            }
        }
    }

    fn ex_batch_step(&mut self, batch: &mut ExBatch) -> Result<Option<ExBatchStep>, String> {
        if batch.ready.is_none() && batch.targets.is_empty() {
            return Ok(None);
        }
        if batch
            .quickfix_revision
            .is_some_and(|revision| revision != self.quickfix.revision)
        {
            return Err("Batch stopped because the quickfix list changed".into());
        }
        match batch.context {
            BatchContext::Window(window) if self.active_window_id() != window => {
                return Err("Batch stopped because the active window changed".into());
            }
            BatchContext::Tab(tab) if self.tabs[self.active_tab].identity != tab => {
                return Err("Batch stopped because the active tab changed".into());
            }
            _ => {}
        }
        self.current_input = batch.input;
        if let Some(target) = batch.ready.take() {
            if self.ex_filename_buffer('%') != Some(target) {
                return Err("Batch stopped because its target buffer is no longer active".into());
            }
            return Ok(Some(ExBatchStep::Run));
        }

        let silence = ExSilence::Messages.with_parent(batch.silence);
        let (target, index) = loop {
            match batch.targets.pop_front() {
                Some(Target::Quickfix(index)) => {
                    let buffer = self.quickfix_entry_buffer(index);
                    let effects = self.with_ex_silence(silence, |editor| {
                        editor.quickfix_jump(
                            crate::quickfix::QuickfixMove::Number(index),
                            batch.force,
                        )
                    })?;
                    batch.context = BatchContext::Window(self.active_window_id());
                    return self.wait_for_batch_target(
                        batch,
                        buffer.unwrap_or(self.windows[self.active_window].buffer),
                        effects,
                    );
                }
                Some(Target::Window(window)) => {
                    if !self.layout().contains(window) {
                        return Err("Batch stopped because the window layout changed".into());
                    }
                    self.focus_layout_window(window);
                    batch.context = BatchContext::Window(window);
                    return Ok(Some(ExBatchStep::Run));
                }
                Some(Target::Tab { index, identity }) => {
                    if self.tabs.get(index).map(|page| page.identity) != Some(identity) {
                        return Err("Batch stopped because the tab list changed".into());
                    }
                    self.select_tab(index)?;
                    batch.context = BatchContext::Tab(identity);
                    return Ok(Some(ExBatchStep::Run));
                }
                Some(Target::Argument { index, path }) => {
                    if self.argument_list().get(index) != Some(&path) {
                        return Err("Batch stopped because the argument list changed".into());
                    }
                    break (self.name_buffer(path), Some(index));
                }
                Some(Target::Buffer(id))
                    if self.buffer_numbers.contains_key(&id)
                        && !self.unlisted_buffers.contains(&id) =>
                {
                    break (id, None);
                }
                Some(Target::Buffer(_)) => continue,
                None => return Ok(None),
            }
        };
        let effects = self.switch_buffer(target, batch.force, silence, index)?;
        let effects = self.configure_file_effects(effects, FileIoOptions::default());
        self.wait_for_batch_target(batch, target, effects)
    }

    fn wait_for_batch_target(
        &mut self,
        batch: &mut ExBatch,
        target: BufferId,
        effects: Vec<Effect>,
    ) -> Result<Option<ExBatchStep>, String> {
        for effect in &effects {
            match effect {
                Effect::SaveFile { request, .. } => {
                    self.defer_edit_after_autowrite(*request, ByteText::default(), None)?;
                }
                Effect::LoadFile { request, .. } | Effect::LoadFileConfigured { request, .. } => {
                    self.defer_ex_after_load(*request, ByteText::default())?;
                }
                _ => {}
            }
        }
        batch.ready = Some(target);
        Ok(Some(ExBatchStep::Switch(effects)))
    }
}

enum ExBatchStep {
    Run,
    Switch(Vec<Effect>),
}
