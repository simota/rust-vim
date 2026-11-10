use crate::Frame;
use rv_engine::Editor;
use std::rc::Weak;

#[derive(Default)]
pub(super) struct Screen {
    identity: Weak<()>,
    frame: Option<Frame>,
}
impl Screen {
    pub(super) fn paint(&mut self, editor: &Editor, frame: &mut Frame) {
        let Some(output) = editor
            .history_output()
            .filter(|output| !output.more() && !output.prompt().is_empty())
        else {
            self.identity = Weak::new();
            self.frame = None;
            return;
        };
        let identity = output.display_identity();
        if self.identity.ptr_eq(&identity)
            && let Some(previous) = &self.frame
        {
            // Nativeのhit-enterはresize中も表示済みセルを保つ。
            let (cols, rows) = frame.dimensions();
            *frame = Frame::new(cols, rows);
            frame.set_preserve_on_resize(
                previous.preserve_on_resize() || previous.dimensions() != (cols, rows),
            );
            for y in 0..rows.min(previous.dimensions().1) {
                for x in 0..cols.min(previous.dimensions().0) {
                    frame.set_cell(x, y, previous.cell(x, y).unwrap().clone());
                }
            }
            frame.set_cursor(
                previous
                    .cursor()
                    .filter(|_| cols > 0 && rows > 0)
                    .map(|(x, y)| (x.min(cols - 1), y.min(rows - 1))),
            );
        }
        self.identity = identity;
        self.frame = Some(frame.clone());
    }
}
