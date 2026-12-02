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
    input: Option<QueuedKey>,
    force: bool,
    silence: ExSilence,
}

impl ExBatch {
    fn allows_child(&self, kind: ExBatchKind) -> bool {
        matches!(self.context, BatchContext::Tab(_)) && kind == ExBatchKind::Windows
    }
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
        if self.global_is_active()
            || self
                .input
                .innermost_ex_batch()
                .is_some_and(|parent| !parent.allows_child(kind))
        {
            return Err("E147: Cannot do a batch command inside another batch or :global".into());
        }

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
        let batch = ExBatch {
            targets,
            ready: None,
            command: Rc::new(command),
            context: if kind == ExBatchKind::Tabs {
                BatchContext::Tab(self.tabs[self.active_tab].identity)
            } else {
                BatchContext::Window(self.active_window_id())
            },
            input: self.current_input,
            force,
            silence,
        };
        self.input
            .prepend_action(InputAction::ExBatch(Box::new(batch)));
        self.input_scheduled = true;
        Ok(vec![Effect::ContinueInput])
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

        let (target, index) = loop {
            match batch.targets.pop_front() {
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
        let silence = ExSilence::Messages.with_parent(batch.silence);
        let effects = self.switch_buffer(target, batch.force, silence, index)?;
        let effects = self.configure_file_effects(effects, FileIoOptions::default());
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
