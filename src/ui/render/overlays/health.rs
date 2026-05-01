use crate::ui::state::UIState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};
pub fn draw_health_overlay(
    frame: &mut Frame,
    area: Rect,
    ui_state: &UIState,
    theme: &crate::ui::theme::Theme,
) {
    let overlay_width = (area.width.saturating_mul(80) / 100)
        .max(60)
        .min(area.width.saturating_sub(2).max(10));
    let overlay_height = (area.height.saturating_mul(75) / 100)
        .max(10)
        .min(area.height.saturating_sub(2).max(8));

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
        .title(" Health / Metrics (Ctrl+K H) ")
        .title_style(theme.menu_label_active())
        .border_style(theme.border_active());
    let inner = block.inner(overlay_area);
    frame.render_widget(block, overlay_area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(inner);

    let tab_names = ["Summary", "Events", "Tools"];
    let active = ui_state.health_tab.min(2);
    let mut tab_spans: Vec<Span> = Vec::new();
    for (i, name) in tab_names.iter().enumerate() {
        if i > 0 {
            tab_spans.push(Span::raw("  "));
        }
        let label = format!("[{}]", name);
        let style = if i == active {
            theme.menu_label_active()
        } else {
            theme.menu_label()
        };
        tab_spans.push(Span::styled(label, style));
    }
    frame.render_widget(
        Paragraph::new(Line::from(tab_spans)).style(theme.text()),
        layout[0],
    );

    let mut lines: Vec<String> = Vec::new();
    match active {
        0 => {
            let connected = if ui_state.connected { "yes" } else { "no" };
            let model = if ui_state.model_name.is_empty() {
                "(none)".to_string()
            } else {
                ui_state.model_name.clone()
            };
            let qdrant = match ui_state.qdrant_healthy {
                None => "n/a".to_string(),
                Some(true) => "healthy".to_string(),
                Some(false) => "unhealthy".to_string(),
            };
            let mcp_count = ui_state.mcp_servers.len();

            let total_tools = ui_state.tool_call_log.len();
            let running = ui_state
                .tool_call_log
                .iter()
                .filter(|e| e.status == "running")
                .count();
            let done = ui_state
                .tool_call_log
                .iter()
                .filter(|e| e.status == "done")
                .count();
            let failed = ui_state
                .health_audit_tail
                .iter()
                .filter(|l| l.entry.contains("Tool failed:"))
                .count();

            lines.push(format!("Connected: {}", connected));
            lines.push(format!("Session: {}", ui_state.session_id));
            lines.push(format!("Model: {}", model));
            lines.push(format!(
                "LLM phase: {}",
                ui_state.llm_phase.as_deref().unwrap_or("n/a")
            ));
            lines.push(format!(
                "Context: {}/{} (margin {})",
                ui_state.context_tokens_used, ui_state.context_max, ui_state.context_safety_margin
            ));
            let budget = ui_state
                .context_max
                .saturating_sub(ui_state.context_safety_margin)
                .max(1);
            let pct = ui_state.context_tokens_used.saturating_mul(100) / budget;
            let status = if pct >= 90 {
                "CRITICAL — context almost full"
            } else if pct >= 75 {
                "WARNING — context getting full"
            } else if pct >= 50 {
                "MODERATE"
            } else {
                "OK"
            };
            lines.push(format!("Context usage: {}% ({})", pct, status));
            if let Some(hash) = ui_state
                .last_scp_hash
                .as_ref()
                .filter(|h| !h.trim().is_empty())
            {
                let rep = ui_state
                    .last_scp_representation
                    .as_deref()
                    .unwrap_or("(unknown)");
                let files = ui_state.last_scp_file_count.unwrap_or(0);
                let supp = ui_state.last_scp_supplement_blocks.unwrap_or(0);
                lines.push(format!(
                    "SCP: {} ({} files, {} supplements, rep {})",
                    hash, files, supp, rep
                ));
            } else {
                lines.push("SCP: (none)".to_string());
            }
            if let Some(id) = ui_state
                .latest_eval_id
                .as_ref()
                .filter(|s| !s.trim().is_empty())
            {
                let run = ui_state
                    .latest_eval_run_id
                    .as_deref()
                    .unwrap_or("(unknown)");
                let verdict = match ui_state.latest_eval_passed {
                    Some(true) => "PASS",
                    Some(false) => "FAIL",
                    None => "n/a",
                };
                let score = ui_state
                    .latest_eval_score
                    .map(|s| format!("{:.3}", s))
                    .unwrap_or_else(|| "n/a".to_string());
                lines.push(format!(
                    "Latest eval: {} {} score={} (run {})",
                    id, verdict, score, run
                ));
                if let Some(status) = ui_state
                    .latest_eval_trend_status
                    .as_ref()
                    .filter(|x| !x.trim().is_empty())
                {
                    let samples = ui_state.latest_eval_sample_count.unwrap_or(0);
                    lines.push(format!("Eval trend: {} (samples {})", status, samples));
                }
                if let Some(s) = ui_state
                    .latest_eval_summary
                    .as_ref()
                    .filter(|x| !x.trim().is_empty())
                {
                    let first = s.lines().next().unwrap_or("").trim();
                    if !first.is_empty() {
                        lines.push(format!("Eval summary: {}", first));
                    }
                }
                if let Some(p) = ui_state
                    .latest_eval_result_path
                    .as_ref()
                    .filter(|x| !x.trim().is_empty())
                {
                    lines.push(format!("Eval result: {}", p));
                }
                if let Some(p) = ui_state
                    .latest_eval_analysis_path
                    .as_ref()
                    .filter(|x| !x.trim().is_empty())
                {
                    lines.push(format!("Eval analysis: {}", p));
                }
                lines.push("Open: O=result A=analysis L=run.log S=stdout E=stderr".to_string());
            } else {
                lines.push("Latest eval: (none)".to_string());
            }
            if let Some(s) = ui_state
                .moa_last_selection
                .as_ref()
                .filter(|x| !x.trim().is_empty())
            {
                lines.push(format!("MoA selfmod_plan: {}", s));
            }
            lines.push(format!("Qdrant: {}", qdrant));
            lines.push(format!("MCP servers: {}", mcp_count));
            lines.push(format!(
                "Tool calls: {} total ({} running, {} done, {} failed in tail)",
                total_tools, running, done, failed
            ));
            if let Some(err) = ui_state
                .error_message
                .as_ref()
                .filter(|e| !e.trim().is_empty())
            {
                lines.push(String::new());
                lines.push(format!("Last error: {}", err));
            }
            if let Some(err) = ui_state
                .health_last_load_error
                .as_ref()
                .filter(|e| !e.trim().is_empty())
            {
                lines.push(String::new());
                lines.push(format!("Audit tail load error: {}", err));
            }
        }
        1 => {
            if ui_state.health_audit_tail.is_empty() {
                lines.push("No audit log entries yet.".to_string());
            } else {
                for l in &ui_state.health_audit_tail {
                    lines.push(format!("{} [{}] {}", l.timestamp, l.category, l.entry));
                }
            }
        }
        _ => {
            if ui_state.tool_call_log.is_empty() {
                lines.push("No tool calls yet.".to_string());
            } else {
                for e in &ui_state.tool_call_log {
                    let elapsed = e
                        .elapsed_ms
                        .map(|ms| format!("{}ms", ms))
                        .unwrap_or_else(|| "-".to_string());
                    lines.push(format!("{} — {} ({})", e.name, e.status, elapsed));
                }
            }
        }
    }

    let start = ui_state.health_scroll as usize;
    let body = lines.into_iter().skip(start).collect::<Vec<_>>().join("\n");
    frame.render_widget(
        Paragraph::new(body)
            .style(theme.text())
            .wrap(Wrap { trim: false }),
        layout[1],
    );

    let footer = "Esc: close  ←/→: tab  r: refresh  ↑/↓/PgUp/PgDn: scroll";
    frame.render_widget(
        Paragraph::new(footer)
            .style(theme.menu_label())
            .alignment(Alignment::Center),
        layout[2],
    );
}
