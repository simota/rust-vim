use crate::{BufferId, Editor};
use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum BufferStep {
    First,
    Last,
    Next,
    Previous,
    Modified,
}

impl Editor {
    pub fn add_buffer(&mut self, path: PathBuf) {
        let id = self.name_buffer(path);
        self.relist_buffer(id);
    }

    pub fn buffer_step_target(&self, step: BufferStep, count: usize) -> Result<BufferId, String> {
        let current = self.windows[self.active_window].buffer;
        let current_number = self.buffer_numbers[&current];
        let modified = matches!(step, BufferStep::Modified);
        let mut buffers: Vec<_> = self
            .buffer_numbers
            .iter()
            .filter(|&(&id, _)| {
                if modified {
                    id == current || self.buffer_is_modified(id)
                } else {
                    !self.unlisted_buffers.contains(&id)
                }
            })
            .map(|(&id, &number)| (number, id))
            .collect();
        buffers.sort_unstable_by_key(|&(number, _)| number);
        let len = buffers.len();
        if len == 0 {
            return Err("E85: There is no listed buffer".into());
        }
        let position = buffers.partition_point(|&(number, _)| number < current_number);
        let exact = buffers.get(position).is_some_and(|&(_, id)| id == current);
        let offset = count % len;
        let index = match step {
            BufferStep::First => 0,
            BufferStep::Last => len - 1,
            BufferStep::Next | BufferStep::Modified => {
                (position + len - usize::from(!exact) + offset) % len
            }
            BufferStep::Previous => (position + len - offset) % len,
        };
        let (_, target) = buffers[index];
        if modified && !self.buffer_is_modified(target) {
            return Err("E84: No modified buffer found".into());
        }
        Ok(target)
    }
}
