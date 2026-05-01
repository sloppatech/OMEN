use super::{App, Focus};
use crate::app_core::events::{AppEvent, SystemEvent, UIEvent};
use crate::app_core::input::OverlayAction;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

mod chrome;
mod health;
mod tool_pane;
use chrome::{handle_help_overlay, handle_plan_overlay_dismiss};
use health::handle_health_overlay;
use tool_pane::handle_tool_pane;

pub(super) async fn handle_key(app: &mut App, key: KeyEvent) {
    if handle_help_overlay(app, key) {
        return;
    }

    if handle_health_overlay(app, key).await {
        return;
    }

    if handle_sessions_overlay(app, key).await {
        return;
    }

    if handle_mcp_servers_overlay(app, key) {
        return;
    }

    if handle_pending_model_change(app, key).await {
        return;
    }

    if handle_generation_interrupt(app, key).await {
        return;
    }

    if handle_host_input(app, key).await {
        return;
    }

    if handle_docs_ingest_input(app, key).await {
        return;
    }

    if handle_security_overlay(app, key) {
        return;
    }

    if handle_plan_overlay_dismiss(app, key) {
        return;
    }

    if handle_tool_confirm_overlay(app, key).await {
        return;
    }

    if handle_config_overlay(app, key).await {
        return;
    }

    if handle_tool_pane(app, key).await {
        return;
    }

    if handle_ctrl_k_prefix(app, key.code).await {
        return;
    }

    if handle_ctrl_pane_navigation(app, key) {
        return;
    }

    if handle_artifact_ctrl_shortcuts(app, key) {
        return;
    }

    handle_global_shortcuts_and_focus(app, key).await;
}

async fn handle_sessions_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_sessions {
        return false;
    }

    if app.session_list.delete_confirm {
        match crate::app_core::input::handle_session_delete_confirm_input(key.code) {
            OverlayAction::CursorUp => {
                app.session_list.delete_confirm_sel = 0;
            }
            OverlayAction::CursorDown => {
                app.session_list.delete_confirm_sel = 1;
            }
            OverlayAction::SelectConfirm => {
                if app.session_list.delete_confirm_sel == 0 {
                    app.delete_selected_session().await;
                } else {
                    app.session_list.delete_confirm = false;
                }
            }
            OverlayAction::ConfirmDelete => {
                app.delete_selected_session().await;
            }
            OverlayAction::CancelDelete => {
                app.session_list.delete_confirm = false;
            }
            _ => {}
        }
        return true;
    }

    if app.session_list.delete_mode {
        let marked_count = app.session_list.marked.iter().filter(|&&m| m).count();
        match crate::app_core::input::handle_session_delete_input(key.code, marked_count) {
            OverlayAction::Close => {
                app.session_list.delete_mode = false;
                app.session_list.marked = vec![false; app.session_list.available.len()];
            }
            OverlayAction::CursorUp => {
                if app.session_list.cursor > 0 {
                    app.session_list.cursor -= 1;
                }
            }
            OverlayAction::CursorDown => {
                if app.session_list.cursor < app.session_list.available.len().saturating_sub(1) {
                    app.session_list.cursor += 1;
                }
            }
            OverlayAction::ToggleItem => {
                if let Some(m) = app.session_list.marked.get_mut(app.session_list.cursor) {
                    *m = !*m;
                }
            }
            OverlayAction::MarkAll => {
                app.session_list.marked = vec![true; app.session_list.available.len()];
            }
            OverlayAction::UnmarkAll => {
                app.session_list.marked = vec![false; app.session_list.available.len()];
            }
            OverlayAction::EnterDeleteMode => {
                app.session_list.delete_confirm = true;
                app.session_list.delete_confirm_sel = 1;
            }
            _ => {}
        }
        return true;
    }

    match crate::app_core::input::handle_session_normal_input(key.code) {
        OverlayAction::CloseAndFocusInput => {
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Sessions, false);
            app.ui_set_focus(Focus::Input);
        }
        OverlayAction::CursorUp => {
            if app.session_list.cursor > 0 {
                app.session_list.cursor -= 1;
            }
        }
        OverlayAction::CursorDown => {
            if app.session_list.cursor < app.session_list.available.len().saturating_sub(1) {
                app.session_list.cursor += 1;
            }
        }
        OverlayAction::SelectConfirm => {
            if let Some(id) = app
                .session_list
                .available
                .get(app.session_list.cursor)
                .map(|s| s.id.clone())
            {
                app.load_session(&id).await;
            }
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Sessions, false);
            app.ui_set_focus(Focus::Input);
        }
        OverlayAction::Delete => {
            if !app.session_list.available.is_empty() {
                app.session_list.delete_confirm = true;
                app.session_list.delete_confirm_sel = 1;
            }
        }
        OverlayAction::EnterDeleteMode => {
            app.session_list.delete_mode = true;
            app.session_list.marked = vec![false; app.session_list.available.len()];
        }
        _ => {}
    }

    true
}

fn handle_mcp_servers_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_mcp_servers {
        return false;
    }

    match crate::app_core::input::handle_mcp_servers_input(key.code) {
        OverlayAction::CloseAndFocusInput => {
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::McpServers, false);
            app.ui_set_focus(Focus::Input);
        }
        OverlayAction::CursorUp => {
            let next = app.pane_layout.mcp_cursor.saturating_sub(1);
            app.ui_set_mcp_cursor(next);
        }
        OverlayAction::CursorDown => {
            if app.pane_layout.mcp_cursor < app.ui_state.mcp_servers.len().saturating_sub(1) {
                let next = app.pane_layout.mcp_cursor.saturating_add(1);
                app.ui_set_mcp_cursor(next);
            }
        }
        OverlayAction::Connect => {
            if let Some(srv) = app.ui_state.mcp_servers.get(app.pane_layout.mcp_cursor) {
                let name = srv.name.clone();
                if let Some(ref mcp) = app.mcp_manager {
                    let mcp = mcp.clone();
                    tokio::spawn(async move {
                        let _ = mcp.connect_server(&name).await;
                    });
                }
            }
        }
        OverlayAction::Disconnect => {
            if let Some(srv) = app.ui_state.mcp_servers.get(app.pane_layout.mcp_cursor) {
                let name = srv.name.clone();
                if let Some(ref mcp) = app.mcp_manager {
                    let mcp = mcp.clone();
                    tokio::spawn(async move {
                        mcp.disconnect_server(&name).await;
                    });
                }
            }
        }
        _ => {}
    }

    true
}

async fn handle_pending_model_change(app: &mut App, key: KeyEvent) -> bool {
    let Some(model_id) = app.model_state.pending_change.clone() else {
        return false;
    };

    match crate::app_core::input::handle_model_change_input(key.code, key.modifiers) {
        OverlayAction::CursorUp => {
            app.publish_event(AppEvent::UI(UIEvent::ModelPromptIndexSet(0)));
        }
        OverlayAction::CursorDown => {
            app.publish_event(AppEvent::UI(UIEvent::ModelPromptIndexSet(1)));
        }
        OverlayAction::SelectConfirm => {
            if app.model_state.unload_confirm_index == 0 {
                // execute_model_change handles unload + load + refresh in a background
                // task, so no blocking dispatch is needed here.
                app.execute_model_change(&model_id).await;
                app.publish_event(AppEvent::UI(UIEvent::ModelPromptCleared));
            } else {
                app.publish_event(AppEvent::UI(UIEvent::ModelPromptDeclined));
            }
        }
        OverlayAction::SelectCancel => {
            app.publish_event(AppEvent::UI(UIEvent::ModelPromptDeclined));
        }
        _ => {
            // keep prompt visible
        }
    }

    true
}

async fn handle_generation_interrupt(app: &mut App, key: KeyEvent) -> bool {
    if !app.is_generating() {
        return false;
    }

    if key.code != KeyCode::Char('c') || !key.modifiers.contains(KeyModifiers::CONTROL) {
        return false;
    }

    if app.focus == Focus::Chat {
        return false;
    }

    app.publish_event(AppEvent::UI(UIEvent::CancelGeneration));
    let _ = app
        .archon
        .registry
        .command_bus
        .session_cancel_generation()
        .await;
    app.model_state.stop_generating();
    app.log_msg("info", "System", "Generation interrupted by user.");
    true
}

async fn handle_host_input(app: &mut App, key: KeyEvent) -> bool {
    if app.focus != Focus::HostInput {
        return false;
    }
    app.handle_host_input(key).await;
    true
}

async fn handle_docs_ingest_input(app: &mut App, key: KeyEvent) -> bool {
    if app.focus != Focus::DocsIngest {
        return false;
    }
    app.handle_docs_ingest_input(key).await;
    true
}

fn handle_security_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_security {
        return false;
    }

    if app.ui_state.security_edit_mode {
        match key.code {
            KeyCode::Esc => {
                app.ui_state.security_edit_mode = false;
                app.ui_state.security_edit_buffer.clear();
            }
            KeyCode::Enter => {
                let cmd = app.ui_state.security_edit_buffer.trim().to_string();
                if !cmd.is_empty() {
                    app.config.security.allowed_commands.push(cmd);
                    let _ = app.config.save_to(&app.config_path);
                    app.publish_event(AppEvent::System(SystemEvent::ConfigChanged(
                        app.config.clone(),
                    )));
                }
                app.ui_state.security_edit_mode = false;
                app.ui_state.security_edit_buffer.clear();
            }
            KeyCode::Backspace => {
                app.ui_state.security_edit_buffer.pop();
            }
            KeyCode::Char(c) => {
                app.ui_state.security_edit_buffer.push(c);
            }
            _ => {}
        }
        return true;
    }

    match crate::app_core::input::handle_security_settings_input(key.code) {
        OverlayAction::CloseAndFocusInput => {
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Security, false);
            app.ui_set_focus(Focus::Input);
        }
        OverlayAction::CursorUp => {
            if app.security_cursor > 0 {
                app.security_cursor -= 1;
            }
        }
        OverlayAction::CursorDown => {
            let offset = 4;
            let max_cursor = offset + app.config.security.allowed_commands.len();
            if app.security_cursor < max_cursor {
                app.security_cursor += 1;
            }
        }
        OverlayAction::ToggleItem => {
            match app.security_cursor {
                0 => {
                    app.config.security.require_confirmation =
                        !app.config.security.require_confirmation
                }
                1 => app.config.security.restrict_to_cwd = !app.config.security.restrict_to_cwd,
                2 => {
                    let enabled = !app.ui_state.unsafe_selfmod_enabled;
                    let archon = app.archon.clone();
                    tokio::spawn(async move {
                        let _ = archon
                            .dispatch(crate::app_core::commands::AgentCommand::SetUnsafeSelfMod {
                                enabled,
                            })
                            .await;
                    });
                }
                _ => {}
            }
            if app.security_cursor == 0 || app.security_cursor == 1 {
                let _ = app.config.save_to(&app.config_path);
                app.publish_event(AppEvent::System(SystemEvent::ConfigChanged(
                    app.config.clone(),
                )));
            }
        }
        OverlayAction::DeleteCommand => {
            let offset = 4;
            let cmd_idx = app.security_cursor.saturating_sub(offset);
            if cmd_idx < app.config.security.allowed_commands.len() {
                app.config.security.allowed_commands.remove(cmd_idx);
                let _ = app.config.save_to(&app.config_path);
                app.publish_event(AppEvent::System(SystemEvent::ConfigChanged(
                    app.config.clone(),
                )));
                let max_cursor = offset + app.config.security.allowed_commands.len();
                app.security_cursor = app.security_cursor.min(max_cursor);
            }
        }
        OverlayAction::AddCommand => {
            app.ui_state.security_edit_mode = true;
            app.ui_state.security_edit_buffer.clear();
        }
        _ => {}
    }

    true
}

async fn handle_tool_confirm_overlay(app: &mut App, key: KeyEvent) -> bool {
    let Some(call) = app.tool_state.pending_tool_call.clone() else {
        return false;
    };

    match crate::app_core::input::handle_tool_confirm_input(
        key.code,
        app.tool_state.tool_confirm_index,
    ) {
        OverlayAction::ToolSelectLeft => {
            let next = app.tool_state.tool_confirm_index.saturating_sub(1);
            app.publish_event(AppEvent::UI(UIEvent::ToolPromptIndexSet(next)));
        }
        OverlayAction::ToolSelectRight => {
            let next = (app.tool_state.tool_confirm_index + 1).min(2);
            app.publish_event(AppEvent::UI(UIEvent::ToolPromptIndexSet(next)));
        }
        OverlayAction::ToolConfirm => {
            app.publish_event(AppEvent::Domain(
                crate::app_core::events::DomainEvent::ToolDecisionConfirmed {
                    session_id: app.session_id.clone(),
                    call: call.clone(),
                    allow_session: false,
                },
            ));
        }
        OverlayAction::ToolAllowSession => {
            app.publish_event(AppEvent::Domain(
                crate::app_core::events::DomainEvent::ToolDecisionConfirmed {
                    session_id: app.session_id.clone(),
                    call: call.clone(),
                    allow_session: true,
                },
            ));
        }
        OverlayAction::ToolCancel => {
            app.publish_event(AppEvent::Domain(
                crate::app_core::events::DomainEvent::ToolDecisionDenied {
                    session_id: app.session_id.clone(),
                    call: call.clone(),
                },
            ));
        }
        OverlayAction::ToolConfirmIndex(idx) => match idx {
            0 => {
                app.publish_event(AppEvent::Domain(
                    crate::app_core::events::DomainEvent::ToolDecisionConfirmed {
                        session_id: app.session_id.clone(),
                        call: call.clone(),
                        allow_session: false,
                    },
                ));
            }
            1 => {
                app.publish_event(AppEvent::Domain(
                    crate::app_core::events::DomainEvent::ToolDecisionConfirmed {
                        session_id: app.session_id.clone(),
                        call: call.clone(),
                        allow_session: true,
                    },
                ));
            }
            2 => {
                app.publish_event(AppEvent::Domain(
                    crate::app_core::events::DomainEvent::ToolDecisionDenied {
                        session_id: app.session_id.clone(),
                        call: call.clone(),
                    },
                ));
            }
            _ => {
                // keep prompt visible
            }
        },
        _ => {
            // keep prompt visible
        }
    }

    true
}

async fn handle_config_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_config {
        return false;
    }
    app.handle_config_input(key).await;
    true
}

async fn handle_ctrl_k_prefix(app: &mut App, code: KeyCode) -> bool {
    if !app.ctrl_k_prefix {
        return false;
    }
    app.handle_ctrl_k(code).await;
    app.ctrl_k_prefix = false;
    true
}

fn handle_ctrl_pane_navigation(app: &mut App, key: KeyEvent) -> bool {
    if !key.modifiers.contains(KeyModifiers::CONTROL) {
        return false;
    }

    match key.code {
        KeyCode::Left => {
            app.prev_pane();
            true
        }
        KeyCode::Right => {
            app.next_pane();
            true
        }
        KeyCode::Up => {
            app.pane_up();
            true
        }
        KeyCode::Down => {
            app.pane_down();
            true
        }
        KeyCode::Char('l') => {
            // legacy shortcut; keep behavior
            // (async call handled in global handler below)
            false
        }
        KeyCode::Char('p') => {
            app.ui_toggle_pane(crate::app_core::state::ui_chrome::PaneId::Plan);
            true
        }
        _ => false,
    }
}

fn handle_artifact_ctrl_shortcuts(app: &mut App, key: KeyEvent) -> bool {
    if app.focus != Focus::Artifact || !key.modifiers.contains(KeyModifiers::CONTROL) {
        return false;
    }

    match key.code {
        KeyCode::Char('s') => {
            app.save_artifact();
            true
        }
        KeyCode::Char('k') => {
            // artifact captures Ctrl+K for editor actions
            app.handle_artifact_input(key);
            true
        }
        _ => false,
    }
}

async fn handle_global_shortcuts_and_focus(app: &mut App, key: KeyEvent) -> bool {
    // One legacy chord (`Ctrl+L`) triggers session list; keep it here so it can `await`.
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('l') {
        app.open_sessions_list().await;
        return true;
    }

    match key.code {
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.copy_focused_content();
            true
        }
        KeyCode::Char('k') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.ctrl_k_prefix = true;
            true
        }
        KeyCode::Char('q') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.publish_event(AppEvent::UI(UIEvent::QuitRequested));
            app.should_quit = true;
            true
        }
        KeyCode::Char('t') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            let visible = !app.pane_layout.show_terminal;
            app.config.ui.show_terminal = visible;
            let _ = app.config.save_to(&app.config_path);
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Terminal, visible);
            true
        }
        KeyCode::Char('s') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            app.publish_event(AppEvent::UI(UIEvent::ConfigOpened));
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Security, true);
            app.ui_set_focus(Focus::Security);
            true
        }
        KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            match app.export_debug_log() {
                Ok(path) => app.log_msg(
                    "info",
                    "Export",
                    &format!("Log saved to {}", path.display()),
                ),
                Err(e) => app.log_msg("error", "Export", &format!("Failed to export log: {}", e)),
            }
            true
        }
        KeyCode::Char('o') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            if app.focus == Focus::DocsIngest {
                // Close the overlay if already open
                app.focus = Focus::Input;
                app.ui_set_focus(Focus::Input);
            } else {
                app.open_docs_ingest_overlay();
            }
            true
        }
        KeyCode::Esc => {
            if app.focus == Focus::Menu {
                app.ui_set_focus(Focus::Input);
                app.publish_event(AppEvent::UI(UIEvent::MenuClosed));
            } else {
                app.ui_set_focus(Focus::Menu);
                app.publish_event(AppEvent::UI(UIEvent::MenuOpened));
            }
            true
        }
        _ => match app.focus {
            Focus::Chat => {
                app.handle_chat_history_input(key);
                true
            }
            Focus::Input => {
                app.handle_input_pane_input(key).await;
                true
            }
            Focus::Menu => {
                app.handle_menu_input(key).await;
                true
            }
            Focus::Terminal => false,
            Focus::Artifact => {
                app.handle_artifact_input(key);
                true
            }
            Focus::Debug => {
                app.handle_raw_output_input(key);
                true
            }
            Focus::Tree => {
                app.handle_tree_input(key);
                true
            }
            Focus::Security => {
                app.handle_security_input(key);
                true
            }
            Focus::HostInput => {
                app.handle_host_input(key).await;
                true
            }
            Focus::DocsIngest => {
                app.handle_docs_ingest_input(key).await;
                true
            }
            Focus::Sessions => {
                app.handle_sessions_input(key);
                true
            }
            Focus::McpServers => false,
            Focus::Config => false,
            Focus::ToolPane => false,
        },
    }
}
