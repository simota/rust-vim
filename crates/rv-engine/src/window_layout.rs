use crate::{Editor, OptionValue, WindowId};

pub type Weight = std::num::NonZeroU32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Layout {
    Leaf(WindowId),
    HSplit(Vec<(Layout, Weight)>),
    VSplit(Vec<(Layout, Weight)>),
}

pub(super) struct TabPage {
    pub(super) identity: u64,
    pub(super) layout: Layout,
    pub(super) window: WindowId,
    size_preference: WindowId,
    pub(super) previous: Option<WindowId>,
}

impl TabPage {
    pub(super) fn new(identity: u64, window: WindowId) -> Self {
        Self {
            identity,
            layout: Layout::Leaf(window),
            window,
            size_preference: window,
            previous: None,
        }
    }

    /// Detach a leaf and repair references within this page. A sole leaf stays
    /// attached: the editor decides whether to remove that page or quit.
    fn detach_window(&mut self, window: WindowId) -> bool {
        if self.layout == Layout::Leaf(window) {
            return false;
        }
        let next = self
            .layout
            .remove_window(window)
            .expect("window belongs to tab");
        if self.window == window {
            self.window = next;
        }
        if self.previous == Some(window) {
            self.previous = None;
        }
        if self.size_preference == window {
            self.size_preference = self.window;
        }
        true
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowFocus {
    Next,
    Reverse,
    Previous,
    First,
    Last,
    Left,
    Right,
    Up,
    Down,
}

impl WindowFocus {
    pub fn from_key(key: char) -> Option<Self> {
        Some(match key {
            'w' | '\x17' => Self::Next,
            'W' => Self::Reverse,
            'p' | '\x10' => Self::Previous,
            't' | '\x14' => Self::First,
            'b' | '\x02' => Self::Last,
            'h' | '\x08' => Self::Left,
            'l' | '\x0c' => Self::Right,
            'k' | '\x0b' => Self::Up,
            'j' | '\n' => Self::Down,
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowReorder {
    RotateForward,
    RotateBackward,
    Exchange,
}

impl WindowReorder {
    pub fn from_key(key: char) -> Option<Self> {
        match key {
            'r' | '\x12' => Some(Self::RotateForward),
            'R' => Some(Self::RotateBackward),
            'x' | '\x18' => Some(Self::Exchange),
            _ => None,
        }
    }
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

impl WindowArea {
    fn axis(self, vertical: bool) -> (u16, u16) {
        if vertical {
            (
                self.row,
                self.row
                    .saturating_add(self.rows)
                    .saturating_add(u16::from(self.status_row.is_some())),
            )
        } else {
            (self.col, self.col.saturating_add(self.cols))
        }
    }

    fn directional_neighbor(
        self,
        areas: &[Self],
        vertical: bool,
        reverse: bool,
        orthogonal: u16,
    ) -> Option<Self> {
        let (start, end) = self.axis(vertical);
        areas
            .iter()
            .copied()
            .filter_map(|candidate| {
                if candidate.window == self.window || candidate.rows == 0 || candidate.cols == 0 {
                    return None;
                }
                let (other_start, other_end) = candidate.axis(vertical);
                let distance = if reverse {
                    start.checked_sub(other_end)?
                } else {
                    other_start.checked_sub(end)?
                };
                let (cross_start, cross_end) = candidate.axis(!vertical);
                let cross_end = cross_end.saturating_add(u16::from(vertical));
                (cross_start..cross_end)
                    .contains(&orthogonal)
                    .then_some((distance, candidate))
            })
            .min_by_key(|(distance, _)| *distance)
            .map(|(_, area)| area)
    }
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
    pub(super) fn contains(&self, target: WindowId) -> bool {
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

    fn status_connection(&self, window: WindowId, inherited: bool) -> Option<bool> {
        match self {
            Self::Leaf(id) => (*id == window).then_some(inherited),
            Self::HSplit(children) | Self::VSplit(children) => {
                let vertical = matches!(self, Self::VSplit(_));
                children.iter().enumerate().find_map(|(index, (child, _))| {
                    let connected = if index + 1 == children.len() {
                        inherited
                    } else {
                        vertical
                    };
                    child.status_connection(window, connected)
                })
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

    fn add_split(
        &mut self,
        split: Split,
        region: Region,
        bottom_status: bool,
        size_preference: WindowId,
    ) -> bool {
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
        let regions = regions(children, region, direction, size_preference);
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
            children[index]
                .0
                .add_split(split, regions[index], status, size_preference)
        }
    }

    fn reorder_window(
        &mut self,
        active: WindowId,
        action: WindowReorder,
        count: Option<u32>,
        region: Region,
        bottom_status: bool,
        size_preference: WindowId,
    ) -> Result<Option<WindowId>, &'static str> {
        let Some(direction) = self.direction() else {
            return Ok(None);
        };
        let (Self::HSplit(children) | Self::VSplit(children)) = self else {
            unreachable!()
        };
        let index = children
            .iter()
            .position(|(child, _)| child.contains(active))
            .expect("active window in layout");
        let len = children.len();
        let areas = regions(children, region, direction, size_preference);
        if children[index].0 != Self::Leaf(active) {
            return children[index].0.reorder_window(
                active,
                action,
                count,
                areas[index],
                child_status(direction, index, len, bottom_status),
                size_preference,
            );
        }

        let steps = count.unwrap_or(1) as usize % len;
        let (exchange, focus) = match action {
            WindowReorder::Exchange => {
                let target = match count {
                    Some(n) => n.saturating_sub(1) as usize,
                    None if index + 1 < len => index + 1,
                    None => index - 1,
                };
                let Some((Self::Leaf(other), _)) = children.get(target) else {
                    return Ok(None);
                };
                if target == index {
                    return Ok(None);
                }
                (Some(target), *other)
            }
            _ => {
                if children
                    .iter()
                    .any(|(child, _)| !matches!(child, Self::Leaf(_)))
                {
                    return Err("E443: Cannot rotate when another window is split");
                }
                if steps == 0 {
                    return Ok(None);
                }
                (None, active)
            }
        };

        // Window content sizes travel with the windows. A horizontal separator
        // belongs to its position and can appear or disappear at the bottom.
        let separator = |i| {
            u16::from(
                direction == SplitDirection::Horizontal
                    && child_status(direction, i, len, bottom_status),
            )
        };
        let visible = areas
            .iter()
            .enumerate()
            .all(|(i, area)| area.extent(direction) > separator(i));
        if visible {
            for (i, ((_, share), area)) in children.iter_mut().zip(areas).enumerate() {
                *share = weight(area.extent(direction) - separator(i));
            }
        }
        if let Some(target) = exchange {
            children.swap(index, target);
        } else if action == WindowReorder::RotateForward {
            children.rotate_right(steps);
        } else {
            children.rotate_left(steps);
        }
        if visible && direction == SplitDirection::Horizontal {
            for (i, (_, share)) in children.iter_mut().enumerate() {
                *share =
                    Weight::new(share.get() + u32::from(separator(i))).expect("positive extent");
            }
        }
        Ok(Some(focus))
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
        let sidebar = self.file_tree_width();
        Region {
            col: sidebar,
            row: tab_line,
            cols: self.cols - sidebar,
            rows: self.rows.saturating_sub(1 + tab_line),
        }
    }

    fn last_window_status(&self, multiple: bool) -> bool {
        matches!(self.option("laststatus"), Some(OptionValue::Int(2)))
            || (multiple && matches!(self.option("laststatus"), Some(OptionValue::Int(1))))
    }

    pub fn window_status_connects_right(&self, window: WindowId) -> bool {
        self.layout()
            .status_connection(window, false)
            .unwrap_or(false)
    }

    pub fn window_areas(&self) -> Vec<WindowArea> {
        self.tab_window_areas(self.active_tab)
    }

    pub(super) fn tab_window_areas(&self, index: usize) -> Vec<WindowArea> {
        let tab = &self.tabs[index];
        let mut output = Vec::new();
        tab.layout.collect_areas(
            self.layout_region(),
            tab.size_preference,
            self.last_window_status(tab.layout.direction().is_some()),
            &mut output,
        );
        output
    }

    pub fn focus_window(&mut self, focus: WindowFocus, count: Option<u32>) -> bool {
        let areas = self.window_areas();
        let current = areas
            .iter()
            .position(|area| area.window == self.active_window)
            .expect("active window in layout");
        if focus == WindowFocus::Left
            && areas[current].col == self.file_tree_width()
            && self.file_tree_width() > 0
        {
            self.focus_tree(true);
            return true;
        }
        let target = match focus {
            WindowFocus::Next | WindowFocus::Reverse => {
                if areas.len() == 1 && count != Some(1) {
                    return false;
                }
                let index = if let Some(number) = count {
                    (number.saturating_sub(1) as usize).min(areas.len() - 1)
                } else if focus == WindowFocus::Next {
                    (current + 1) % areas.len()
                } else {
                    (current + areas.len() - 1) % areas.len()
                };
                areas[index].window
            }
            WindowFocus::Previous => {
                let Some(previous) = self.tabs[self.active_tab].previous else {
                    return false;
                };
                previous
            }
            WindowFocus::First => areas[0].window,
            WindowFocus::Last => areas[areas.len() - 1].window,
            direction => {
                let vertical = matches!(direction, WindowFocus::Up | WindowFocus::Down);
                let reverse = matches!(direction, WindowFocus::Left | WindowFocus::Up);
                let mut area = areas[current];
                let (row, col) = self.window_cursor_cell(area);
                let orthogonal = if vertical { col } else { row };
                for _ in 0..(count.unwrap_or(1) as usize).min(areas.len()) {
                    let Some(next) =
                        area.directional_neighbor(&areas, vertical, reverse, orthogonal)
                    else {
                        break;
                    };
                    area = next;
                }
                area.window
            }
        };
        self.focus_layout_window(target);
        true
    }

    pub(super) fn focus_layout_window(&mut self, target: WindowId) {
        if target != self.active_window {
            self.activate_layout_window(target);
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
    }

    pub fn reorder_window(
        &mut self,
        action: WindowReorder,
        count: Option<u32>,
    ) -> Result<(), &'static str> {
        let region = self.layout_region();
        let bottom_status = self.last_window_status(self.layout().direction().is_some());
        let tab = &mut self.tabs[self.active_tab];
        let Some(target) = tab.layout.reorder_window(
            self.active_window,
            action,
            count,
            region,
            bottom_status,
            tab.size_preference,
        )?
        else {
            return Ok(());
        };
        if target != self.active_window {
            self.activate_layout_window(target);
        }
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Ok(())
    }

    fn activate_layout_window(&mut self, target: WindowId) {
        if self.windows[target].buffer != self.windows[self.active_window].buffer
            && matches!(self.mode, crate::Mode::Visual { .. })
        {
            self.leave_visual();
        }
        let tab = &mut self.tabs[self.active_tab];
        tab.previous = Some(self.active_window);
        tab.window = target;
        self.active_window = target;
        self.clamp_active_window_cursor();
        self.note_buffer_used(self.windows[target].buffer);
    }

    pub(super) fn clamp_active_window_cursor(&mut self) {
        let pane = &mut self.windows[self.active_window];
        let buffer = &self.buffers[pane.buffer];
        let cursor = if self.mode == crate::Mode::Insert {
            buffer.editing_floor_pos(pane.cursor)
        } else {
            crate::motion::mark_destination_at(buffer, pane.cursor, false).expect("cursor line")
        };
        if cursor != pane.cursor {
            pane.cursor = cursor;
            pane.desired_column = None;
            pane.ex_line_context = None;
        }
    }

    fn window_cursor_cell(&self, area: WindowArea) -> (u16, u16) {
        let pane = &self.windows[area.window];
        let buffer = &self.buffers[pane.buffer];
        let (metrics, gutter) = self
            .window_text_metrics(area.window, area.cols)
            .expect("active window metrics");
        let line = buffer.line_content(pane.cursor.line).expect("cursor line");
        let cursor_column = crate::motion::cursor_column(line, pane.cursor.byte, metrics);
        let (wrap_row, column) = metrics.screen_position(cursor_column);
        let limit = usize::from(area.rows).saturating_add(pane.top_screen_row);
        let mut row = 0usize;
        for line in pane.topline..pane.cursor.line {
            let text = buffer.line_content(line).expect("viewport line");
            row = row.saturating_add(crate::half_page::line_height(
                text,
                metrics,
                limit.saturating_sub(row).max(1),
            ));
            if row >= limit {
                break;
            }
        }
        let row = row
            .saturating_add(wrap_row)
            .saturating_sub(pane.top_screen_row)
            .min(usize::from(area.rows.saturating_sub(1))) as u16;
        let column = column
            .saturating_add(gutter)
            .min(area.cols.saturating_sub(1));
        (
            area.row.saturating_add(row),
            area.col.saturating_add(column),
        )
    }

    pub(super) fn current_buffer_is_shared(&self) -> bool {
        self.window_buffer_is_shared(self.active_window)
    }

    pub(super) fn window_tab(&self, window: WindowId) -> Option<usize> {
        self.tabs.iter().position(|tab| tab.layout.contains(window))
    }

    fn restore_tab_window(&mut self) {
        self.active_window = self.tabs[self.active_tab].window;
        self.clamp_active_window_cursor();
        self.note_buffer_used(self.windows[self.active_window].buffer);
    }

    /// Remove a page when another page will remain. Window disposal and
    /// buffer unloading depend on the command that requested the close.
    pub(super) fn remove_tab_page(&mut self, index: usize) {
        let page = self.tabs.remove(index);
        if index == self.active_tab {
            self.previous_tab = None;
            self.active_tab = index.min(self.tabs.len() - 1);
            self.restore_tab_window();
        } else {
            if index < self.active_tab {
                self.active_tab -= 1;
            }
            if self.previous_tab == Some(page.identity) {
                self.previous_tab = None;
            }
        }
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
        let unload = force || !self.keep_hidden_buffers();
        self.remove_window(window, unload)
    }

    /// Closes `window`; its buffer is unloaded when `unload` is set and no
    /// other window shows it.
    pub(super) fn remove_window(&mut self, window: WindowId, unload: bool) -> Vec<crate::Effect> {
        let previous_tab_line = self.tab_line_rows();
        let owner = self
            .window_tab(window)
            .expect("live window belongs to a tab");
        let active_page = owner == self.active_tab;
        let detached = self.tabs[owner].detach_window(window);
        if detached {
            if window == self.active_window {
                self.restore_tab_window();
            }
        } else if self.tabs.len() > 1 {
            self.remove_tab_page(owner);
        } else {
            return vec![crate::Effect::Quit];
        }
        let buffer = self.windows.remove(window).expect("closed window").buffer;
        if unload && !self.windows.values().any(|pane| pane.buffer == buffer) {
            self.unload_buffer(buffer);
        }
        self.update_tab_line(previous_tab_line);
        if detached {
            self.reset_tab_scroll(owner);
        } else if active_page {
            self.reset_active_tab_scroll();
        }
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        Vec::new()
    }

    pub(super) fn unload_buffer(&mut self, buffer: crate::BufferId) {
        self.files.remove(&buffer);
        self.syntax_highlights.remove(&buffer);
        self.unloaded_file_options.remove(&buffer);
        self.saved_file_options.remove(&buffer);
        self.no_eol_lines.remove(&buffer);
        let text = &mut self.buffers[buffer];
        text.unload_text();
        self.saved_versions.insert(buffer, text.state_version());
        self.reset_journal(buffer);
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
        for tab in &mut self.tabs {
            tab.layout
                .resize_tab_line(previous, tab.size_preference, delta);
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

    pub fn show_tabs(&mut self, output: &mut Vec<crate::MessageLine>) {
        let appending = !output.is_empty();
        for index in 0..self.tabs.len() {
            output.push(format!("Tab page {}", index + 1).into());
            for area in self.tab_window_areas(index) {
                let (name, modified, _) = self.window_status(area.window).expect("tab window");
                let mut line = b"    ".to_vec();
                if area.window == self.active_window {
                    line[0] = b'>';
                }
                if modified {
                    line[2] = b'+';
                }
                line.extend_from_slice(name.as_encoded_bytes());
                output.push(crate::format_native_message(&line, false));
            }
        }
        self.show_print_output(output.clone(), self.cursor(), appending);
    }

    pub fn tab_count(&self) -> usize {
        self.tabs.len()
    }

    pub fn active_tab_index(&self) -> usize {
        self.active_tab
    }

    pub fn move_current_tab(&mut self, index: usize) -> Result<(), String> {
        if index >= self.tabs.len() {
            return Err("E16: Invalid range".into());
        }
        if index != self.active_tab {
            let page = self.tabs.remove(self.active_tab);
            self.tabs.insert(index, page);
            self.active_tab = index;
            self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
        }
        Ok(())
    }

    pub fn navigate_tabs(&mut self, forward: bool, count: Option<usize>) -> Result<(), String> {
        let tabs = self.tab_count();
        let target = if forward {
            match count {
                Some(n) => n.checked_sub(1).ok_or("E16: Invalid range")?,
                None => (self.active_tab + 1) % tabs,
            }
        } else {
            (self.active_tab + tabs - count.unwrap_or(1) % tabs) % tabs
        };
        self.select_tab(target)
    }

    pub fn previous_tab_index(&self) -> Option<usize> {
        let previous = self.previous_tab?;
        self.tabs.iter().position(|page| page.identity == previous)
    }

    pub fn select_tab(&mut self, index: usize) -> Result<(), String> {
        if index >= self.tabs.len() {
            return Err("E16: Invalid range".into());
        }
        if index != self.active_tab {
            self.previous_tab = Some(self.tabs[self.active_tab].identity);
            self.tabs[self.active_tab].window = self.active_window;
            self.active_tab = index;
            self.restore_tab_window();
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
        pane.argument_index = previous.argument_index;
        pane.jumps = previous.jumps.clone();
        let new = self.windows.insert(pane);
        self.record_window_jump_from(new, source);
        self.tabs[self.active_tab].window = source;
        self.insert_tab(position, new);
        Ok(new)
    }

    fn insert_tab(&mut self, position: usize, window: WindowId) {
        let previous_tab_line = self.tab_line_rows();
        self.previous_tab = Some(self.tabs[self.active_tab].identity);
        self.tabs
            .insert(position, TabPage::new(self.next_tab_id, window));
        self.next_tab_id += 1;
        self.active_tab = position;
        self.active_window = window;
        self.update_tab_line(previous_tab_line);
        self.reset_active_tab_scroll();
        self.screen_redraw_generation = self.screen_redraw_generation.wrapping_add(1);
    }

    pub fn move_window_to_tab(&mut self, count: Option<u32>, silence: crate::ExSilence) {
        let position = count.map_or(self.active_tab + 1, |n| {
            (n.saturating_sub(1) as usize).min(self.tabs.len())
        });
        let window = self.active_window;
        let source = &mut self.tabs[self.active_tab];
        if !source.detach_window(window) {
            if silence == crate::ExSilence::Inherit {
                self.report_text_cursor_message("Already only one window".into());
            }
            return;
        }
        self.reset_active_tab_scroll();
        self.insert_tab(position, window);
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
        self.split_window_at(direction, size, after)
    }

    pub(super) fn split_window_at(
        &mut self,
        direction: SplitDirection,
        size: Option<u16>,
        after: bool,
    ) -> Result<WindowId, String> {
        let current = self.active_window;
        let new = self.windows.insert(self.windows[current].clone());
        let region = self.layout_region();
        let bottom_status = self.last_window_status(true);
        let tab = &mut self.tabs[self.active_tab];
        if !tab.layout.add_split(
            Split {
                current,
                new,
                direction,
                after,
                size,
            },
            region,
            bottom_status,
            tab.size_preference,
        ) {
            self.windows.remove(new);
            return Err("E36: Not enough room".into());
        }
        tab.previous = Some(current);
        tab.window = new;
        tab.size_preference = new;
        self.active_window = new;
        self.windows[new]
            .option_defaults
            .insert("scroll", OptionValue::Int(0));
        self.reset_active_tab_scroll();
        Ok(new)
    }
}

impl Editor {
    /// Split off a window of `size` rows below all others, spanning the
    /// whole width (Vim's `:botright split`, used by `:copen`).
    pub(super) fn split_window_bottom(&mut self, size: u16) -> Result<WindowId, String> {
        let current = self.active_window;
        let new = self.windows.insert(self.windows[current].clone());
        let region = self.layout_region();
        let bottom_status = self.last_window_status(true);
        let split = Split {
            current,
            new,
            direction: SplitDirection::Horizontal,
            after: true,
            size: Some(size),
        };
        let Some((old_weight, new_weight)) = split.weights(region, bottom_status) else {
            self.windows.remove(new);
            return Err("E36: Not enough room".into());
        };
        let tab = &mut self.tabs[self.active_tab];
        let old = std::mem::replace(&mut tab.layout, Layout::Leaf(new));
        tab.layout = Layout::HSplit(vec![(old, old_weight), (Layout::Leaf(new), new_weight)]);
        tab.previous = Some(current);
        tab.window = new;
        tab.size_preference = new;
        self.active_window = new;
        self.windows[new]
            .option_defaults
            .insert("scroll", OptionValue::Int(0));
        self.reset_active_tab_scroll();
        Ok(new)
    }
}
