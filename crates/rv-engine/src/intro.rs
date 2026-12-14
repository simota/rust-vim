impl super::Editor {
    fn intro_buffer_version(&self) -> (super::BufferId, u64) {
        (
            self.windows[self.active_window].buffer,
            self.buffer().version(),
        )
    }
    /// Request an editing guide in the existing status row. Startup config
    /// can still change its visibility with 'laststatus'.
    pub fn enable_guide(&mut self) {
        self.set_option("laststatus", crate::OptionValue::Int(2))
            .expect("valid laststatus");
        self.guide = true;
    }

    pub fn guide_enabled(&self) -> bool {
        self.guide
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
