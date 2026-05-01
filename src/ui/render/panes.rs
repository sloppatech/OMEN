use crate::app_core::state::tool_pane::ToolPaneState;
use crate::ui::state::UIToolCallEntry;
use ratatui::{
    layout::{Alignment, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

use super::status::format_elapsed;
use super::text::{get_input_visual_pos, wrap_input_lines};

pub fn draw_terminal(frame: &mut Frame, area: Rect, focus: &str, theme: &crate::ui::theme::Theme) {
    let border_style = if focus == "Terminal" {
        theme.border_active()
    } else {
        theme.border_inactive()
    };
    let term_p = Paragraph::new("Terminal placeholder")
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Terminal ")
                .border_style(border_style),
        )
        .style(theme.text());
    frame.render_widget(term_p, area);
}

pub fn draw_host_input(
    frame: &mut Frame,
    area: Rect,
    host_input_buffer: &str,
    theme: &crate::ui::theme::Theme,
) {
    let input_area = Rect::new(
        area.x + area.width / 4,
        area.y + area.height / 3,
        area.width / 2,
        3,
    );
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Configure Host (HOST:PORT) ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());

    frame.render_widget(Clear, input_area);
    let buf = frame.buffer_mut();
    let bg = theme.dropdown_bg();
    for y in input_area.top()..input_area.bottom() {
        for x in input_area.left()..input_area.right() {
            buf.get_mut(x, y).set_char(' ').set_style(bg);
        }
    }
    frame.render_widget(
        Paragraph::new(host_input_buffer)
            .block(block)
            .style(theme.dropdown_bg()),
        input_area,
    );
    frame.set_cursor(
        input_area.x + 1 + UnicodeWidthStr::width(host_input_buffer) as u16,
        input_area.y + 1,
    );
}

pub fn draw_tool_pane(
    frame: &mut Frame,
    area: Rect,
    executing_tool_name: Option<&str>,
    executing_tool_elapsed_ms: Option<u64>,
    tool_call_log: &[UIToolCallEntry],
    pane: &ToolPaneState,
    focused: bool,
    theme: &crate::ui::theme::Theme,
) {
    let border_style = if focused {
        theme.border_active()
    } else {
        theme.border_inactive()
    };
    let tab_labels = ["Log", "Browse"];
    let tab_line = tab_labels
        .iter()
        .enumerate()
        .map(|(i, label)| {
            if i == pane.tab {
                Span::styled(
                    format!("[{}]", label),
                    theme.menu_label_active().add_modifier(Modifier::BOLD),
                )
            } else {
                Span::styled(format!(" {} ", label), theme.text())
            }
        })
        .collect::<Vec<_>>();

    let block = Block::default()
        .borders(Borders::ALL)
        .title(Line::from(tab_line))
        .border_style(border_style);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height == 0 {
        return;
    }

    match pane.tab {
        0 => draw_tool_log_tab(
            frame,
            inner,
            executing_tool_name,
            executing_tool_elapsed_ms,
            tool_call_log,
            pane,
            focused,
            theme,
        ),
        1 => draw_tool_browse_tab(frame, inner, pane, focused, theme),
        _ => {}
    }
}

fn draw_tool_log_tab(
    frame: &mut Frame,
    inner: Rect,
    executing_tool_name: Option<&str>,
    executing_tool_elapsed_ms: Option<u64>,
    tool_call_log: &[UIToolCallEntry],
    pane: &ToolPaneState,
    focused: bool,
    theme: &crate::ui::theme::Theme,
) {
    let mut lines: Vec<Line> = Vec::new();

    if let Some(name) = executing_tool_name {
        let elapsed = executing_tool_elapsed_ms
            .map(|ms| format_elapsed(std::time::Duration::from_millis(ms)))
            .unwrap_or_default();
        lines.push(Line::from(vec![
            Span::styled("▶ ", Style::default().fg(theme.get_online_color())),
            Span::styled(format!("{}{}", name, elapsed), theme.text()),
        ]));
    }

    // Log entries in reverse order (newest first), with cursor highlight
    let entries: Vec<&UIToolCallEntry> = tool_call_log.iter().rev().collect();
    for (idx, entry) in entries.iter().enumerate() {
        if lines.len() as u16 >= inner.height {
            break;
        }
        let (icon, icon_style) = if entry.status == "done" {
            ("✓ ", Style::default().fg(Color::Green))
        } else if entry.status == "running" {
            ("⧗ ", Style::default().fg(Color::Yellow))
        } else {
            ("✗ ", Style::default().fg(Color::Red))
        };
        let elapsed = entry
            .elapsed_ms
            .map(|ms| format_elapsed(std::time::Duration::from_millis(ms)))
            .unwrap_or_default();
        let is_selected = focused && idx == pane.log_cursor;
        let text_style = if is_selected {
            theme.dropdown_item_selected()
        } else {
            theme.text()
        };
        lines.push(Line::from(vec![
            Span::styled(icon, icon_style),
            Span::styled(format!("{}{}", entry.name, elapsed), text_style),
        ]));
    }

    // If a log entry is selected and has args, show them below the list
    let detail_rows = if focused && !entries.is_empty() {
        if let Some(entry) = entries.get(pane.log_cursor) {
            if entry.args.is_some() {
                2u16
            } else {
                0
            }
        } else {
            0
        }
    } else {
        0
    };
    let _ = detail_rows; // used below

    for (i, line) in lines
        .into_iter()
        .take(inner.height.saturating_sub(detail_rows) as usize)
        .enumerate()
    {
        frame.render_widget(
            Paragraph::new(line),
            Rect::new(inner.x, inner.y + i as u16, inner.width, 1),
        );
    }

    // Show args of selected entry at bottom of pane
    if detail_rows > 0 {
        if let Some(entry) = entries.get(pane.log_cursor) {
            if let Some(ref args) = entry.args {
                let y = inner.y + inner.height.saturating_sub(detail_rows);
                frame.render_widget(
                    Paragraph::new(format!("args: {}", args))
                        .style(theme.text())
                        .wrap(Wrap { trim: true }),
                    Rect::new(inner.x, y, inner.width, detail_rows),
                );
            }
        }
    }
}

fn draw_tool_browse_tab(
    frame: &mut Frame,
    inner: Rect,
    pane: &ToolPaneState,
    focused: bool,
    theme: &crate::ui::theme::Theme,
) {
    if pane.tools.is_empty() {
        frame.render_widget(
            Paragraph::new("No tools available.\nNavigate here to refresh.")
                .style(theme.text())
                .wrap(Wrap { trim: true }),
            inner,
        );
        return;
    }

    let visible_rows = inner.height as usize;
    let start = if visible_rows == 0 {
        0
    } else if pane.browse_cursor >= visible_rows {
        pane.browse_cursor + 1 - visible_rows
    } else {
        0
    };

    let items: Vec<ListItem> = pane
        .tools
        .iter()
        .enumerate()
        .skip(start)
        .take(visible_rows)
        .map(|(i, t)| {
            let hint = t.params_hint();
            let label = if hint.is_empty() {
                t.name.clone()
            } else {
                format!("{}  ({})", t.name, hint)
            };
            let style = if focused && i == pane.browse_cursor {
                theme.dropdown_item_selected()
            } else {
                theme.text()
            };
            ListItem::new(label).style(style)
        })
        .collect();

    frame.render_widget(List::new(items).style(theme.text()), inner);
}

pub fn draw_input(
    frame: &mut Frame,
    area: Rect,
    input_buffer: &str,
    input_cursor: usize,
    focus: &str,
    generating: bool,
    theme: &crate::ui::theme::Theme,
) {
    let inner_width = area.width.saturating_sub(2) as usize;
    let inner_height = area.height.saturating_sub(2);

    // Pre-wrap the buffer so cursor calculation and display are in perfect agreement.
    // We build a Text from the wrapped lines and render without Paragraph::wrap so
    // ratatui doesn't do any additional reflow that could shift character positions.
    let wrapped_lines = if inner_width > 0 {
        wrap_input_lines(input_buffer, inner_width)
    } else {
        vec![input_buffer.to_string()]
    };

    let (scroll_offset, cursor_y, cursor_x) = if inner_width > 0 && inner_height > 0 {
        let (v_line, v_col) = get_input_visual_pos(input_buffer, input_cursor, inner_width);
        let v_line = v_line as u16;
        let scroll = v_line.saturating_sub(inner_height - 1);
        let cur_y = v_line - scroll;
        let cur_x = (v_col as u16).min(inner_width as u16 - 1);
        (scroll, cur_y, cur_x)
    } else {
        (0, 0, 0)
    };

    let text: Text = Text::from(
        wrapped_lines
            .into_iter()
            .map(|l| Line::from(l))
            .collect::<Vec<_>>(),
    );

    let input_p = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Input — Shift+Enter: newline · Enter: send ")
                .border_style(if focus == "Input" {
                    theme.border_active()
                } else {
                    theme.border_inactive()
                }),
        )
        .style(theme.text())
        .scroll((scroll_offset, 0));

    frame.render_widget(input_p, area);

    if focus == "Input" && !generating && inner_width > 0 {
        frame.set_cursor(area.x + 1 + cursor_x, area.y + 1 + cursor_y);
    }
}

pub struct ArtifactDrawState<'a> {
    pub artifact: Option<&'a mut crate::ui::artifact::Artifact>,
    pub focused: bool,
    pub doc_progress: Option<&'a crate::app_core::state::archon::DocProgressState>,
    pub doc_summary: Option<&'a crate::app_core::state::archon::DocSummaryState>,
}

pub fn draw_artifact(
    frame: &mut Frame,
    area: Rect,
    state: &mut ArtifactDrawState,
    theme: &crate::ui::theme::Theme,
) {
    let lang_tag = if let Some(art) = &state.artifact {
        format!(": {} ({})", art.title, art.language)
    } else {
        String::new()
    };
    let title = format!(" Artifact / Code{} ", lang_tag);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(if state.focused {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if let Some(art) = state.artifact.as_mut() {
        let w = inner.width as usize;
        let h = inner.height as usize;
        art.buffer.ensure_cursor_visible(w, h);

        let lines = art.buffer.visible_lines(h, w);
        let bg = theme.get_bg();
        let fg = theme.get_fg();
        let text_style = theme.text();

        let rendered: Vec<ratatui::text::Line> = lines
            .iter()
            .map(|vl| {
                let graphemes: Vec<&str> = vl.text.graphemes(true).collect();
                let sel = vl.selection.unwrap_or((usize::MAX, usize::MAX));
                let mut spans: Vec<Span> = Vec::new();
                for (i, g) in graphemes.iter().enumerate() {
                    let selected = i >= sel.0 && i < sel.1;
                    let secondary = vl.secondary_cursor_columns.contains(&i);
                    let style = if state.focused {
                        match (selected, secondary) {
                            (true, true) => Style::default().fg(fg).bg(fg),
                            (true, false) => Style::default().fg(bg).bg(fg),
                            (false, true) => Style::default().fg(bg).bg(fg),
                            (false, false) => text_style,
                        }
                    } else {
                        text_style
                    };
                    spans.push(Span::styled((*g).to_string(), style));
                }
                if state.focused && vl.secondary_cursor_columns.contains(&graphemes.len()) {
                    spans.push(Span::styled(
                        " ".to_string(),
                        Style::default().fg(bg).bg(fg),
                    ));
                }
                if spans.is_empty() {
                    spans.push(Span::styled(String::new(), text_style));
                }
                Line::from(spans)
            })
            .collect();

        frame.render_widget(Paragraph::new(rendered), inner);

        if state.focused && inner.width > 0 && inner.height > 0 {
            let (crow, ccol) = art.buffer.cursor_visual_position(w);
            let cx = inner.x + ccol as u16;
            let cy = inner.y + crow.saturating_sub(art.buffer.scroll_y) as u16;
            if cx < inner.x + inner.width && cy < inner.y + inner.height {
                frame.set_cursor(cx, cy);
            }
        }
    } else if let Some(dp) = state.doc_progress {
        let progress_text = if dp.status == "running" {
            format!(
                "Documenting Codebase\n\
                 ════════════════════\n\
                 Files: {} scanned\n\
                 Symbols: {} / {} documented\n\
                 Current: {}\n\
                 Symbol: {}\n\
                 Elapsed: {:.1}s",
                dp.total_files,
                dp.completed_symbols,
                dp.total_symbols,
                if dp.current_file.is_empty() {
                    "Starting..."
                } else {
                    &dp.current_file
                },
                if dp.current_symbol.is_empty() {
                    "—"
                } else {
                    &dp.current_symbol
                },
                dp.elapsed_ms as f64 / 1000.0
            )
        } else {
            format!(
                "Documentation Complete\n\
                 ════════════════════\n\
                 {}",
                dp.status
            )
        };
        let p = Paragraph::new(progress_text)
            .style(theme.text())
            .wrap(Wrap { trim: false });
        frame.render_widget(p, inner);
    } else {
        let placeholder = if let Some(ds) = state.doc_summary {
            let pct = if ds.total_symbols > 0 {
                ds.documented * 100 / ds.total_symbols
            } else {
                0
            };
            format!(
                "No artifact — files edited via tools will appear here\n\nDocumented: {} / {} symbols ({}%)",
                ds.documented, ds.total_symbols, pct
            )
        } else {
            "No artifact — files edited via tools will appear here".to_string()
        };
        let p = Paragraph::new(placeholder)
            .style(theme.text())
            .alignment(Alignment::Center);
        frame.render_widget(p, inner);
    }
}
