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

pub fn draw_sessions(
    frame: &mut Frame,
    area: Rect,
    available_sessions: &[(String, String, String)],
    sessions_marked: &[bool],
    session_cursor: usize,
    session_delete_mode: bool,
    session_delete_confirm: bool,
    session_delete_confirm_sel: usize,
    theme: &crate::ui::theme::Theme,
) {
    let popup_area = Rect::new(
        area.x + area.width / 6,
        area.y + area.height / 6,
        area.width * 2 / 3,
        area.height * 2 / 3,
    );
    frame.render_widget(Clear, popup_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in popup_area.top()..popup_area.bottom() {
        for x in popup_area.left()..popup_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }

    let title = if session_delete_mode {
        " Delete Mode "
    } else {
        " Sessions "
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let footer_height: u16 = if session_delete_confirm { 3 } else { 1 };
    let inner_chunks = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(footer_height)])
        .split(inner);
    let list_area = inner_chunks[0];
    let footer_area = inner_chunks[1];
    let visible_rows = list_area.height as usize;
    let start = if visible_rows == 0 {
        0
    } else if session_cursor >= visible_rows {
        session_cursor + 1 - visible_rows
    } else {
        0
    };

    let list_items: Vec<ListItem> = available_sessions
        .iter()
        .enumerate()
        .skip(start)
        .take(visible_rows)
        .map(|(i, (id, name, model))| {
            let is_selected = i == session_cursor;
            let is_marked = sessions_marked.get(i).copied().unwrap_or(false);
            let style = if is_selected {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };
            let prefix = if session_delete_mode {
                if is_marked {
                    "[x] "
                } else {
                    "[ ] "
                }
            } else {
                ""
            };
            let line = format!("{}{} | {} | {}", prefix, id, model, name);
            ListItem::new(line).style(style)
        })
        .collect();
    frame.render_widget(List::new(list_items), list_area);

    if session_delete_confirm {
        let num_marked = sessions_marked.iter().filter(|&&m| m).count();
        let confirm_msg = if session_delete_mode && num_marked > 0 {
            format!(" Delete {} session(s)?", num_marked)
        } else if let Some((_, name, _)) = available_sessions.get(session_cursor) {
            format!(" Delete \"{}\"?", name)
        } else {
            " Delete this session?".to_string()
        };
        let yes_style = if session_delete_confirm_sel == 0 {
            theme.dropdown_item_selected()
        } else {
            theme.dropdown_item()
        };
        let no_style = if session_delete_confirm_sel == 1 {
            theme.dropdown_item_selected()
        } else {
            theme.dropdown_item()
        };
        let confirm_line = Line::from(vec![
            Span::styled(confirm_msg, theme.text()),
            Span::styled(" [ Yes ] ", yes_style),
            Span::styled(" [ No ] ", no_style),
            Span::styled("  \u{2190}\u{2192}: choose, Enter: confirm", theme.text()),
        ]);
        frame.render_widget(
            Paragraph::new(Text::from(vec![confirm_line])).style(theme.dropdown_bg()),
            footer_area,
        );
    } else {
        let hint = if session_delete_mode {
            " SPACE: mark | a: all | u: none | DEL: delete marked | ESC: exit mode"
        } else {
            " Enter: load | DEL: delete | d: delete mode | ESC: close"
        };
        frame.render_widget(Paragraph::new(hint).style(theme.dropdown_bg()), footer_area);
    }
}
pub fn draw_config_picker(
    frame: &mut Frame,
    area: Rect,
    title: &str,
    options: &[String],
    cursor: usize,
    scroll: u16,
    theme: &crate::ui::theme::Theme,
) {
    let popup_area = Rect::new(
        area.x + area.width / 6,
        area.y + area.height / 6,
        area.width * 2 / 3,
        area.height * 2 / 3,
    );

    frame.render_widget(Clear, popup_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in popup_area.top()..popup_area.bottom() {
        for x in popup_area.left()..popup_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(format!(" {} (Enter to Select, ESC to Close) ", title))
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let start = scroll as usize;
    let list_items: Vec<ListItem> = options
        .iter()
        .enumerate()
        .skip(start)
        .take(inner.height as usize)
        .map(|(i, s)| {
            let style = if i == cursor {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };
            ListItem::new(s.as_str()).style(style)
        })
        .collect();

    frame.render_widget(List::new(list_items).style(theme.dropdown_item()), inner);
}
pub fn draw_mcp_servers(
    frame: &mut Frame,
    area: Rect,
    mcp_servers: &[UIMcpServer],
    cursor: usize,
    theme: &crate::ui::theme::Theme,
) {
    let popup_area = Rect::new(
        area.x + area.width / 6,
        area.y + area.height / 6,
        area.width * 2 / 3,
        area.height * 2 / 3,
    );
    frame.render_widget(Clear, popup_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in popup_area.top()..popup_area.bottom() {
        for x in popup_area.left()..popup_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" MCP Servers ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let inner_chunks = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(1)])
        .split(inner);
    let list_area = inner_chunks[0];
    let hint_area = inner_chunks[1];

    let list_items: Vec<ListItem> = mcp_servers
        .iter()
        .enumerate()
        .map(|(i, srv)| {
            let is_selected = i == cursor;
            let style = if is_selected {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };
            let tool_info = if srv.tools.is_empty() {
                String::new()
            } else {
                format!(" [{}]", srv.tools.join(", "))
            };
            let line = format!("{}: {}{}", srv.name, srv.status, tool_info);
            ListItem::new(line).style(style)
        })
        .collect();
    frame.render_widget(List::new(list_items), list_area);

    let hint = " c: connect | d: disconnect | ESC: close";
    frame.render_widget(Paragraph::new(hint).style(theme.dropdown_bg()), hint_area);
}
