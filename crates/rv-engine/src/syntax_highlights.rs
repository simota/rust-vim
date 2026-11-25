use crate::{BufferId, Editor};
use rv_core::{Buffer, Highlights, Snapshot};

impl Editor {
    pub fn set_syntax_highlights(
        &mut self,
        id: BufferId,
        snapshot: &Snapshot,
        highlights: Highlights,
    ) {
        if self
            .buffers
            .get(id)
            .is_some_and(|buffer| is_current(snapshot, buffer))
        {
            self.syntax_highlights
                .insert(id, (snapshot.clone(), highlights));
        }
    }

    pub fn syntax_highlights(&self, id: BufferId, buffer: &Buffer) -> Option<&Highlights> {
        let (snapshot, highlights) = self.syntax_highlights.get(&id)?;
        is_current(snapshot, buffer).then_some(highlights)
    }
}

fn is_current(snapshot: &Snapshot, buffer: &Buffer) -> bool {
    snapshot.version() == buffer.version() && snapshot.shares_text(&buffer.snapshot())
}
