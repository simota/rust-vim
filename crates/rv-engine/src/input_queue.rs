use crate::{KeySource, QueuedKey};
use std::collections::VecDeque;

pub(super) enum InputAction {
    NormalEnd,
    GlobalStep,
}

struct Segment {
    action: Option<InputAction>,
    keys: Vec<QueuedKey>,
    next: usize,
    repetitions: u32,
    preparing: u32,
    silent: bool,
}
#[derive(Default)]
pub(super) struct InputQueue(VecDeque<Segment>);
impl InputQueue {
    pub(super) fn prepend_action(&mut self, action: InputAction) {
        self.0.push_front(Segment {
            action: Some(action),
            keys: Vec::new(),
            next: 0,
            repetitions: 1,
            preparing: 0,
            silent: false,
        });
    }
    pub(super) fn normal_end_next(&self) -> bool {
        matches!(
            self.0.front().and_then(|segment| segment.action.as_ref()),
            Some(InputAction::NormalEnd)
        )
    }
    pub(super) fn take_action(&mut self) -> Option<InputAction> {
        self.0.front()?.action.as_ref()?;
        self.0.pop_front().unwrap().action
    }
    pub(super) fn prepend(&mut self, keys: Vec<QueuedKey>, repetitions: u32) {
        self.prepend_with_silence(keys, repetitions, self.front_is_silent());
    }
    pub(super) fn prepend_with_silence(
        &mut self,
        keys: Vec<QueuedKey>,
        repetitions: u32,
        silent: bool,
    ) {
        if !keys.is_empty() && repetitions > 0 {
            self.0.push_front(Segment {
                action: None,
                keys,
                next: 0,
                repetitions,
                preparing: 0,
                silent,
            });
        }
    }
    pub(super) fn front_is_silent(&self) -> bool {
        self.0.front().is_some_and(|segment| {
            segment.silent
                && segment
                    .keys
                    .get(segment.next)
                    .is_some_and(|key| key.source != KeySource::Typed)
        })
    }
    pub(super) fn prepend_macro(&mut self, keys: Vec<QueuedKey>, repetitions: u32) {
        if keys.is_empty() || repetitions == 0 {
            return;
        }
        self.prepend(keys, repetitions);
        self.0.front_mut().expect("macro segment").preparing = repetitions;
    }
    pub(super) fn prepare_front(&mut self) -> bool {
        if let Some(segment) = self.0.front_mut()
            && segment.preparing > 0
        {
            // A counter reserves virtual copies without allocating their key tapes.
            segment.preparing = segment.preparing.saturating_sub(1024);
            return true;
        }
        false
    }
    pub(super) fn extend(&mut self, keys: Vec<QueuedKey>) {
        if !keys.is_empty() {
            self.0.push_back(Segment {
                action: None,
                keys,
                next: 0,
                repetitions: 1,
                preparing: 0,
                silent: false,
            });
        }
    }
    pub(super) fn push_back(&mut self, key: QueuedKey) {
        self.extend(vec![key]);
    }
    pub(super) fn pop_front(&mut self) -> Option<QueuedKey> {
        self.pop_front_context().map(|(key, _)| key)
    }
    pub(super) fn pop_front_context(&mut self) -> Option<(QueuedKey, bool)> {
        self.pop_at(0)
    }
    fn pop_at(&mut self, index: usize) -> Option<(QueuedKey, bool)> {
        let segment = self.0.get_mut(index)?;
        if segment.action.is_some() {
            return None;
        }
        let key = segment.keys[segment.next];
        let silent = segment.silent && key.source != KeySource::Typed;
        segment.next += 1;
        if segment.next == segment.keys.len() {
            segment.next = 0;
            segment.repetitions -= 1;
            if segment.repetitions == 0 {
                self.0.remove(index);
            }
        }
        Some((key, silent))
    }
    pub(super) fn has_message_response(&self) -> bool {
        self.0
            .iter()
            .any(|segment| segment.action.is_none() && !segment.keys.is_empty())
    }
    pub(super) fn pop_message_response(&mut self) -> Option<(QueuedKey, bool)> {
        let index = self
            .0
            .iter()
            .position(|segment| segment.action.is_none() && !segment.keys.is_empty())?;
        self.pop_at(index)
    }
    pub(super) fn has_substitute_response(&self) -> bool {
        self.0.iter().any(|segment| {
            !segment.keys.is_empty() || matches!(segment.action, Some(InputAction::NormalEnd))
        })
    }
    pub(super) fn pop_substitute_response(&mut self) -> Option<(QueuedKey, bool)> {
        for index in 0..self.0.len() {
            match self.0[index].action {
                Some(InputAction::NormalEnd) => {
                    return Some((
                        QueuedKey {
                            key: crate::Key::Escape,
                            source: KeySource::Script,
                            remap: false,
                        },
                        false,
                    ));
                }
                Some(InputAction::GlobalStep) => continue,
                None => return self.pop_at(index),
            }
        }
        None
    }
    pub(super) fn discard_generated(&mut self) {
        while let Some(segment) = self.0.front_mut() {
            if segment.action.is_some() {
                return;
            }
            if let Some(offset) = segment.keys[segment.next..]
                .iter()
                .position(|key| key.source == KeySource::Typed)
            {
                segment.next += offset;
                return;
            }
            if segment.repetitions > 1
                && let Some(next) = segment
                    .keys
                    .iter()
                    .position(|key| key.source == KeySource::Typed)
            {
                segment.next = next;
                segment.repetitions -= 1;
                return;
            }
            self.0.pop_front();
        }
    }
    pub(super) fn has_typed_interrupt(&self) -> bool {
        self.0.iter().any(|segment| {
            let start = if segment.repetitions > 1 {
                0
            } else {
                segment.next
            };
            segment.keys[start..]
                .iter()
                .any(|key| key.source == KeySource::Typed && key.key == crate::Key::Char('\x03'))
        })
    }
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub(super) fn mapping_prefix(&self, limit: usize) -> (Vec<QueuedKey>, bool) {
        let mut keys = Vec::new();
        for segment in &self.0 {
            if segment.action.is_some() {
                return (keys, true);
            }
            for key in std::iter::repeat_n(segment.keys.as_slice(), segment.repetitions as usize)
                .flatten()
                .skip(segment.next)
            {
                if keys.len() == limit {
                    return (keys, false);
                }
                keys.push(*key);
            }
        }
        (keys, false)
    }
    pub(super) fn iter(&self) -> impl Iterator<Item = &QueuedKey> {
        self.0.iter().flat_map(|segment| {
            std::iter::repeat_n(segment.keys.as_slice(), segment.repetitions as usize)
                .flatten()
                .skip(segment.next)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Key;

    #[test]
    fn lazy_segments_match_an_expanded_queue_after_consumption_and_failure() {
        let typed = |c| QueuedKey::typed(Key::Char(c));
        let generated = |c| QueuedKey {
            key: Key::Char(c),
            source: KeySource::Macro,
            remap: true,
        };
        for keys in [
            vec![generated('x')],
            vec![generated('x'), typed('t')],
            vec![typed('\x03'), generated('x')],
        ] {
            for repetitions in 0..=4 {
                for consumed in 0..=keys.len() * repetitions as usize {
                    let mut queue = InputQueue::default();
                    queue.extend(vec![typed('z')]);
                    queue.prepend(keys.clone(), repetitions);
                    let mut expected: VecDeque<_> = (0..repetitions)
                        .flat_map(|_| keys.iter().copied())
                        .chain([typed('z')])
                        .collect();
                    for _ in 0..consumed {
                        assert_eq!(queue.pop_front(), expected.pop_front());
                    }
                    assert_eq!(
                        queue.iter().copied().collect::<Vec<_>>(),
                        expected.iter().copied().collect::<Vec<_>>()
                    );
                    assert_eq!(
                        queue.has_typed_interrupt(),
                        expected
                            .iter()
                            .any(|key| key.source == KeySource::Typed
                                && key.key == Key::Char('\x03'))
                    );
                    while expected
                        .front()
                        .is_some_and(|key| key.source != KeySource::Typed)
                    {
                        expected.pop_front();
                    }
                    queue.discard_generated();
                    while let Some(key) = expected.pop_front() {
                        assert_eq!(queue.pop_front(), Some(key));
                    }
                    assert!(queue.is_empty());
                }
            }
        }
    }
}
