use crate::app_core::state::input_pane::HistoryRenderMessage;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

const MESSAGE_LEFT_PAD: &str = " ";
const MESSAGE_LEFT_PAD_WIDTH: usize = 1;

struct HistoryLayoutEntry<'a> {
    message: &'a HistoryRenderMessage,
    top_line: usize,
    block_line_count: usize,
    content_line_count: usize,
    has_spacer: bool,
}

fn history_body_width(inner_width: u16) -> usize {
    inner_width
        .saturating_sub(MESSAGE_LEFT_PAD_WIDTH as u16)
        .max(1) as usize
}

fn build_history_layout<'a>(
    messages: &'a [HistoryRenderMessage],
    inner_width: u16,
) -> Vec<HistoryLayoutEntry<'a>> {
    let body_width = history_body_width(inner_width);
    let mut top_line = 0usize;

    messages
        .iter()
        .enumerate()
        .map(|(idx, message)| {
            let content_line_count = if message.content.is_empty() {
                0
            } else {
                crate::app_core::markdown::rendered_line_count(&message.content, body_width)
            };
            let block_line_count = 1 + content_line_count;
            let has_spacer = idx + 1 < messages.len();
            let entry = HistoryLayoutEntry {
                message,
                top_line,
                block_line_count,
                content_line_count,
                has_spacer,
            };
            top_line += block_line_count + usize::from(has_spacer);
            entry
        })
        .collect()
}

fn total_visual_lines(entries: &[HistoryLayoutEntry<'_>]) -> usize {
    entries
        .last()
        .map(|entry| entry.top_line + entry.block_line_count + usize::from(entry.has_spacer))
        .unwrap_or(0)
}

fn role_style(message: &HistoryRenderMessage, theme: &crate::ui::theme::Theme) -> Style {
    if message.is_user {
        theme.keyword().add_modifier(Modifier::BOLD)
    } else {
        theme.header().add_modifier(Modifier::BOLD)
    }
}

fn shift_channel(channel: u8, delta: i16) -> u8 {
    (i16::from(channel) + delta).clamp(0, 255) as u8
}

fn derived_message_bg(theme: &crate::ui::theme::Theme, is_user: bool) -> Color {
    match theme.get_bg() {
        Color::Rgb(r, g, b) => {
            let brightness = u16::from(r) + u16::from(g) + u16::from(b);
            let delta = if is_user { 24 } else { 12 };
            let shift = if brightness < 384 { delta } else { -delta };
            Color::Rgb(
                shift_channel(r, shift),
                shift_channel(g, shift),
                shift_channel(b, shift),
            )
        }
        Color::Black | Color::Reset => {
            if is_user {
                Color::Indexed(237)
            } else {
                Color::Indexed(235)
            }
        }
        Color::DarkGray => {
            if is_user {
                Color::Indexed(241)
            } else {
                Color::Indexed(239)
            }
        }
        Color::Blue => {
            if is_user {
                Color::Rgb(30, 30, 200)
            } else {
                Color::Rgb(12, 12, 184)
            }
        }
        Color::Indexed(idx @ 232..=255) => {
            let step = if is_user { 4 } else { 2 };
            let adjusted = if idx <= 243 {
                idx.saturating_add(step)
            } else {
                idx.saturating_sub(step)
            };
            Color::Indexed(adjusted)
        }
        _ => {
            if is_user {
                Color::Indexed(237)
            } else {
                Color::Indexed(235)
            }
        }
    }
}

fn message_bg(message: &HistoryRenderMessage, theme: &crate::ui::theme::Theme) -> Option<Color> {
    Some(if message.is_user {
        theme
            .user_msg_bg()
            .unwrap_or_else(|| derived_message_bg(theme, true))
    } else {
        theme
            .assistant_msg_bg()
            .unwrap_or_else(|| derived_message_bg(theme, false))
    })
}

fn render_message_text(
    message: &HistoryRenderMessage,
    body_width: usize,
    theme: &crate::ui::theme::Theme,
) -> Text<'static> {
    let mut lines = vec![Line::from(vec![
        Span::raw(MESSAGE_LEFT_PAD),
        Span::styled(format!("{}:", message.label), role_style(message, theme)),
    ])];

    if !message.content.is_empty() {
        let rendered = crate::app_core::markdown::render_markdown_with_selection(
            &message.content,
            &[],
            0,
            None,
            false,
            body_width,
            &[],
            theme,
        );

        for line in rendered.lines {
            let mut spans = Vec::with_capacity(line.spans.len() + 1);
            spans.push(Span::raw(MESSAGE_LEFT_PAD));
            spans.extend(line.spans);
            let mut prefixed = Line::from(spans);
            prefixed.style = line.style;
            lines.push(prefixed);
        }
    }

    Text::from(lines)
}

fn header_len(message: &HistoryRenderMessage) -> usize {
    message.label.chars().count() + 1
}

fn content_raw_start(message: &HistoryRenderMessage) -> usize {
    message.raw_start + header_len(message) + 1
}

fn fill_rect(frame: &mut Frame, rect: Rect, bg: Option<Color>) {
    let Some(bg) = bg else {
        return;
    };

    let style = Style::default().bg(bg);
    let buf = frame.buffer_mut();
    for y in rect.top()..rect.bottom() {
        for x in rect.left()..rect.right() {
            buf.get_mut(x, y).set_style(style).set_char(' ');
        }
    }
}

pub fn get_history_visual_pos(
    messages: &[HistoryRenderMessage],
    raw_pos: usize,
    inner_width: usize,
) -> (usize, usize) {
    if messages.is_empty() {
        return (0, 0);
    }

    let inner_width = inner_width.max(1) as u16;
    let body_width = history_body_width(inner_width);
    let layout = build_history_layout(messages, inner_width);

    for (idx, entry) in layout.iter().enumerate() {
        let header_end = entry.message.raw_start + header_len(entry.message);
        let content_start = content_raw_start(entry.message);

        if raw_pos < header_end {
            let col = raw_pos.saturating_sub(entry.message.raw_start);
            return (entry.top_line, col + MESSAGE_LEFT_PAD_WIDTH);
        }

        if raw_pos < entry.message.raw_end {
            if entry.content_line_count == 0 || raw_pos < content_start {
                return (
                    entry.top_line + usize::from(entry.content_line_count > 0),
                    MESSAGE_LEFT_PAD_WIDTH,
                );
            }

            let (line, col) = crate::app_core::markdown::get_visual_pos(
                &entry.message.content,
                raw_pos.saturating_sub(content_start),
                body_width,
            );
            return (entry.top_line + 1 + line, col + MESSAGE_LEFT_PAD_WIDTH);
        }

        if idx + 1 < layout.len() && raw_pos < layout[idx + 1].message.raw_start {
            return (
                entry.top_line + entry.block_line_count,
                MESSAGE_LEFT_PAD_WIDTH,
            );
        }
    }

    let last = layout.last().expect("non-empty layout");
    if last.content_line_count == 0 {
        (
            last.top_line,
            header_len(last.message) + MESSAGE_LEFT_PAD_WIDTH,
        )
    } else {
        let (line, col) = crate::app_core::markdown::get_visual_pos(
            &last.message.content,
            last.message.content.chars().count(),
            body_width,
        );
        (last.top_line + 1 + line, col + MESSAGE_LEFT_PAD_WIDTH)
    }
}

pub fn get_history_raw_pos_from_visual(
    messages: &[HistoryRenderMessage],
    visual_line: usize,
    visual_col: usize,
    inner_width: usize,
) -> usize {
    if messages.is_empty() {
        return 0;
    }

    let inner_width = inner_width.max(1) as u16;
    let body_width = history_body_width(inner_width);
    let layout = build_history_layout(messages, inner_width);
    let local_col = visual_col.saturating_sub(MESSAGE_LEFT_PAD_WIDTH);

    for entry in &layout {
        if visual_line == entry.top_line {
            return entry.message.raw_start + local_col.min(header_len(entry.message));
        }

        let content_start = content_raw_start(entry.message);
        let content_end = entry.top_line + 1 + entry.content_line_count;
        if entry.content_line_count > 0 && visual_line < content_end {
            let raw_local = crate::app_core::markdown::get_raw_pos_from_visual(
                &entry.message.content,
                visual_line - entry.top_line - 1,
                local_col,
                body_width,
            );
            return content_start + raw_local.min(entry.message.content.chars().count());
        }

        if entry.has_spacer && visual_line == entry.top_line + entry.block_line_count {
            return entry.message.raw_end;
        }
    }

    layout
        .last()
        .map(|entry| entry.message.raw_end)
        .unwrap_or(0)
}

pub fn draw_history(
    frame: &mut Frame,
    area: Rect,
    messages: &[HistoryRenderMessage],
    auto_scroll: bool,
    scroll: u16,
    cursor: usize,
    _selection: Option<(usize, usize)>,
    _history_char_count: usize,
    focus: &str,
    theme: &crate::ui::theme::Theme,
) {
    let title = if !auto_scroll {
        " Chat [↑ paused — End to resume] "
    } else {
        " Chat "
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(if focus == "Chat" {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let layout = build_history_layout(messages, inner.width);
    let max_scroll = (total_visual_lines(&layout) as u16).saturating_sub(inner.height);

    let mut chat_scroll = scroll;
    if auto_scroll {
        chat_scroll = max_scroll;
    } else {
        let (v_line, _) = get_history_visual_pos(messages, cursor, inner.width as usize);
        if (v_line as u16) < chat_scroll {
            chat_scroll = v_line as u16;
        } else if (v_line as u16) >= chat_scroll + inner.height {
            chat_scroll = (v_line as u16).saturating_sub(inner.height - 1);
        }
        if chat_scroll > max_scroll {
            chat_scroll = max_scroll;
        }
    }

    let visible_top = chat_scroll as usize;
    let visible_bottom = visible_top + inner.height as usize;
    let body_width = history_body_width(inner.width);

    for entry in &layout {
        let block_bottom = entry.top_line + entry.block_line_count;
        if entry.top_line >= visible_bottom || block_bottom <= visible_top {
            continue;
        }

        let visible_start = visible_top.saturating_sub(entry.top_line);
        let visible_end = visible_bottom
            .min(block_bottom)
            .saturating_sub(entry.top_line);
        let visible_height = visible_end.saturating_sub(visible_start);
        if visible_height == 0 {
            continue;
        }

        let draw_y = inner.y + entry.top_line.saturating_sub(visible_top) as u16;
        let draw_area = Rect::new(inner.x, draw_y, inner.width, visible_height as u16);
        fill_rect(frame, draw_area, message_bg(entry.message, theme));
        frame.render_widget(
            Paragraph::new(render_message_text(entry.message, body_width, theme))
                .scroll((visible_start as u16, 0)),
            draw_area,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_message(label: &str, content: &str, raw_start: usize) -> HistoryRenderMessage {
        let transcript_block = format!("{}:\n{}", label, content);
        let raw_end = raw_start + transcript_block.chars().count();
        HistoryRenderMessage {
            is_user: label == "USER",
            label: label.to_string(),
            content: content.to_string(),
            transcript_block,
            raw_start,
            raw_end,
        }
    }

    #[test]
    fn history_visual_mapping_offsets_into_padded_block() {
        let messages = vec![make_message("USER", "hello", 0)];
        assert_eq!(get_history_visual_pos(&messages, 0, 40), (0, 1));

        let content_start = "USER:\n".chars().count();
        assert_eq!(get_history_visual_pos(&messages, content_start, 40), (1, 1));
        assert_eq!(
            get_history_raw_pos_from_visual(&messages, 1, 1, 40),
            content_start
        );
    }

    #[test]
    fn history_visual_mapping_round_trips_spacer_rows() {
        let first = make_message("USER", "alpha", 0);
        let second = make_message("OMEN", "beta", first.raw_end + 2);
        let messages = vec![first.clone(), second];

        let spacer_line = 1 + crate::app_core::markdown::rendered_line_count(&first.content, 39);
        assert_eq!(
            get_history_visual_pos(&messages, first.raw_end, 40),
            (spacer_line, 1)
        );
        assert_eq!(
            get_history_raw_pos_from_visual(&messages, spacer_line, 1, 40),
            first.raw_end
        );
    }

    #[test]
    fn chat_uses_distinct_fallback_backgrounds_when_theme_omits_them() {
        let mut theme = crate::ui::theme::Theme::corporate_amber();
        theme.user_msg_bg.clear();
        theme.assistant_msg_bg.clear();

        let user = make_message("USER", "hello", 0);
        let omen = make_message("OMEN", "reply", 0);

        let user_bg = message_bg(&user, &theme);
        let omen_bg = message_bg(&omen, &theme);

        assert!(user_bg.is_some());
        assert!(omen_bg.is_some());
        assert_ne!(user_bg, omen_bg);
    }
}
