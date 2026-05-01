use super::{App, Focus};
use crate::app_core::commands::AgentCommand;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) async fn handle_tool_pane(app: &mut App, key: KeyEvent) -> bool {
    // Invoke overlay: per-field parameter editing.
    if app.tool_pane_state.invoke.is_some() {
        match key.code {
            KeyCode::Esc => {
                app.tool_pane_state.invoke = None;
            }
            KeyCode::Tab => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if !inv.fields.is_empty() {
                    inv.active_field = (inv.active_field + 1) % inv.fields.len();
                }
            }
            KeyCode::BackTab => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if !inv.fields.is_empty() {
                    let n = inv.fields.len();
                    inv.active_field = (inv.active_field + n - 1) % n;
                }
            }
            KeyCode::Up => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if inv.active_field > 0 {
                    inv.active_field -= 1;
                }
            }
            KeyCode::Down => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if !inv.fields.is_empty() && inv.active_field + 1 < inv.fields.len() {
                    inv.active_field += 1;
                }
            }
            KeyCode::Enter => {
                let inv = app.tool_pane_state.invoke.as_ref().unwrap();
                let name = inv.tool_def.name.clone();
                let mut map = serde_json::Map::new();
                for field in &inv.fields {
                    let val = field.buffer.trim();
                    if val.is_empty() {
                        continue;
                    }
                    let json_val: serde_json::Value = serde_json::from_str(val)
                        .unwrap_or_else(|_| serde_json::Value::String(val.to_string()));
                    map.insert(field.name.clone(), json_val);
                }
                let args = serde_json::Value::Object(map);
                app.tool_pane_state.invoke = None;
                let tool_call = crate::agent::tools::ToolCall {
                    name,
                    arguments: args,
                    id: "manual".to_string(),
                };
                let _ = app
                    .dispatch_command(AgentCommand::ExecuteTool { tool_call })
                    .await;
            }
            KeyCode::Backspace => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if let Some(field) = inv.fields.get_mut(inv.active_field) {
                    if field.cursor > 0 {
                        field.buffer.remove(field.cursor - 1);
                        field.cursor -= 1;
                    }
                }
                inv.error = None;
            }
            KeyCode::Left => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if let Some(field) = inv.fields.get_mut(inv.active_field) {
                    if field.cursor > 0 {
                        field.cursor -= 1;
                    }
                }
            }
            KeyCode::Right => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if let Some(field) = inv.fields.get_mut(inv.active_field) {
                    if field.cursor < field.buffer.len() {
                        field.cursor += 1;
                    }
                }
            }
            KeyCode::Char(c) => {
                let inv = app.tool_pane_state.invoke.as_mut().unwrap();
                if let Some(field) = inv.fields.get_mut(inv.active_field) {
                    field.buffer.insert(field.cursor, c);
                    field.cursor += 1;
                }
                inv.error = None;
            }
            _ => {}
        }
        return true;
    }

    if app.tool_pane_state.inspect.is_some() {
        if matches!(key.code, KeyCode::Esc | KeyCode::Enter | KeyCode::Char('q')) {
            app.tool_pane_state.inspect = None;
        }
        return true;
    }

    if app.focus != Focus::ToolPane {
        return false;
    }

    if key.modifiers.contains(KeyModifiers::CONTROL) {
        return false;
    }

    match key.code {
        KeyCode::Esc => {
            app.set_focus(Focus::Tree);
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.tool_pane_state.tab = 1 - app.tool_pane_state.tab;
            if app.tool_pane_state.tab == 1 {
                app.refresh_tool_pane_browse_list();
            }
        }
        KeyCode::Left => {
            if app.tool_pane_state.tab > 0 {
                app.tool_pane_state.tab -= 1;
            }
        }
        KeyCode::Right => {
            if app.tool_pane_state.tab < 1 {
                app.tool_pane_state.tab += 1;
                app.refresh_tool_pane_browse_list();
            }
        }
        KeyCode::Up => {
            if app.tool_pane_state.tab == 0 {
                if app.tool_pane_state.log_cursor > 0 {
                    app.tool_pane_state.log_cursor -= 1;
                }
            } else if app.tool_pane_state.browse_cursor > 0 {
                app.tool_pane_state.browse_cursor -= 1;
            }
        }
        KeyCode::Down => {
            if app.tool_pane_state.tab == 0 {
                let max = app.ui_state.tool_call_log.len().saturating_sub(1);
                if app.tool_pane_state.log_cursor < max {
                    app.tool_pane_state.log_cursor += 1;
                }
            } else {
                let max = app.tool_pane_state.tools.len().saturating_sub(1);
                if app.tool_pane_state.browse_cursor < max {
                    app.tool_pane_state.browse_cursor += 1;
                }
            }
        }
        KeyCode::Enter => {
            if app.tool_pane_state.tab == 0 {
                let log = app.ui_state.tool_call_log.clone();
                let entries: Vec<_> = log.iter().rev().collect();
                if let Some(entry) = entries.get(app.tool_pane_state.log_cursor) {
                    app.tool_pane_state.inspect =
                        Some(crate::app_core::state::tool_pane::ToolInspectState {
                            name: entry.name.clone(),
                            args: entry.args.clone().unwrap_or_else(|| "{}".to_string()),
                            status: entry.status.clone(),
                            elapsed_ms: entry.elapsed_ms,
                        });
                }
            } else {
                let idx = app.tool_pane_state.browse_cursor;
                if let Some(tool) = app.tool_pane_state.tools.get(idx).cloned() {
                    let fields = tool.build_param_fields();
                    app.tool_pane_state.invoke =
                        Some(crate::app_core::state::tool_pane::ToolInvokeState {
                            tool_def: tool,
                            fields,
                            active_field: 0,
                            error: None,
                        });
                }
            }
        }
        _ => {}
    }
    true
}
