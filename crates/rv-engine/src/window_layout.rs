use crate::{Editor, OptionValue, WindowId};

pub type Weight = std::num::NonZeroU32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Layout {
    Leaf(WindowId),
    HSplit(Vec<(Layout, Weight)>),
    VSplit(Vec<(Layout, Weight)>),
}

pub(super) struct TabPage {
    pub(super) layout: Layout,
    window: WindowId,
}

impl TabPage {
    pub(super) fn new(window: WindowId) -> Self {
        Self {
            layout: Layout::Leaf(window),
            window,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WindowArea {
    pub window: WindowId,
    pub col: u16,
    pub row: u16,
    pub cols: u16,
    pub rows: u16,
    pub status_row: Option<u16>,
}

#[derive(Clone, Copy)]
struct Region {
    col: u16,
    row: u16,
    cols: u16,
    rows: u16,
}

impl Region {
    fn extent(self, direction: SplitDirection) -> u16 {
        match direction {
            SplitDirection::Horizontal => self.rows,
            SplitDirection::Vertical => self.cols,
        }
    }

    fn partition(
        self,
        direction: SplitDirection,
        sizes: impl IntoIterator<Item = u16>,
    ) -> Vec<Self> {
        let mut origin = match direction {
            SplitDirection::Horizontal => self.row,
            SplitDirection::Vertical => self.col,
        };
        let end = origin.saturating_add(self.extent(direction));
        sizes
            .into_iter()
            .map(|extent| {
                let extent = extent.min(end - origin);
                let region = match direction {
                    SplitDirection::Horizontal => Self {
                        row: origin,
                        rows: extent,
                        ..self
                    },
                    SplitDirection::Vertical => Self {
                        col: origin,
                        cols: extent,
                        ..self
                    },
                };
                origin += extent;
                if direction == SplitDirection::Vertical {
                    origin = origin.saturating_add(1).min(end);
                }
                region
            })
            .collect()
    }
}

#[derive(Clone, Copy)]
struct Split {
    current: WindowId,
    new: WindowId,
    direction: SplitDirection,
    after: bool,
    size: Option<u16>,
}

impl Split {
    fn weights(self, region: Region, bottom_status: bool) -> Option<(Weight, Weight)> {
        let horizontal = self.direction == SplitDirection::Horizontal;
        let extent = region
            .extent(self.direction)
            .saturating_sub(u16::from(!horizontal));
        let new_status = horizontal && (!self.after || bottom_status);
        let old_status = horizontal && (self.after || bottom_status);
        let min_new = 1 + u16::from(new_status);
        let min_old = 1 + u16::from(old_status);
        if extent < min_new + min_old {
            return None;
        }
        Some(if let Some(size) = self.size {
            let new_extent = size
                .saturating_add(u16::from(new_status))
                .clamp(min_new, extent - min_old);
            (weight(extent - new_extent), weight(new_extent))
        } else {
            (Weight::MIN, Weight::MIN)
        })
    }
}

fn weight(size: u16) -> Weight {
    Weight::new(u32::from(size)).unwrap_or(Weight::MIN)
}

fn child_status(
    direction: SplitDirection,
    index: usize,
    count: usize,
    bottom_status: bool,
) -> bool {
    bottom_status || (direction == SplitDirection::Horizontal && index + 1 < count)
}

fn regions(
    children: &[(Layout, Weight)],
    region: Region,
    direction: SplitDirection,
    active: WindowId,
) -> Vec<Region> {
    let separators = if direction == SplitDirection::Vertical {
        u16::try_from(children.len().saturating_sub(1)).unwrap_or(u16::MAX)
    } else {
        0
    };
    let available = region.extent(direction).saturating_sub(separators);
    let total: u64 = children
        .iter()
        .map(|(_, weight)| u64::from(weight.get()))
        .sum();
    let shares: Vec<_> = children
        .iter()
        .map(|(_, weight)| {
            let numerator = u64::from(available) * u64::from(weight.get());
            (numerator / total, numerator % total)
        })
        .collect();
    let mut sizes: Vec<u16> = shares.iter().map(|&(extent, _)| extent as u16).collect();
    let mut order: Vec<_> = (0..children.len()).collect();
    order.sort_by_key(|&index| {
        (
            std::cmp::Reverse(shares[index].1),
            !children[index].0.contains(active),
            index,
        )
    });
    let remaining = usize::from(available - sizes.iter().sum::<u16>());
    for index in order.into_iter().take(remaining) {
        sizes[index] += 1;
    }
    region.partition(direction, sizes)
}

impl Layout {
    fn contains(&self, target: WindowId) -> bool {
        match self {
            Self::Leaf(window) => *window == target,
            Self::HSplit(children) | Self::VSplit(children) => {
                children.iter().any(|(child, _)| child.contains(target))
            }
        }
    }

    fn edge_window(&self, first: bool) -> WindowId {
        match self {
            Self::Leaf(window) => *window,
            Self::HSplit(children) | Self::VSplit(children) => {
                let child = if first {
                    children.first()
                } else {
                    children.last()
                };
                child.expect("nonempty split").0.edge_window(first)
            }
        }
    }

    fn remove_window(&mut self, window: WindowId) -> Option<WindowId> {
        let (Self::HSplit(children) | Self::VSplit(children)) = self else {
            return None;
        };
        let index = children
            .iter()
            .position(|(child, _)| child.contains(window))?;
        if children[index].0 != Self::Leaf(window) {
            return children[index].0.remove_window(window);
        }
        children.remove(index);
        let next = if let Some((child, _)) = children.get(index) {
            child.edge_window(true)
        } else {
            children
                .last()
                .expect("remaining window")
                .0
                .edge_window(false)
        };
        if children.len() == 1 {
            *self = children.pop().expect("remaining window").0;
        }
        Some(next)
    }

    fn window_count(&self) -> usize {
        match self {
            Self::Leaf(_) => 1,
            Self::HSplit(children) | Self::VSplit(children) => {
                children.iter().map(|(child, _)| child.window_count()).sum()
            }
        }
    }

    fn is_modified(&self, editor: &Editor) -> bool {
        match self {
            Self::Leaf(window) => editor.buffer_is_modified(editor.windows[*window].buffer),
            Self::HSplit(children) | Self::VSplit(children) => {
                children.iter().any(|(child, _)| child.is_modified(editor))
            }
        }
    }

    fn direction(&self) -> Option<SplitDirection> {
        match self {
            Self::Leaf(_) => None,
            Self::HSplit(_) => Some(SplitDirection::Horizontal),
            Self::VSplit(_) => Some(SplitDirection::Vertical),
        }
    }

    fn add_split(&mut self, split: Split, region: Region, bottom_status: bool) -> bool {
        let Some(direction) = self.direction() else {
            let Some((old_weight, new_weight)) = split.weights(region, bottom_status) else {
                return false;
            };
            let mut children = vec![(Self::Leaf(split.current), old_weight)];
            children.insert(
                usize::from(split.after),
                (Self::Leaf(split.new), new_weight),
            );
            *self = match split.direction {
                SplitDirection::Horizontal => Self::HSplit(children),
                SplitDirection::Vertical => Self::VSplit(children),
            };
            return true;
        };
        let (Self::HSplit(children) | Self::VSplit(children)) = self else {
            unreachable!()
        };
        let index = children
            .iter()
            .position(|(child, _)| child.contains(split.current))
            .expect("active window belongs to the current tab");
        let regions = regions(children, region, direction, split.current);
        let status = child_status(direction, index, children.len(), bottom_status);
        if direction == split.direction && children[index].0 == Self::Leaf(split.current) {
            let Some((old_weight, new_weight)) = split.weights(regions[index], status) else {
                return false;
            };
            for ((_, weight_value), area) in children.iter_mut().zip(&regions) {
                *weight_value = if split.size.is_some() {
                    weight(area.extent(direction))
                } else {
                    Weight::MIN
                };
            }
            children[index].1 = old_weight;
            children.insert(
                index + usize::from(split.after),
                (Self::Leaf(split.new), new_weight),
            );
            true
        } else {
            children[index].0.add_split(split, regions[index], status)
        }
    }

    fn resize_tab_line(&mut self, region: Region, active: WindowId, delta: i16) {
        let Some(direction) = self.direction() else {
            return;
        };
        let (Self::HSplit(children) | Self::VSplit(children)) = self else {
            unreachable!();
        };
        let areas = regions(children, region, direction, active);
        let last = children.len() - 1;
        for (index, ((child, share), area)) in children.iter_mut().zip(areas).enumerate() {
            match direction {
                SplitDirection::Horizontal => {
                    let difference = if index == last { delta } else { 0 };
                    *share = weight(area.rows.saturating_add_signed(difference));
                    if difference != 0 {
                        child.resize_tab_line(area, active, difference);
                    }
                }
                SplitDirection::Vertical => child.resize_tab_line(area, active, delta),
            }
        }
    }

    fn collect_areas(
        &self,
        region: Region,
        active: WindowId,
        bottom_status: bool,
        output: &mut Vec<WindowArea>,
    ) {
        match self {
            Self::Leaf(window) => {
                let status = bottom_status && region.rows != 0;
                let rows = region.rows - u16::from(status);
                output.push(WindowArea {
                    window: *window,
                    col: region.col,
                    row: region.row,
                    cols: region.cols,
                    rows,
                    status_row: status.then_some(region.row + rows),
                });
            }
            Self::HSplit(children) | Self::VSplit(children) => {
                let direction = self.direction().expect("split direction");
                for (index, ((child, _), region)) in children
                    .iter()
                    .zip(regions(children, region, direction, active))
                    .enumerate()
                {
                    child.collect_areas(
                        region,
                        active,
                        child_status(direction, index, children.len(), bottom_status),
                        output,
                    );
                }
            }
        }
    }
}

impl Editor {
    fn layout_region(&self) -> Region {
        let tab_line = self.tab_line_rows();
        Region {
            col: 0,
            row: tab_line,
            cols: self.cols,
            rows: self.rows.saturating_sub(1 + tab_line),
        }
    }

    fn last_window_status(&self, multiple: bool) -> bool {
        matches!(self.option("laststatus"), Some(OptionValue::Int(2)))
            || (multiple && matches!(self.option("laststatus"), Some(OptionValue::Int(1))))
    }

    pub fn window_areas(&self) -> Vec<WindowArea> {
        self.tab_window_areas(self.active_tab)
    }

    pub(super) fn tab_window_areas(&self, index: usize) -> Vec<WindowArea> {
        let tab = &self.tabs[index];
        let active = if index == self.active_tab {
            self.active_window
        } else {
            tab.window
        };
        let mut output = Vec::new();
        tab.layout.collect_areas(
            self.layout_region(),
            active,
            self.last_window_status(tab.layout.direction().is_some()),
            &mut output,
        );
        output
    }

    pub(super) fn current_buffer_is_shared(&self) -> bool {
        self.window_buffer_is_shared(self.active_window)
    }

    pub(super) fn window_buffer_is_shared(&self, window: WindowId) -> bool {
        let buffer = self.windows[window].buffer;
        self.windows
            .iter()
            .any(|(id, pane)| id != window && pane.buffer == buffer)
    }

    pub(super) fn finish_window_quit(
        &mut self,
        window: WindowId,
        force: bool,
    ) -> Vec<crate::Effect> {
        let previous_tab_line = self.tab_line_rows();
        let next = if let Some(next) = self.tabs[self.active_tab].layout.remove_window(window) {
            next
        } else if self.tabs.len() > 1 {
            self.tabs.remove(self.active_tab);
            self.active_tab = self.active_tab.min(self.tabs.len() - 1);
            self.tabs[self.active_tab].window
        } else {
            return vec![crate::Effect::Quit];
        };
        let buffer = self.windows.remove(window).expect("closed window").buffer;
        if self.active_window == window {
            self.active_window = next;
            self.note_buffer_used(self.windows[next].buffer);
        }
        if (force || !self.keep_hidden_buffers())
            && !self.windows.values().any(|pane| pane.buffer == buffer)
        {
            self.unload_buffer(buffer);
        }
        self.update_tab_line(previous_tab_line);
        self.reset_active_tab_scroll();
        Vec::new()
    }

    pub(super) fn unload_buffer(&mut self, buffer: crate::BufferId) {
        self.files.remove(&buffer);
        self.unloaded_file_options.remove(&buffer);
        self.saved_file_options.remove(&buffer);
        self.no_eol_lines.remove(&buffer);
        let text = &mut self.buffers[buffer];
        text.unload_text();
        self.saved_versions.insert(buffer, text.state_version());
    }

    pub fn tab_line_rows(&self) -> u16 {
        u16::from(
            self.rows > 1
                && match self.global_option("showtabline") {
                    Some(OptionValue::Int(1)) => self.tabs.len() > 1,
                    Some(OptionValue::Int(value)) => *value != 0,
                    _ => false,
                },
        )
    }

    pub(super) fn update_tab_line(&mut self, previous_rows: u16) {
        let rows = self.tab_line_rows();
        if previous_rows == rows {
            return;
        }
        let previous = Region {
            col: 0,
            row: previous_rows,
            cols: self.cols,
            rows: self.rows.saturating_sub(1 + previous_rows),
        };
        let delta = previous_rows as i16 - rows as i16;
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            let active = if index == self.active_tab {
                self.active_window
            } else {
                tab.window
            };
            tab.layout.resize_tab_line(previous, active, delta);
        }
        self.reset_scroll_for_height();
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
    }

    pub fn tab_label(&self, index: usize) -> Option<(std::ffi::OsString, usize, bool)> {
        let tab = self.tabs.get(index)?;
        let window = if index == self.active_tab {
            self.active_window
        } else {
            tab.window
        };
        let (name, _, _) = self.window_status(window)?;
        Some((
            name,
            tab.layout.window_count(),
            tab.layout.is_modified(self),
        ))
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn active_tab_index(&self) -> usize {
        self.active_tab
    }

    pub fn select_tab(&mut self, index: usize) -> Result<(), String> {
        let window = self.tabs.get(index).ok_or("E16: Invalid range")?.window;
        if index != self.active_tab {
            self.tabs[self.active_tab].window = self.active_window;
            self.active_tab = index;
            self.active_window = window;
            self.note_buffer_used(self.windows[window].buffer);
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
        Ok(())
    }

    pub(super) fn create_tab(
        &mut self,
        position: Option<usize>,
        empty: bool,
    ) -> Result<WindowId, String> {
        let position = position.unwrap_or(self.active_tab + 1);
        if position > self.tabs.len() {
            return Err("E16: Invalid range".into());
        }
        let buffer = if empty {
            let buffer = self.new_buffer(String::new());
            crate::visual::initialize_marks(&mut self.buffers[buffer]);
            buffer
        } else {
            self.windows[self.active_window].buffer
        };
        let source = self.active_window;
        let previous = &self.windows[source];
        let mut pane = crate::Window::new(buffer, &self.options, self.rows);
        pane.option_defaults = previous.option_defaults.clone();
        pane.option_defaults.insert("scroll", OptionValue::Int(0));
        let values = if empty {
            pane.option_defaults.clone()
        } else {
            previous.options[&buffer].clone()
        };
        pane.options.insert(buffer, values);
        pane.alternate = Some(previous.buffer);
        pane.jumps = previous.jumps.clone();
        let new = self.windows.insert(pane);
        self.record_window_jump_from(new, source);
        self.tabs[self.active_tab].window = source;
        let previous_tab_line = self.tab_line_rows();
        self.tabs.insert(position, TabPage::new(new));
        self.active_tab = position;
        self.active_window = new;
        self.update_tab_line(previous_tab_line);
        self.reset_active_tab_scroll();
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Ok(new)
    }

    pub fn split_window(
        &mut self,
        direction: SplitDirection,
        size: Option<u16>,
    ) -> Result<WindowId, String> {
        let option = match direction {
            SplitDirection::Horizontal => "splitbelow",
            SplitDirection::Vertical => "splitright",
        };
        let after = self.option(option) == Some(&OptionValue::Bool(true));
        let current = self.active_window;
        let new = self.windows.insert(self.windows[current].clone());
        let region = self.layout_region();
        let bottom_status = self.last_window_status(true);
        if !self.tabs[self.active_tab].layout.add_split(
            Split {
                current,
                new,
                direction,
                after,
                size,
            },
            region,
            bottom_status,
        ) {
            self.windows.remove(new);
            return Err("E36: Not enough room".into());
        }
        self.active_window = new;
        self.windows[new]
            .option_defaults
            .insert("scroll", OptionValue::Int(0));
        self.reset_active_tab_scroll();
        Ok(new)
    }
}
