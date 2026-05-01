use super::App;
use crate::app_core::input::OverlayAction;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn handle_help_overlay(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_help {
        return false;
    }

    match crate::app_core::input::handle_help_overlay_input(key) {
        OverlayAction::Close => {
            app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Help, false);
        }
        OverlayAction::ScrollUp => {
            let next = app.pane_layout.help_scroll.saturating_sub(1);
            app.ui_set_help_scroll(next);
        }
        OverlayAction::ScrollDown => {
            let next = app.pane_layout.help_scroll.saturating_add(1);
            app.ui_set_help_scroll(next);
        }
        OverlayAction::ScrollPageUp => {
            let next = app.pane_layout.help_scroll.saturating_sub(10);
            app.ui_set_help_scroll(next);
        }
        OverlayAction::ScrollPageDown => {
            let next = app.pane_layout.help_scroll.saturating_add(10);
            app.ui_set_help_scroll(next);
        }
        _ => {}
    }

    true
}

pub(super) fn handle_plan_overlay_dismiss(app: &mut App, key: KeyEvent) -> bool {
    if !app.pane_layout.show_plan {
        return false;
    }
    if matches!(key.code, KeyCode::Esc)
        || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('p'))
    {
        app.ui_set_pane_visible(crate::app_core::state::ui_chrome::PaneId::Plan, false);
        return true;
    }
    false
}
