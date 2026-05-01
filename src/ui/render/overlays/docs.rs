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

pub fn draw_docs_ingest_overlay(
    frame: &mut Frame,
    area: Rect,
    root: &str,
    krate: &str,
    scope: &str,
    embed: bool,
    embed_enabled: bool,
    qdrant_healthy: Option<bool>,
    status: Option<&str>,
    active_field: &str, // "root" | "crate"
    running: bool,
    files_done: usize,
    files_total: usize,
    current_file: &str,
    frame_count: u64,
    theme: &crate::ui::theme::Theme,
) {
    let has_extra = running || status.map(|s| !s.trim().is_empty()).unwrap_or(false);
    let base_height: u16 = 10;
    let extra_height: u16 = if has_extra { 5 } else { 0 };
    let overlay_height = (base_height + extra_height)
        .min(area.height.saturating_sub(4))
        .max(base_height);
    let overlay_width = (area.width.saturating_mul(75) / 100).max(64);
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

    let title = if running {
        " Docs Ingest  RUNNING "
    } else {
        " Docs Ingest (HTML) "
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(overlay_area);
    frame.render_widget(block, overlay_area);

    let embed_label = if embed { "[X]" } else { "[ ]" };
    let enabled_label = if embed_enabled { "enabled" } else { "disabled" };
    let qdrant = match qdrant_healthy {
        Some(true) => "Qdrant:OK",
        Some(false) => "Qdrant:ERR",
        None => "Qdrant:?",
    };

    let root_style = if active_field == "root" && !running {
        theme.border_active()
    } else {
        theme.text()
    };
    let crate_style = if active_field == "crate" && !running {
        theme.border_active()
    } else {
        theme.text()
    };

    let mut lines: Vec<Line> = Vec::new();
    lines.push(Line::from(vec![
        Span::styled("Root:  ", theme.text()),
        Span::styled(root, root_style),
    ]));
    lines.push(Line::from(vec![
        Span::styled("Crate: ", theme.text()),
        Span::styled(krate, crate_style),
    ]));
    lines.push(Line::from(vec![Span::styled(
        format!(
            "Scope: {}  Embed: {} ({})  {}",
            scope, embed_label, enabled_label, qdrant
        ),
        theme.border_inactive(),
    )]));
    lines.push(Line::from(""));

    if running {
        const SPINNER: &[char] = &['|', '/', '-', '\\'];
        let spin = SPINNER[frame_count as usize % SPINNER.len()];
        let progress_text = if files_total > 0 {
            format!(
                "{} Processing...  {}/{} files",
                spin, files_done, files_total
            )
        } else {
            format!("{} Scanning files...", spin)
        };
        lines.push(Line::from(Span::styled(
            progress_text,
            theme.border_active(),
        )));

        if !current_file.is_empty() {
            let max_len = (inner.width as usize).saturating_sub(12);
            let display_file = if current_file.len() > max_len {
                format!(
                    "...{}",
                    &current_file[current_file.len().saturating_sub(max_len)..]
                )
            } else {
                current_file.to_string()
            };
            lines.push(Line::from(vec![
                Span::styled("  File: ", theme.border_inactive()),
                Span::styled(display_file, theme.text()),
            ]));
        } else {
            lines.push(Line::from(""));
        }

        if files_total > 0 {
            let bar_width = (inner.width as usize).saturating_sub(10).max(10);
            let filled = (files_done * bar_width / files_total).min(bar_width);
            let empty = bar_width - filled;
            let pct = files_done * 100 / files_total;
            let bar: String = format!(
                "  {}{} {}%",
                "\u{2588}".repeat(filled),
                "\u{2591}".repeat(empty),
                pct
            );
            lines.push(Line::from(Span::styled(bar, theme.border_active())));
        } else {
            lines.push(Line::from(""));
        }

        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            "Esc: close  (ingestion continues in background)",
            theme.border_inactive(),
        )));
    } else {
        let status_line = status.unwrap_or("");
        if !status_line.trim().is_empty() {
            let label = if status_line.starts_with("Ingested") {
                "Done: "
            } else if status_line.starts_with("Error") {
                "Error: "
            } else {
                "Status: "
            };
            lines.push(Line::from(vec![
                Span::styled(label, theme.border_inactive()),
                Span::styled(status_line, theme.text()),
            ]));
            lines.push(Line::from(""));
            lines.push(Line::from(""));
            lines.push(Line::from(""));
            lines.push(Line::from(""));
        }
        lines.push(Line::from(Span::styled(
            "Enter:run  Tab:switch  Ctrl+E:embed  Ctrl+G:scope  Ctrl+O:browse  Esc:close",
            theme.border_inactive(),
        )));
    }

    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .style(theme.dropdown_bg())
            .wrap(Wrap { trim: false }),
        inner,
    );

    if !running {
        if active_field == "root" {
            frame.set_cursor(inner.x + 7 + UnicodeWidthStr::width(root) as u16, inner.y);
        } else if active_field == "crate" {
            frame.set_cursor(
                inner.x + 7 + UnicodeWidthStr::width(krate) as u16,
                inner.y + 1,
            );
        }
    }
}
pub fn draw_docs_root_picker_overlay(
    frame: &mut Frame,
    area: Rect,
    cwd: &str,
    options: &[String],
    cursor: usize,
    scroll: u16,
    error: Option<&str>,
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
        .title(" Docs Root Picker (Enter: open/select, Backspace: up, Esc: close) ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    let header_h = if error.is_some() { 3u16 } else { 2u16 };
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(header_h), Constraint::Min(1)])
        .split(inner);

    let mut header_lines: Vec<Line> = Vec::new();
    header_lines.push(Line::from(vec![
        Span::styled("Current: ", theme.border_inactive()),
        Span::styled(cwd, theme.text()),
    ]));
    header_lines.push(Line::from(Span::styled(
        "Use [Use this folder] to select current directory.",
        theme.border_inactive(),
    )));
    if let Some(e) = error {
        header_lines.push(Line::from(vec![
            Span::styled("Error: ", theme.border_inactive()),
            Span::styled(e, theme.text().fg(Color::Red)),
        ]));
    }
    frame.render_widget(
        Paragraph::new(Text::from(header_lines)).style(theme.dropdown_bg()),
        chunks[0],
    );

    let start = scroll as usize;
    let list_items: Vec<ListItem> = options
        .iter()
        .enumerate()
        .skip(start)
        .take(chunks[1].height as usize)
        .map(|(i, s)| {
            let style = if i == cursor {
                theme.dropdown_item_selected()
            } else {
                theme.dropdown_item()
            };
            ListItem::new(s.as_str()).style(style)
        })
        .collect();
    frame.render_widget(
        List::new(list_items).style(theme.dropdown_item()),
        chunks[1],
    );
}
