use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    Frame,
};
use std::rc::Rc;

use super::text::calculate_input_height;

pub struct PaneLayoutRenderer {
    pub menu_height: u16,
    pub status_height: u16,
    pub last_history_width: u16,
    pub last_history_height: u16,
    pub last_input_width: u16,
    pub last_input_height: u16,
    pub last_artifact_width: u16,
    pub last_artifact_height: u16,
}

impl Default for PaneLayoutRenderer {
    fn default() -> Self {
        Self {
            menu_height: 1,
            status_height: 1,
            last_history_width: 40,
            last_history_height: 10,
            last_input_width: 40,
            last_input_height: 5,
            last_artifact_width: 40,
            last_artifact_height: 10,
        }
    }
}

impl PaneLayoutRenderer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear_background(&self, frame: &mut Frame, area: Rect, theme: &crate::ui::theme::Theme) {
        let buf = frame.buffer_mut();
        let bg_style = Style::default().bg(theme.get_bg());
        for y in 0..area.height {
            for x in 0..area.width {
                buf.get_mut(x, y).set_style(bg_style);
            }
        }
    }

    pub fn build_main_layout(&self, area: Rect) -> Rc<[Rect]> {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(self.menu_height),
                Constraint::Min(0),
                Constraint::Length(self.status_height),
            ])
            .split(area)
    }

    pub fn build_content_layout(&self, area: Rect, show_terminal: bool) -> Rc<[Rect]> {
        if show_terminal {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Min(0), Constraint::Length(10)])
                .split(area)
        } else {
            Rc::from(vec![area])
        }
    }

    pub fn update_history_dims(&mut self, width: u16, height: u16) {
        self.last_history_width = width.saturating_sub(2);
        self.last_history_height = height.saturating_sub(2);
    }

    pub fn update_input_dims(&mut self, width: u16, height: u16) {
        self.last_input_width = width.saturating_sub(2);
        self.last_input_height = height.saturating_sub(2);
    }

    pub fn update_artifact_dims(&mut self, width: u16, height: u16) {
        self.last_artifact_width = width.saturating_sub(2);
        self.last_artifact_height = height.saturating_sub(2);
    }

    pub fn build_main_content_layout(
        &self,
        area: Rect,
        show_tree: bool,
        show_artifacts: bool,
    ) -> Rc<[Rect]> {
        let mut constraints = Vec::new();
        if show_tree {
            constraints.push(Constraint::Percentage(20));
        }
        constraints.push(Constraint::Min(0));
        if show_artifacts {
            constraints.push(Constraint::Percentage(40));
        }

        Layout::default()
            .direction(Direction::Horizontal)
            .constraints(constraints)
            .split(area)
    }

    pub fn build_tree_panel_layout(&self, area: Rect) -> Rc<[Rect]> {
        let tool_pane_height = (area.height / 3).max(4);
        let tree_height = area.height.saturating_sub(tool_pane_height);
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(tree_height),
                Constraint::Length(tool_pane_height),
            ])
            .split(area)
    }

    pub fn build_center_layout(&self, area: Rect, input_buffer: &str) -> Rc<[Rect]> {
        let input_height = calculate_input_height(input_buffer, area.width);
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(0), Constraint::Length(input_height)])
            .split(area)
    }

    pub fn build_right_layout(&self, area: Rect, show_debug: bool) -> Rc<[Rect]> {
        if show_debug {
            Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(70), Constraint::Percentage(30)])
                .split(area)
        } else {
            Rc::from(vec![area])
        }
    }
}
