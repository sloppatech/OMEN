#![allow(unused_imports)]

use crate::agent::tools::ToolCall;
use crate::ui::state::{UIMcpServer, UIState};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Color,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

pub fn draw_plan_overlay(
    frame: &mut Frame,
    area: Rect,
    plan_content: &str,
    theme: &crate::ui::theme::Theme,
) {
    let line_count = plan_content.lines().count() as u16 + 2;
    let overlay_height = line_count.min(area.height.saturating_sub(4)).max(5);
    let overlay_width = (area.width * 60 / 100).max(40);
    let x = area.x + (area.width.saturating_sub(overlay_width)) / 2;
    let y = area.y + (area.height.saturating_sub(overlay_height)) / 2;
    let overlay_area = Rect::new(x, y, overlay_width, overlay_height);

    frame.render_widget(Clear, overlay_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for py in overlay_area.top()..overlay_area.bottom() {
        for px in overlay_area.left()..overlay_area.right() {
            buf.get_mut(px, py).set_char(' ').set_style(bg);
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Plan (Ctrl+P) ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(overlay_area);
    frame.render_widget(block, overlay_area);
    frame.render_widget(
        Paragraph::new(plan_content)
            .style(theme.text())
            .wrap(Wrap { trim: false }),
        inner,
    );
}
