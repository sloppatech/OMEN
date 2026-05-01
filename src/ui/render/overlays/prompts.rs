#![allow(unused_imports)]

use crate::agent::tools::ToolCall;
use crate::app_core::state::tool_pane::{ToolInspectState, ToolInvokeState};
use crate::ui::state::{UIMcpServer, UIState};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::Color,
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};
use unicode_width::UnicodeWidthStr;

pub fn draw_unload_prompt(
    frame: &mut Frame,
    area: Rect,
    current_model_id: &str,
    new_model_id: &str,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Model Switch Confirmation ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let prompt_area = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 3,
        area.width / 2,
        8,
    );
    let inner = block.inner(prompt_area);

    frame.render_widget(Clear, prompt_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in prompt_area.top()..prompt_area.bottom() {
        for x in prompt_area.left()..prompt_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(block, prompt_area);

    let layout = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(inner);

    let content = format!(
        "Currently loaded model: {}\n\nContinue and load '{}' instead?",
        current_model_id, new_model_id
    );
    frame.render_widget(
        Paragraph::new(content)
            .style(theme.dropdown_bg())
            .wrap(Wrap { trim: true }),
        layout[0],
    );

    let buttons_layout = Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(layout[1]);

    let labels = ["Yes, Unload", "No, Cancel"];
    for (i, label) in labels.iter().enumerate() {
        let style = if i == selected_index {
            theme.dropdown_item_selected()
        } else {
            theme.dropdown_item()
        };
        let p = Paragraph::new(*label)
            .block(Block::default().borders(Borders::ALL).border_style(style))
            .alignment(ratatui::layout::Alignment::Center)
            .style(style);
        frame.render_widget(p, buttons_layout[i]);
    }
}
pub fn draw_startup_prompt(
    frame: &mut Frame,
    area: Rect,
    model_id: &str,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Startup: Load Model? ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let prompt_area = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 3,
        area.width / 2,
        7,
    );
    let inner = block.inner(prompt_area);

    frame.render_widget(Clear, prompt_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in prompt_area.top()..prompt_area.bottom() {
        for x in prompt_area.left()..prompt_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(block, prompt_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(inner);

    let content = format!(
        "No model is currently loaded. Load '{}' to begin?",
        model_id
    );
    frame.render_widget(
        Paragraph::new(content)
            .style(theme.dropdown_bg())
            .wrap(Wrap { trim: true }),
        layout[0],
    );

    let buttons_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(layout[1]);

    let labels = ["Load", "Cancel"];
    for (i, label) in labels.iter().enumerate() {
        let style = if i == selected_index {
            theme.dropdown_item_selected()
        } else {
            theme.dropdown_item()
        };
        let p = Paragraph::new(*label)
            .block(Block::default().borders(Borders::ALL).border_style(style))
            .alignment(ratatui::layout::Alignment::Center)
            .style(style);
        frame.render_widget(p, buttons_layout[i]);
    }
}
pub fn draw_tool_prompt(
    frame: &mut Frame,
    area: Rect,
    call: &ToolCall,
    selected_index: usize,
    theme: &crate::ui::theme::Theme,
) {
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Tool Confirmation ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let prompt_area = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 4,
        area.width / 2,
        10.min(area.height / 2),
    );
    let inner = block.inner(prompt_area);

    frame.render_widget(Clear, prompt_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in prompt_area.top()..prompt_area.bottom() {
        for x in prompt_area.left()..prompt_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(block, prompt_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(inner);

    let content = format!("Tool: {}\nArgs: {}", call.name, call.arguments);
    frame.render_widget(
        Paragraph::new(content)
            .style(theme.dropdown_bg())
            .wrap(Wrap { trim: true }),
        layout[0],
    );

    let buttons_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(33),
            Constraint::Percentage(33),
            Constraint::Percentage(33),
        ])
        .split(layout[1]);

    let labels = ["Allow Once", "Allow Session", "Deny"];
    for (i, label) in labels.iter().enumerate() {
        let style = if i == selected_index {
            theme.dropdown_item_selected()
        } else {
            theme.dropdown_item()
        };
        let p = Paragraph::new(*label)
            .block(Block::default().borders(Borders::ALL).border_style(style))
            .alignment(ratatui::layout::Alignment::Center)
            .style(style);
        frame.render_widget(p, buttons_layout[i]);
    }
}

/// Overlay for manually invoking a tool without LLM involvement.
pub fn draw_tool_invoke_overlay(
    frame: &mut Frame,
    area: Rect,
    state: &ToolInvokeState,
    theme: &crate::ui::theme::Theme,
) {
    let hint = state.tool_def.params_hint();
    let title = format!(" Run: {} ", state.tool_def.name);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());

    let ow = (area.width * 3 / 4)
        .max(40)
        .min(area.width.saturating_sub(4));
    let oh = 14u16.min(area.height.saturating_sub(4));
    let ox = area.x + (area.width.saturating_sub(ow)) / 2;
    let oy = area.y + (area.height.saturating_sub(oh)) / 2;
    let overlay_area = Rect::new(ox, oy, ow, oh);
    let inner = block.inner(overlay_area);

    frame.render_widget(Clear, overlay_area);
    let bg = theme.dropdown_bg();
    for y in overlay_area.top()..overlay_area.bottom() {
        for x in overlay_area.left()..overlay_area.right() {
            frame.buffer_mut().get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(block, overlay_area);

    let footer_height = 3u16;
    let error_height = if state.error.is_some() { 1u16 } else { 0u16 };
    let desc_height = if hint.is_empty() { 3u16 } else { 4u16 };
    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(desc_height),
            Constraint::Min(0),
            Constraint::Length(error_height),
            Constraint::Length(footer_height),
        ])
        .split(inner);

    let desc_text = if hint.is_empty() {
        state.tool_def.description.clone()
    } else {
        format!("{}\nParams: {}", state.tool_def.description, hint)
    };
    frame.render_widget(
        Paragraph::new(desc_text)
            .style(theme.text())
            .wrap(Wrap { trim: true }),
        layout[0],
    );

    if state.fields.is_empty() {
        let empty_block = Block::default()
            .borders(Borders::ALL)
            .title(" Parameters ")
            .border_style(theme.border_active());
        let empty_inner = empty_block.inner(layout[1]);
        frame.render_widget(empty_block, layout[1]);
        frame.render_widget(
            Paragraph::new("This tool takes no parameters.\nPress Enter to execute.")
                .style(theme.text())
                .wrap(Wrap { trim: true }),
            empty_inner,
        );
    } else {
        let fields_block = Block::default()
            .borders(Borders::ALL)
            .title(" Parameters ")
            .border_style(theme.border_active());
        let fields_inner = fields_block.inner(layout[1]);
        frame.render_widget(fields_block, layout[1]);

        if fields_inner.width > 0 && fields_inner.height > 0 {
            let rows_per_field = 3usize;
            let visible_fields = ((fields_inner.height as usize) / rows_per_field).max(1);
            let start = if state.active_field >= visible_fields {
                state.active_field + 1 - visible_fields
            } else {
                0
            };

            for (visible_idx, (_field_idx, field)) in state
                .fields
                .iter()
                .enumerate()
                .skip(start)
                .take(visible_fields)
                .enumerate()
            {
                let y = fields_inner.y + (visible_idx as u16 * rows_per_field as u16);
                if y >= fields_inner.bottom() {
                    break;
                }

                let field_idx = start + visible_idx;
                let active = field_idx == state.active_field;
                let title = if field.required {
                    format!(" {} [{}] * ", field.name, field.type_hint)
                } else {
                    format!(" {} [{}] ", field.name, field.type_hint)
                };
                let field_area = Rect::new(fields_inner.x, y, fields_inner.width, 3);
                let field_block = Block::default()
                    .borders(Borders::ALL)
                    .title(title)
                    .border_style(if active {
                        theme.border_active()
                    } else {
                        theme.border_inactive()
                    });
                let field_inner = field_block.inner(field_area);
                frame.render_widget(field_block, field_area);

                if !field.description.is_empty() && field_inner.height > 1 {
                    frame.render_widget(
                        Paragraph::new(field.description.as_str())
                            .style(theme.text())
                            .wrap(Wrap { trim: true }),
                        Rect::new(field_inner.x, field_inner.y, field_inner.width, 1),
                    );
                }

                if field_inner.height > 0 {
                    let input_y = field_inner.y + field_inner.height.saturating_sub(1);
                    frame.render_widget(
                        Paragraph::new(field.buffer.as_str()).style(if active {
                            theme.menu_label_active()
                        } else {
                            theme.text()
                        }),
                        Rect::new(field_inner.x, input_y, field_inner.width, 1),
                    );

                    if active && field_inner.width > 0 {
                        let cursor_x = field_inner.x
                            + (field.cursor as u16).min(field_inner.width.saturating_sub(1));
                        frame.set_cursor(cursor_x, input_y);
                    }
                }
            }
        }
    }

    if let Some(ref err) = state.error {
        frame.render_widget(
            Paragraph::new(err.as_str()).style(theme.text().fg(Color::Red)),
            layout[2],
        );
    }

    let btn_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(layout[3]);
    for (i, label) in ["Execute", "Cancel"].iter().enumerate() {
        frame.render_widget(
            Paragraph::new(*label)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .border_style(theme.border_active()),
                )
                .alignment(ratatui::layout::Alignment::Center)
                .style(if i == 0 {
                    theme.menu_label_active()
                } else {
                    theme.text()
                }),
            btn_layout[i],
        );
    }
}

/// Overlay showing full args/status of a selected tool log entry.
pub fn draw_tool_inspect_overlay(
    frame: &mut Frame,
    area: Rect,
    state: &ToolInspectState,
    theme: &crate::ui::theme::Theme,
) {
    let title = format!(" {} — {} ", state.name, state.status);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());

    let ow = (area.width * 3 / 4)
        .max(40)
        .min(area.width.saturating_sub(4));
    let oh = 12u16.min(area.height.saturating_sub(4));
    let ox = area.x + (area.width.saturating_sub(ow)) / 2;
    let oy = area.y + (area.height.saturating_sub(oh)) / 2;
    let overlay_area = Rect::new(ox, oy, ow, oh);
    let inner = block.inner(overlay_area);

    frame.render_widget(Clear, overlay_area);
    let bg = theme.dropdown_bg();
    for y in overlay_area.top()..overlay_area.bottom() {
        for x in overlay_area.left()..overlay_area.right() {
            frame.buffer_mut().get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(block, overlay_area);

    let elapsed_str = state
        .elapsed_ms
        .map(|ms| {
            use super::super::status::format_elapsed;
            format!(
                "\nelapsed: {}",
                format_elapsed(std::time::Duration::from_millis(ms))
            )
        })
        .unwrap_or_default();

    let content = format!("Args:\n{}{}\n\n(Esc to close)", state.args, elapsed_str);
    frame.render_widget(
        Paragraph::new(content)
            .style(theme.text())
            .wrap(Wrap { trim: true }),
        inner,
    );
}
