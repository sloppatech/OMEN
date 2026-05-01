use super::{App, Focus};
use crate::ui::artifact::Artifact;
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn handle_tree_input(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Up => app.pane_layout.tree.move_up(),
        KeyCode::Down => app.pane_layout.tree.move_down(),
        KeyCode::Enter => {
            let Some(node) = app.pane_layout.tree.selected_node() else {
                return;
            };

            if node.kind == crate::ui::tree_view::NodeKind::File {
                if let Ok(content) = std::fs::read_to_string(&node.path) {
                    let node_path = node.path.clone();
                    let lang = node_path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("text")
                        .to_string();
                    let mut art = Artifact::new(node.name.clone(), lang, &content);
                    art.path = Some(node_path);
                    app.artifact_state.active = Some(art);
                    app.ui_set_pane_visible(
                        crate::app_core::state::ui_chrome::PaneId::Artifacts,
                        true,
                    );
                    app.ui_set_focus(Focus::Artifact);
                }
            } else {
                app.pane_layout.tree.toggle();
            }
        }
        _ => {}
    }
}
