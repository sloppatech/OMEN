use crate::app::App;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, UIEvent};
use crate::llm::Message;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

impl App {
    pub(in crate::app) async fn handle_paste_input(&mut self, text: &str) {
        if self.is_generating() {
            return;
        }
        let normalized = crate::app_core::input::normalize_pasted_text(text);
        self.input_pane.insert_str_at_cursor(&normalized);
        self.sync_input_to_archon();
    }

    /// Publish the current input buffer content to the archon shadow copy.
    fn sync_input_to_archon(&mut self) {
        self.publish_event(AppEvent::UI(UIEvent::InputEdit(
            crate::app_core::input::InputEditOp::Set(self.input_pane.input_buffer.clone()),
        )));
    }

    pub(in crate::app) async fn handle_input_pane_input(&mut self, key: KeyEvent) {
        if self.is_generating() {
            return;
        }
        let input_width = self.pane_renderer.last_input_width.max(1) as usize;
        match key.code {
            KeyCode::Char(c) => {
                self.input_pane.insert_at_cursor(c);
                self.sync_input_to_archon();
            }
            KeyCode::Backspace => {
                self.input_pane.delete_before_cursor();
                self.sync_input_to_archon();
            }
            KeyCode::Delete => {
                self.input_pane.delete_at_cursor();
                self.sync_input_to_archon();
            }
            KeyCode::Left => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.input_pane.move_cursor_to_start();
                } else {
                    self.input_pane.move_cursor_left();
                }
            }
            KeyCode::Right => {
                if key.modifiers.contains(KeyModifiers::CONTROL) {
                    self.input_pane.move_cursor_to_end();
                } else {
                    self.input_pane.move_cursor_right();
                }
            }
            KeyCode::Up => {
                let (line, col) = crate::ui::render::get_input_visual_pos(
                    &self.input_pane.input_buffer,
                    self.input_pane.input_cursor,
                    input_width,
                );
                let target_line = line.saturating_sub(1);
                self.input_pane.input_cursor = crate::ui::render::get_input_raw_pos_from_visual(
                    &self.input_pane.input_buffer,
                    target_line,
                    col,
                    input_width,
                );
            }
            KeyCode::Down => {
                let (line, col) = crate::ui::render::get_input_visual_pos(
                    &self.input_pane.input_buffer,
                    self.input_pane.input_cursor,
                    input_width,
                );
                self.input_pane.input_cursor = crate::ui::render::get_input_raw_pos_from_visual(
                    &self.input_pane.input_buffer,
                    line + 1,
                    col,
                    input_width,
                );
            }
            KeyCode::Home => self.input_pane.move_cursor_line_start(),
            KeyCode::End => self.input_pane.move_cursor_line_end(),
            KeyCode::Enter if key.modifiers.contains(KeyModifiers::SHIFT) => {
                self.input_pane.insert_at_cursor('\n');
                self.sync_input_to_archon();
            }
            KeyCode::Enter => {
                self.submit_input_buffer().await;
            }
            _ => {}
        }
    }

    async fn submit_input_buffer(&mut self) {
        if self.input_pane.input_buffer.is_empty() {
            return;
        }

        if self.config.snippets.enabled && self.input_pane.input_buffer.starts_with('/') {
            let slug = self.input_pane.input_buffer[1..].trim().to_lowercase();
            if let Some(snippet) = self.snippets.iter().find(|s| s.name.to_lowercase() == slug) {
                self.input_pane.set_input(snippet.text.clone());
                self.sync_input_to_archon();
                self.log_msg("info", "Snippet", &format!("Expanded: /{}", slug));
                return;
            }
        }

        let input_raw = self.input_pane.input_buffer.clone();
        self.publish_event(AppEvent::UI(UIEvent::InputSubmitted(input_raw.clone())));
        self.rename_first_session_from_input(&input_raw).await;

        if self.should_prompt_for_missing_model() {
            self.present_model_prompt(self.config.llm.model.clone());
            self.log_msg(
                "warn",
                "System",
                "Model not loaded. Please load a model first.",
            );
            return;
        }

        if let Some(target_model) = self.model_switch_prompt_target() {
            self.present_model_prompt(target_model);
            self.log_msg("info", "System", "Prompting for model switch.");
            return;
        }

        let turn_context = self.build_turn_context(&input_raw).await;
        self.start_chat_turn(input_raw, turn_context).await;
    }

    async fn rename_first_session_from_input(&mut self, input_raw: &str) {
        if self.ui_state.chat_history.iter().any(|m| m.role == "user") {
            return;
        }

        let name: String = input_raw.chars().take(60).collect();
        let name = if input_raw.chars().count() > 60 {
            format!("{}\u{2026}", name)
        } else {
            name
        };
        let _ = self
            .dispatch_command(AgentCommand::RenameSession {
                session_id: self.session_id.clone(),
                name,
            })
            .await;
    }

    fn should_prompt_for_missing_model(&self) -> bool {
        self.model_state.loaded_id.is_none() && !self.model_state.declined_load
    }

    fn model_switch_prompt_target(&self) -> Option<String> {
        let target_model = self.config.llm.model.clone();
        let embed_model = self.config.vectordb.embedding_model.clone();
        let loaded = self.model_state.loaded_id.as_ref()?;
        if loaded != &target_model
            && !crate::app_core::model_ids::is_embedding_model_id(loaded, &embed_model)
            && !self.model_state.declined_load
        {
            Some(target_model)
        } else {
            None
        }
    }

    fn present_model_prompt(&self, model: String) {
        self.publish_event(AppEvent::UI(UIEvent::ModelPromptPresented(model)));
        self.publish_event(AppEvent::UI(UIEvent::ModelPromptIndexSet(0)));
    }

    async fn build_turn_context(&mut self, input_raw: &str) -> Option<String> {
        let mut ctx_blocks: Vec<String> = Vec::new();

        let mem_ctx = self.build_memory_context(input_raw).await;
        if !mem_ctx.is_empty() {
            ctx_blocks.push(mem_ctx);
        }

        if let Some(vdb) = &self.vectordb {
            match tokio::time::timeout(
                Duration::from_millis(self.config.vectordb.query_timeout_ms),
                vdb.search(input_raw),
            )
            .await
            {
                Ok(Ok(hits)) => {
                    let ctx = vdb.render_context_snippets(&hits);
                    if !ctx.is_empty() {
                        ctx_blocks.push(ctx);
                    }
                }
                Ok(Err(e)) => {
                    self.log_msg("warn", "VectorDB", &format!("search error: {}", e));
                }
                Err(_) => {}
            }
        }

        let ctx_count = ctx_blocks.len();
        if ctx_count > 0 {
            self.log_msg(
                "debug",
                "Context",
                &format!(
                    "assembled {} hidden retrieval context block(s) for this turn",
                    ctx_count
                ),
            );
            Some(ctx_blocks.join("\n\n"))
        } else {
            None
        }
    }

    async fn start_chat_turn(&mut self, input_raw: String, turn_context: Option<String>) {
        self.input_pane.clear_input();
        self.input_pane.chat_auto_scroll = true;
        self.model_state.start_generating();
        if let Err(e) = self
            .dispatch_command(AgentCommand::StartChat {
                input: input_raw.clone(),
                session_id: self.session_id.clone(),
                turn_context,
            })
            .await
        {
            self.ui_state.chat_history.push(Message {
                role: "system".into(),
                content: format!("Error: {}", e),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
            self.invalidate_history_cache();
            self.model_state.stop_generating();
            self.log_msg("error", "Generation", &format!("failed: {}", e));
        } else if let Some(vdb) = self.vectordb.clone() {
            let sid = self.session_id.clone();
            let text = input_raw.clone();
            tokio::spawn(async move {
                let _ = vdb.upsert_text(&sid, "user", &text).await;
            });
        }
    }
}
