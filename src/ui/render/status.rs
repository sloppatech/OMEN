use ratatui::{
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use std::time::Instant;

pub fn draw_status_bar(frame: &mut Frame, area: Rect, theme: &crate::ui::theme::Theme) {
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(theme.border_active());
    frame.render_widget(block, area);
}

pub(super) fn format_elapsed(d: std::time::Duration) -> String {
    if d.as_secs() < 60 {
        format!(" ({}s)", d.as_secs())
    } else {
        format!(" ({}m)", d.as_secs() / 60)
    }
}

pub struct StatusBarState<'a> {
    pub connected: bool,
    pub model_loaded: bool,
    pub loaded_model_id: Option<&'a str>,
    pub model_name: &'a str,
    pub host: &'a str,
    pub port: u16,
    pub show_host: bool,
    pub reasoning_mode: bool,
    pub focus: &'a str,
    pub context_tokens_used: usize,
    pub context_max: usize,
    pub context_safety_margin: usize,
    pub qdrant_healthy: Option<bool>,
    pub plan_total: usize,
    pub plan_done: usize,
    pub plan_in_progress: usize,
    pub generating: bool,
    pub generating_since: Option<Instant>,
    pub tool_name: Option<&'a str>,
    pub tool_elapsed_ms: Option<u64>,
    pub last_toks_per_sec: Option<f32>,
    pub llm_phase: Option<&'a str>,
    pub verifier_status: &'a crate::app_core::verifier_sidecar::VerifierSidecarStatus,
    pub verifier_checking: bool,
}

pub fn draw_status(
    frame: &mut Frame,
    area: Rect,
    state: &StatusBarState,
    theme: &crate::ui::theme::Theme,
) {
    let effectively_connected = state.connected || state.loaded_model_id.is_some();
    let (label, color) = if effectively_connected {
        if state.model_loaded {
            ("● ONLINE", theme.get_online_color())
        } else if state.loaded_model_id.is_some() {
            ("◑ OTHER MODEL", theme.get_online_color())
        } else {
            ("◑ NO MODEL", theme.get_online_color())
        }
    } else {
        ("○ OFFLINE", theme.get_offline_color())
    };

    let loaded_display = state.loaded_model_id.unwrap_or("None");
    let model_display = if state.model_loaded {
        loaded_display.to_string()
    } else if state.loaded_model_id.is_some() {
        format!("{} (want: {})", loaded_display, state.model_name)
    } else {
        state.model_name.to_string()
    };

    let mut status_line = vec![
        Span::raw(" MODEL: "),
        Span::raw(&model_display),
        Span::raw(" | "),
        Span::styled(label, Style::default().fg(color)),
        Span::raw(" | "),
    ];

    if let Some(phase) = state.llm_phase {
        if !phase.trim().is_empty() {
            status_line.push(Span::raw(format!("PHASE: {} | ", phase)));
        }
    }

    if state.show_host {
        status_line.push(Span::raw(format!("HOST: {}:{} | ", state.host, state.port)));
    }
    if state.reasoning_mode {
        status_line.push(Span::raw("REASONING [ON] | "));
    }
    status_line.push(Span::raw(format!("FOCUS: {} ", state.focus)));
    let budget = state
        .context_max
        .saturating_sub(state.context_safety_margin);
    let pct = if budget > 0 {
        state.context_tokens_used * 100 / budget
    } else {
        0
    };
    let ctx_color = if pct >= 95 {
        Some(Color::Red)
    } else if pct >= 80 {
        Some(Color::Yellow)
    } else {
        None
    };
    let ctx_text = format!(
        "| CTX: {}/{} ({}%) ",
        state.context_tokens_used, budget, pct
    );
    if let Some(c) = ctx_color {
        status_line.push(Span::styled(ctx_text, Style::default().fg(c)));
    } else {
        status_line.push(Span::raw(ctx_text));
    }
    if let Some(ok) = state.qdrant_healthy {
        let (label, color) = if ok {
            ("Qdrant:OK", Color::Green)
        } else {
            ("Qdrant:ERR", Color::Red)
        };
        status_line.push(Span::raw("| "));
        status_line.push(Span::styled(label, Style::default().fg(color)));
        status_line.push(Span::raw(" "));
    }

    if state.plan_total > 0 {
        let step_display = if state.plan_in_progress > 0 {
            state.plan_done + 1
        } else {
            state.plan_done
        };
        status_line.push(Span::styled(
            format!("| Plan: {}/{} ", step_display, state.plan_total),
            Style::default().fg(theme.get_online_color()),
        ));
    }

    if state.generating {
        if let Some(tool_name) = state.tool_name {
            let elapsed = state
                .tool_elapsed_ms
                .map(|ms| format_elapsed(std::time::Duration::from_millis(ms)))
                .unwrap_or_default();
            status_line.push(Span::raw(format!("| [{}]{} ", tool_name, elapsed)));
        } else {
            const FAN_FRAMES: [&str; 4] = ["☢|", "☢/", "☢─", "☢\\"];
            let frame = (state
                .generating_since
                .map(|s| s.elapsed().as_millis() / 180 % 4)
                .unwrap_or(0)) as usize;
            status_line.push(Span::raw(format!("| {} ", FAN_FRAMES[frame])));
        }
    } else if let Some(tps) = state.last_toks_per_sec {
        status_line.push(Span::styled(
            format!("| {:.1} tok/s ", tps),
            Style::default().fg(theme.get_online_color()),
        ));
    }

    {
        use crate::app_core::verifier_sidecar::VerifierSidecarStatus;
        match state.verifier_status {
            VerifierSidecarStatus::NotConfigured => {}
            VerifierSidecarStatus::Starting => {
                status_line.push(Span::styled(
                    "| VFY: ◑ starting ".to_string(),
                    Style::default().fg(Color::Yellow),
                ));
            }
            VerifierSidecarStatus::Online { model } => {
                if state.verifier_checking {
                    const SPIN: [&str; 4] = ["◐", "◓", "◑", "◒"];
                    let frame = (state
                        .generating_since
                        .map(|s| s.elapsed().as_millis() / 200 % 4)
                        .unwrap_or(0)) as usize;
                    status_line.push(Span::styled(
                        format!("| VFY: {} checking ", SPIN[frame]),
                        Style::default().fg(Color::Yellow),
                    ));
                } else {
                    status_line.push(Span::styled(
                        format!("| VFY: ● {} ", model),
                        Style::default().fg(Color::Green),
                    ));
                }
            }
            VerifierSidecarStatus::Offline { .. } => {
                status_line.push(Span::styled(
                    "| VFY: ○ offline ".to_string(),
                    Style::default().fg(Color::Red),
                ));
            }
        }
    }

    frame.render_widget(
        Paragraph::new(Line::from(status_line)).style(theme.statusbar()),
        area,
    );
}
