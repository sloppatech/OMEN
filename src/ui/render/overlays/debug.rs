use ratatui::{
    layout::Rect,
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

pub fn draw_debug(
    frame: &mut Frame,
    area: Rect,
    debug_output: &str,
    debug_scroll: u16,
    debug_autoscroll: bool,
    focus: &str,
    log_level: &str,
    theme: &crate::ui::theme::Theme,
) {
    let title = if debug_autoscroll {
        " Debug (Auto) "
    } else {
        " Debug "
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(if focus == "Debug" {
            theme.border_active()
        } else {
            theme.border_inactive()
        });
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let w = inner.width.max(1) as usize;
    let est_lines = debug_output
        .lines()
        .map(|l| (l.len() / w) + 1)
        .sum::<usize>() as u16;
    let max_scroll = est_lines.saturating_sub(inner.height);
    let mut scroll = debug_scroll;
    if debug_autoscroll {
        scroll = max_scroll;
    }
    if scroll > max_scroll {
        scroll = max_scroll;
    }

    let level_rank = |lvl: &str| match lvl {
        "error" => 0u8,
        "warn" => 1,
        "info" => 2,
        _ => 3,
    };
    let min_rank = level_rank(log_level);

    let filtered: String = debug_output
        .lines()
        .filter(|line| {
            if line.starts_with("[ERROR]") {
                level_rank("error") <= min_rank
            } else if line.starts_with("[WARN]") {
                level_rank("warn") <= min_rank
            } else if line.starts_with("[INFO]") {
                level_rank("info") <= min_rank
            } else if line.starts_with("[DEBUG]") {
                level_rank("debug") <= min_rank
            } else {
                true
            }
        })
        .collect::<Vec<_>>()
        .join("\n");

    let text = if filtered.is_empty() && debug_output.is_empty() {
        "No debug data...".to_string()
    } else if filtered.is_empty() {
        format!("(all entries filtered by log_level={})", log_level)
    } else {
        filtered
    };
    frame.render_widget(
        Paragraph::new(text)
            .style(theme.text())
            .wrap(Wrap { trim: false })
            .scroll((scroll, 0)),
        inner,
    );
}
