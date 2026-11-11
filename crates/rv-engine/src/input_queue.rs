use crate::{Key, KeySource, QueuedKey};
use std::collections::VecDeque;

pub(super) enum InputAction {
    NormalEnd,
    GlobalStep,
}

struct Segment {
    termcode: Option<Key>,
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
            termcode: None,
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
                termcode: None,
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
                termcode: None,
                action: None,
                keys,
                next: 0,
                repetitions: 1,
                preparing: 0,
                silent: false,
            });
        }
    }
    pub(super) fn push_terminal(&mut self, raw: Vec<Key>, key: Key) {
        if raw.is_empty() {
            self.push_back(QueuedKey::typed(key));
            return;
        }
        self.0.push_back(Segment {
            termcode: Some(key),
            action: None,
            keys: raw.into_iter().map(QueuedKey::typed).collect(),
            next: 0,
            repetitions: 1,
            preparing: 0,
            silent: false,
        });
    }
    pub(super) fn has_terminal_front(&self) -> bool {
        self.0
            .front()
            .is_some_and(|segment| segment.next == 0 && segment.termcode.is_some())
    }
    pub(super) fn convert_terminal_front(
        &mut self,
        confirming: bool,
        paging: bool,
    ) -> Option<(usize, Key)> {
        let index = if paging {
            self.message_response_position()?.0
        } else if confirming {
            let index = self
                .0
                .iter()
                .position(|segment| !matches!(segment.action, Some(InputAction::GlobalStep)))?;
            if self.0[index].action.is_some() {
                return None;
            }
            index
        } else {
            0
        };
        let segment = self.0.get_mut(index)?;
        let key = segment.termcode.take()?;
        if segment.next != 0 {
            return None;
        }
        let count = segment.keys.len();
        segment.keys = vec![QueuedKey::typed(key)];
        Some((count, key))
    }
    pub(super) fn merge_modifier_front(&mut self, remap: bool) -> Option<(QueuedKey, Key)> {
        let segment = self.0.front_mut()?;
        let input = segment.keys.get_mut(segment.next)?;
        if input.source != KeySource::Typed && (!input.remap || !remap) {
            return None;
        }
        let key = input.key.merge_character_modifier()?;
        let before = *input;
        input.key = key;
        Some((before, key))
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
    fn message_response_position(&self) -> Option<(usize, usize, u32)> {
        for (index, segment) in self.0.iter().enumerate() {
            if segment.action.is_some() {
                continue;
            }
            if let Some(offset) = segment.keys[segment.next..]
                .iter()
                .position(|key| key.source == KeySource::Typed)
            {
                return Some((index, segment.next + offset, 0));
            }
            if segment.repetitions > 1
                && let Some(offset) = segment
                    .keys
                    .iter()
                    .position(|key| key.source == KeySource::Typed)
            {
                return Some((index, offset, 1));
            }
        }
        None
    }
    pub(super) fn has_message_response(&self) -> bool {
        self.message_response_position().is_some()
    }
    pub(super) fn pop_message_response(&mut self) -> Option<(QueuedKey, bool)> {
        let (index, offset, cycle) = self.message_response_position()?;
        let segment = self.0.remove(index).expect("message response segment");
        let response = segment.keys[offset];
        let mut prefix = if cycle == 0 {
            segment.keys[segment.next..offset].to_vec()
        } else {
            segment.keys[segment.next..].to_vec()
        };
        if cycle > 0 {
            prefix.extend_from_slice(&segment.keys[..offset]);
        }
        let suffix = segment.keys[offset + 1..].to_vec();
        let mut remaining = VecDeque::new();
        let mut add = |keys: Vec<QueuedKey>, repetitions| {
            if !keys.is_empty() && repetitions > 0 {
                remaining.push_back(Segment {
                    termcode: None,
                    action: None,
                    keys,
                    next: 0,
                    repetitions,
                    preparing: 0,
                    silent: segment.silent,
                });
            }
        };
        add(prefix, 1);
        add(suffix, 1);
        add(segment.keys, segment.repetitions - cycle - 1);
        if let Some(first) = remaining.front_mut() {
            first.preparing = segment.preparing;
        }
        for (offset, segment) in remaining.into_iter().enumerate() {
            self.0.insert(index + offset, segment);
        }
        Some((response, false))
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
    #[test]
    fn more_responses_remove_only_typed_keys_from_lazy_mixed_segments() {
        let pattern = vec![
            QueuedKey {
                key: Key::Char('x'),
                source: KeySource::Mapped,
                remap: true,
            },
            QueuedKey::typed(Key::Char(' ')),
            QueuedKey {
                key: Key::Char('l'),
                source: KeySource::Macro,
                remap: true,
            },
            QueuedKey::typed(Key::Enter),
        ];
        for repetitions in 1..=4 {
            for consumed in 0..=pattern.len() * repetitions as usize {
                let mut queue = InputQueue::default();
                queue.prepend_with_silence(pattern.clone(), repetitions, true);
                let mut oracle: VecDeque<_> =
                    (0..repetitions).flat_map(|_| pattern.clone()).collect();
                for _ in 0..consumed {
                    assert_eq!(queue.pop_front(), oracle.pop_front());
                }
                while let Some(index) = oracle.iter().position(|key| key.source == KeySource::Typed)
                {
                    assert!(queue.has_message_response());
                    assert_eq!(
                        queue.pop_message_response(),
                        Some((oracle.remove(index).unwrap(), false))
                    );
                }
                assert!(!queue.has_message_response());
                while let Some(key) = oracle.pop_front() {
                    assert_eq!(queue.pop_front(), Some(key));
                }
                assert!(queue.is_empty());
            }
        }
        let mut queue = InputQueue::default();
        queue.prepend(vec![pattern[0]], u32::MAX);
        assert!(!queue.has_message_response());
    }
}
