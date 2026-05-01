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

pub fn draw_security_settings(
    frame: &mut Frame,
    area: Rect,
    security: &crate::config::SecurityConfig,
    unsafe_selfmod_enabled: bool,
    cursor: usize,
    theme: &crate::ui::theme::Theme,
    edit_mode: bool,
    edit_buffer: &str,
) {
    let popup_area = Rect::new(
        area.x + area.width / 6,
        area.y + area.height / 6,
        area.width * 2 / 3,
        area.height * 2 / 3,
    );

    frame.render_widget(Clear, popup_area);
    {
        let buf = frame.buffer_mut();
        let bg = theme.dropdown_bg();
        for y in popup_area.top()..popup_area.bottom() {
            for x in popup_area.left()..popup_area.right() {
                buf.get_mut(x, y).set_char(' ').set_style(bg);
            }
        }
    }
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Security Settings (ESC to Close) ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);
    let mut items = vec![
        format!(
            "[{}] Require confirmation",
            if security.require_confirmation { "X" } else { " " }
        ),
        format!(
            "[{}] Restrict to CWD",
            if security.restrict_to_cwd { "X" } else { " " }
        ),
        format!(
            "[{}] Allow unsafe self-mod direct edits (session)",
            if unsafe_selfmod_enabled { "X" } else { " " }
        ),
        "Note: selfmod_apply strategy=git_worktree requires a clean repo (git status --porcelain empty).".to_string(),
        "Tip: failed worktrees live under .omen/selfmod-worktrees/<plan_id> (use selfmod_cleanup).".to_string(),
        "--- Allowed Commands ---".to_string(),
    ];
    let offset = items.len();
    for cmd in &security.allowed_commands {
        items.push(format!("  • {}", cmd));
    }
    let add_button_idx = offset + security.allowed_commands.len();
    items.push("[+] Add Command".to_string());

    let list_items: Vec<ListItem> = items
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let is_selected = i == cursor;
            let style = if is_selected {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };
            let text = if is_selected {
                if i >= offset && i < add_button_idx {
                    format!(" > {}", s.trim_start())
                } else if i == add_button_idx {
                    format!(" > {}", s)
                } else {
                    s.clone()
                }
            } else {
                s.clone()
            };
            ListItem::new(text).style(style)
        })
        .collect();

    frame.render_widget(List::new(list_items), inner);

    if edit_mode {
        let edit_y = inner.y
            + inner
                .height
                .saturating_sub(3)
                .max(offset as u16 + 2.min(inner.height.saturating_sub(offset as u16 + 3)));
        let edit_width = inner.width.saturating_sub(4).min(40);
        let edit_x = inner.x + 2;
        let edit_area = Rect::new(edit_x, edit_y, edit_width, 1);
        let buf = frame.buffer_mut();
        let input_bg = theme.dropdown_bg();
        for x in edit_area.x..edit_area.right() {
            buf.get_mut(x, edit_y).set_char(' ').set_style(input_bg);
        }
        let edit_text = format!("> {}▌", edit_buffer);
        let display_text: String = edit_text.chars().take(edit_width as usize).collect();
        for (i, c) in display_text.chars().enumerate() {
            buf.get_mut(edit_area.x + i as u16, edit_y)
                .set_char(c)
                .set_style(theme.dropdown_item_selected());
        }
    }
}
