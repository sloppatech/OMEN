use crate::app::{App, Focus};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

mod input_pane;

impl App {
    pub async fn handle_key(&mut self, key: KeyEvent) {
        super::key_router::handle_key(self, key).await;
    }

    /// Handle a bracketed paste event. Routes to the input pane when it has focus.
    pub async fn handle_paste(&mut self, text: &str) {
        use crate::app::Focus;
        if matches!(self.focus, Focus::Input) {
            self.handle_paste_input(text).await;
        }
    }

    pub(super) fn next_pane(&mut self) {
        // Column-wise (Tree) -> (Chat/Input) -> (Artifact/Debug)
        match self.focus {
            Focus::Tree => self.set_focus(self.last_center_focus),
            Focus::Artifact | Focus::Debug => { /* clamp: rightmost */ }
            _ => {
                // Center column
                if self.pane_layout.show_artifacts {
                    self.set_focus(self.last_right_focus);
                } else {
                    // clamp: no right column
                }
            }
        }
    }

    pub(super) fn prev_pane(&mut self) {
        // Column-wise (Tree) <- (Chat/Input) <- (Artifact/Debug)
        match self.focus {
            Focus::Artifact | Focus::Debug => self.set_focus(self.last_center_focus),
            Focus::Tree => { /* clamp: leftmost */ }
            _ => {
                // Center column
                if self.pane_layout.show_tree {
                    self.set_focus(Focus::Tree);
                } else {
                    // clamp: no left column
                }
            }
        }
    }

    pub(super) fn pane_up(&mut self) {
        match self.focus {
            Focus::Input => self.set_focus(Focus::Chat),
            Focus::Debug => self.set_focus(Focus::Artifact),
            Focus::ToolPane => self.set_focus(Focus::Tree),
            _ => {}
        }
    }

    pub(super) fn pane_down(&mut self) {
        match self.focus {
            Focus::Chat => self.set_focus(Focus::Input),
            Focus::Artifact if self.pane_layout.show_debug => self.set_focus(Focus::Debug),
            Focus::Tree if self.pane_layout.show_tree => {
                self.set_focus(Focus::ToolPane);
                self.refresh_tool_pane_browse_list();
            }
            _ => {}
        }
    }

    pub(super) fn copy_focused_content(&mut self) {
        let content = match self.focus {
            Focus::Chat => {
                self.input_pane
                    .ensure_history_cache(&self.ui_state.chat_history);
                let h = self.input_pane.get_history_text();
                if let Some((s, e)) = self.input_pane.chat_selection {
                    let (s, e) = if s < e { (s, e) } else { (e, s) };
                    h.chars().skip(s).take(e - s).collect()
                } else {
                    h
                }
            }
            Focus::Artifact => {
                if let Some(art) = &self.artifact_state.active {
                    art.buffer.selected_text().unwrap_or_else(|| art.content())
                } else {
                    String::new()
                }
            }
            Focus::Tree => self
                .pane_layout
                .tree
                .nodes
                .iter()
                .map(|n| n.path.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        if !content.is_empty() {
            if let Some(ref mut cb) = self.clipboard {
                let _ = cb.set_text(content);
            }
        }
    }

    pub(super) fn handle_chat_history_input(&mut self, key: KeyEvent) {
        self.input_pane
            .ensure_history_cache(&self.ui_state.chat_history);
        let content = self.input_pane.get_history_text();
        let char_count = content.chars().count();
        match key.code {
            KeyCode::Up | KeyCode::PageUp => {
                self.input_pane.chat_auto_scroll = false;
            }
            KeyCode::End => {
                self.input_pane.chat_auto_scroll = true;
            }
            _ => {}
        }
        let messages = self.input_pane.history_render_messages();
        let old_cursor = self.input_pane.chat_cursor;
        let mut cursor = self.input_pane.chat_cursor;
        match key.code {
            KeyCode::Left => {
                if cursor > 0 {
                    cursor -= 1;
                }
            }
            KeyCode::Right => {
                if cursor < char_count {
                    cursor += 1;
                }
            }
            KeyCode::Up => {
                let (l, c) = crate::ui::render::get_history_visual_pos(
                    messages,
                    cursor,
                    self.pane_renderer.last_history_width as usize,
                );
                if l > 0 {
                    cursor = crate::ui::render::get_history_raw_pos_from_visual(
                        messages,
                        l - 1,
                        c,
                        self.pane_renderer.last_history_width as usize,
                    );
                }
            }
            KeyCode::Down => {
                let (l, c) = crate::ui::render::get_history_visual_pos(
                    messages,
                    cursor,
                    self.pane_renderer.last_history_width as usize,
                );
                cursor = crate::ui::render::get_history_raw_pos_from_visual(
                    messages,
                    l + 1,
                    c,
                    self.pane_renderer.last_history_width as usize,
                );
            }
            KeyCode::PageUp => {
                let (l, c) = crate::ui::render::get_history_visual_pos(
                    messages,
                    cursor,
                    self.pane_renderer.last_history_width as usize,
                );
                let target = l.saturating_sub(self.pane_renderer.last_history_height as usize);
                cursor = crate::ui::render::get_history_raw_pos_from_visual(
                    messages,
                    target,
                    c,
                    self.pane_renderer.last_history_width as usize,
                );
            }
            KeyCode::PageDown => {
                let (l, c) = crate::ui::render::get_history_visual_pos(
                    messages,
                    cursor,
                    self.pane_renderer.last_history_width as usize,
                );
                let target = l + self.pane_renderer.last_history_height as usize;
                cursor = crate::ui::render::get_history_raw_pos_from_visual(
                    messages,
                    target,
                    c,
                    self.pane_renderer.last_history_width as usize,
                );
            }
            _ => {}
        }
        let ns = if key.modifiers.contains(KeyModifiers::SHIFT) {
            if let Some((start, _)) = self.input_pane.chat_selection {
                Some((start, cursor))
            } else {
                Some((old_cursor, cursor))
            }
        } else {
            None
        };
        let nc = cursor;
        self.input_pane.chat_cursor = nc;
        self.input_pane.chat_selection = ns;
    }

    /// Handle a paste event from the terminal (requires bracketed paste mode).
    pub(super) fn handle_security_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => {
                if self.security_cursor > 0 {
                    self.security_cursor -= 1;
                }
            }
            KeyCode::Down => {
                if self.security_cursor
                    < self
                        .config
                        .security
                        .allowed_commands
                        .len()
                        .saturating_sub(1)
                {
                    self.security_cursor += 1;
                }
            }
            KeyCode::Char('d') => {
                if self.security_cursor < self.config.security.allowed_commands.len() {
                    self.config
                        .security
                        .allowed_commands
                        .remove(self.security_cursor);
                    self.security_cursor = self.security_cursor.min(
                        self.config
                            .security
                            .allowed_commands
                            .len()
                            .saturating_sub(1),
                    );
                    self.save_config();
                }
            }
            KeyCode::Char('a') => {
                // In a real app we'd open a prompt. For now, just add a placeholder or prompt input.
                // This is a minimal implementation.
                self.config
                    .security
                    .allowed_commands
                    .push("new_command".to_string());
                self.save_config();
            }
            KeyCode::Esc => {
                self.ui_set_focus(Focus::Input);
            }
            _ => {}
        }
    }

    pub(super) fn handle_sessions_input(&mut self, _key: KeyEvent) {}

    pub(super) fn handle_artifact_input(&mut self, key: KeyEvent) {
        use crate::editor_core::ActionContext;

        let Some(art) = self.artifact_state.active.as_mut() else {
            return;
        };
        let ctx = ActionContext {
            wrap_width: self.artifact_state.last_width as usize,
            page_height: self.artifact_state.last_height as usize,
        };

        if let Some(action) = crate::app_core::input::handle_artifact_key(key, &ctx) {
            art.buffer.perform_action(action, ctx);
        }
    }

    pub(super) fn handle_tree_input(&mut self, key: KeyEvent) {
        super::tree_input::handle_tree_input(self, key);
    }

    pub(super) fn handle_raw_output_input(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up => {
                self.debug_state.scroll_up(1);
            }
            KeyCode::Down => {
                self.debug_state.scroll_down(1);
            }
            KeyCode::PageUp => {
                self.debug_state.scroll_up(10);
            }
            KeyCode::PageDown => {
                self.debug_state.scroll_down(10);
            }
            KeyCode::Home => {
                self.debug_state.disable_autoscroll();
                self.debug_state.scroll = 0;
            }
            KeyCode::End => {
                self.debug_state.enable_autoscroll();
            }
            _ => {}
        }
    }
}
