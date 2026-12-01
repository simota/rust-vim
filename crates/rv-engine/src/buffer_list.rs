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
    pub fn argument_list(&self) -> &[PathBuf] {
        &self.argument_list
    }

    pub fn argument_index(&self) -> usize {
        self.windows[self.active_window].argument_index
    }

    pub fn add_argument(&mut self, position: usize, path: PathBuf) {
        let was_empty = self.argument_list.is_empty();
        self.add_buffer(path.clone());
        self.argument_list.insert(position, path);
        if !was_empty {
            for window in self.windows.values_mut() {
                if window.argument_index >= position {
                    window.argument_index += 1;
                }
            }
        }
    }

    pub fn delete_arguments(&mut self, range: std::ops::Range<usize>) {
        self.argument_list.drain(range.clone());
        let last = self.argument_list.len().saturating_sub(1);
        for window in self.windows.values_mut() {
            let index = window.argument_index;
            window.argument_index = if index >= range.end {
                index - range.len()
            } else {
                index.min(range.start).min(last)
            };
        }
    }

    pub fn show_arguments(&mut self, output: &mut Vec<crate::MessageLine>) {
        let initial = output.len();
        for (index, path) in self.argument_list.iter().enumerate() {
            let name = path.as_os_str().as_encoded_bytes();
            let current = index == self.argument_index();
            let mut line = Vec::with_capacity(name.len() + 2);
            line.push(if current { b'[' } else { b' ' });
            line.extend_from_slice(name);
            line.push(if current { b']' } else { b' ' });
            output.push(crate::format_native_message(&line, false));
        }
        if output.len() != initial {
            self.show_print_output(output.clone(), self.cursor(), initial != 0);
        }
    }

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
