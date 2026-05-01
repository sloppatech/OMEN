use super::App;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, UIEvent};
use crate::app_core::input::OverlayAction;
use crossterm::event::KeyEvent;

pub(super) async fn handle_health_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_health {
        return false;
    }

    match crate::app_core::input::handle_health_overlay_input(key) {
        OverlayAction::Close => {
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Health, false);
        }
        OverlayAction::ScrollUp => {
            let next = app.pane_layout.health_scroll.saturating_sub(1);
            app.publish_event(AppEvent::UI(UIEvent::SetHealthScroll(next)));
        }
        OverlayAction::ScrollDown => {
            let next = app.pane_layout.health_scroll.saturating_add(1);
            app.publish_event(AppEvent::UI(UIEvent::SetHealthScroll(next)));
        }
        OverlayAction::ScrollPageUp => {
            let next = app.pane_layout.health_scroll.saturating_sub(10);
            app.publish_event(AppEvent::UI(UIEvent::SetHealthScroll(next)));
        }
        OverlayAction::ScrollPageDown => {
            let next = app.pane_layout.health_scroll.saturating_add(10);
            app.publish_event(AppEvent::UI(UIEvent::SetHealthScroll(next)));
        }
        OverlayAction::TabLeft => {
            let next = app.ui_state.health_tab.saturating_sub(1);
            app.publish_event(AppEvent::UI(UIEvent::HealthTabSet(next)));
        }
        OverlayAction::TabRight => {
            let next = (app.ui_state.health_tab + 1).min(2);
            app.publish_event(AppEvent::UI(UIEvent::HealthTabSet(next)));
        }
        OverlayAction::Refresh => {
            let _ = app
                .dispatch_command(AgentCommand::LoadAuditTail { max_lines: 200 })
                .await;
            crate::app::eval_status::mark_dirty(app);
        }
        OverlayAction::OpenLatestEvalResult => {
            open_latest_eval_artifact(app, LatestEvalArtifact::Result);
        }
        OverlayAction::OpenLatestEvalAnalysis => {
            open_latest_eval_artifact(app, LatestEvalArtifact::Analysis);
        }
        OverlayAction::OpenLatestEvalRunLog => {
            open_latest_eval_artifact(app, LatestEvalArtifact::RunLog);
        }
        OverlayAction::OpenLatestEvalStdout => {
            open_latest_eval_artifact(app, LatestEvalArtifact::Stdout);
        }
        OverlayAction::OpenLatestEvalStderr => {
            open_latest_eval_artifact(app, LatestEvalArtifact::Stderr);
        }
        _ => {}
    }

    true
}

enum LatestEvalArtifact {
    Result,
    Analysis,
    RunLog,
    Stdout,
    Stderr,
}

fn open_latest_eval_artifact(app: &mut App, artifact: LatestEvalArtifact) {
    let path = match artifact {
        LatestEvalArtifact::Result => app.ui_state.latest_eval_result_path.clone(),
        LatestEvalArtifact::Analysis => app.ui_state.latest_eval_analysis_path.clone(),
        LatestEvalArtifact::RunLog => sibling_of_latest_result(app, "run.log"),
        LatestEvalArtifact::Stdout => sibling_of_latest_result(app, "stdout.log"),
        LatestEvalArtifact::Stderr => sibling_of_latest_result(app, "stderr.log"),
    }
    .unwrap_or_default();

    if path.trim().is_empty() {
        app.log_msg("warn", "Health", "No latest eval result path available.");
        return;
    }

    let label = match artifact {
        LatestEvalArtifact::Result => "eval result.json",
        LatestEvalArtifact::Analysis => "eval analysis.json",
        LatestEvalArtifact::RunLog => "eval run.log",
        LatestEvalArtifact::Stdout => "eval stdout.log",
        LatestEvalArtifact::Stderr => "eval stderr.log",
    };
    app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Health, false);
    app.open_artifact_file(&path, label);
}

fn sibling_of_latest_result(app: &App, file_name: &str) -> Option<String> {
    let p = app
        .ui_state
        .latest_eval_result_path
        .clone()
        .unwrap_or_default();
    if p.trim().is_empty() {
        return None;
    }
    std::path::Path::new(&p)
        .parent()
        .map(|d| d.join(file_name).to_string_lossy().to_string())
}
