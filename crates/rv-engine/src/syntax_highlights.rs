use crate::{BufferId, Editor, Effect, RequestId};
use rv_core::{Buffer, Highlights, Snapshot};
use std::{ops::Range, path::Path};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxRequest {
    pub id: RequestId,
    pub buffer: BufferId,
    pub snapshot: Snapshot,
    pub viewports: Vec<Range<usize>>,
}

impl Editor {
    pub fn syntax_path(&self, buffer: BufferId) -> Option<&Path> {
        self.files
            .get(&buffer)
            .map(|file| &file.path)
            .or_else(|| self.buffer_names.get(&buffer))
            .map(|path| path.as_path())
    }

    pub fn request_syntax(
        &mut self,
        buffer: BufferId,
        viewports: Vec<Range<usize>>,
    ) -> Option<Effect> {
        let text = self.buffers.get(buffer)?;
        if self.syntax_requests.get(&buffer).is_some_and(|previous| {
            previous.viewports == viewports && is_current(&previous.snapshot, text)
        }) {
            return None;
        }
        self.next_request = self
            .next_request
            .checked_add(1)
            .expect("request ID overflow");
        let request = SyntaxRequest {
            id: RequestId(self.next_request),
            buffer,
            snapshot: text.snapshot(),
            viewports,
        };
        self.syntax_requests.insert(buffer, request.clone());
        Some(Effect::ParseSyntax(request))
    }

    pub fn retain_visible_syntax(&mut self, buffers: &[BufferId]) {
        self.syntax_requests.retain(|id, _| buffers.contains(id));
        self.syntax_highlights.retain(|id, _| buffers.contains(id));
    }

    pub(super) fn finish_syntax(
        &mut self,
        buffer: BufferId,
        request: RequestId,
        highlights: Highlights,
    ) {
        let Some(pending) = self
            .syntax_requests
            .get(&buffer)
            .filter(|pending| pending.id == request)
        else {
            return;
        };
        let snapshot = pending.snapshot.clone();
        self.set_syntax_highlights(buffer, &snapshot, highlights);
    }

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
