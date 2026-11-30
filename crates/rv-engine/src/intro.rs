impl super::Editor {
    fn intro_buffer_version(&self) -> (super::BufferId, u64) {
        (
            self.windows[self.active_window].buffer,
            self.buffer().version(),
        )
    }
    pub fn show_intro(&mut self) {
        self.intro = Some(self.intro_buffer_version());
    }
    pub fn intro_visible(&self) -> bool {
        self.intro == Some(self.intro_buffer_version())
            && self.buffer().is_empty_buffer()
            && !self.is_modified()
            && self.tab_line_rows() == 0
            && matches!(self.layout(), super::Layout::Leaf(_))
            && !self.short_message(b'I')
    }
}
