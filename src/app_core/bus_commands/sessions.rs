use crate::agent::tools::Tool;
use crate::app_core::bus_commands::CommandBus;
use crate::app_core::events::{AppEvent, SystemEvent, UIEvent};
use crate::app_core::interfaces::DomainError;
use crate::app_core::state::session_list::SessionInfo;
use crate::llm::Message;

impl CommandBus {
    pub(super) async fn handle_save_message(
        &self,
        session_id: String,
        msg: Message,
    ) -> Result<(), DomainError> {
        self.storage.save_message(&session_id, &msg).await?;
        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::MessageSaved { session_id }));
        Ok(())
    }

    pub(super) async fn handle_create_session(
        &self,
        name: String,
        model: String,
    ) -> Result<(), DomainError> {
        let id = self.storage.create_session(&name, &model).await?;
        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::SessionStarted(id)));
        Ok(())
    }

    pub(super) async fn handle_list_sessions(
        &self,
        exclude_session_id: Option<String>,
    ) -> Result<(), DomainError> {
        let sessions = self.storage.list_sessions().await?;
        let filtered: Vec<SessionInfo> = sessions
            .into_iter()
            .filter(|(id, _, _, _)| exclude_session_id.as_ref().map(|x| x != id).unwrap_or(true))
            .map(|(id, model, created_at, name)| SessionInfo {
                id,
                name,
                created_at,
                model,
            })
            .collect();
        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::SessionsListed(filtered)));
        Ok(())
    }

    pub(super) async fn handle_load_session(&self, session_id: String) -> Result<(), DomainError> {
        let history = self.storage.load_session_history(&session_id).await?;
        let summary = self
            .storage
            .load_session_summary(&session_id)
            .await
            .ok()
            .flatten();
        let cfg = self.config.read().await.clone();
        let security = self.security_snapshot().await;

        // Update the in-memory session (Session is owned by CommandBus).
        let _ = self.session_set_history(history.clone()).await;
        let _ = self.session_set_context_summary(summary.clone()).await;

        let _ = self
            .event_bus
            .publish(AppEvent::System(SystemEvent::SessionStarted(
                session_id.clone(),
            )));
        let _ = self
            .event_bus
            .publish(AppEvent::UI(UIEvent::HistoryLoaded(history.clone())));
        if let Some(s) = summary {
            let _ = self
                .event_bus
                .publish(AppEvent::System(SystemEvent::SessionSummaryUpdated(s)));
        }

        // ADR0007 Slice 2: optional SCP re-injection on resume.
        if cfg.context_pipeline.enabled || cfg.context_pipeline.inject_on_resume {
            if let Ok(Some(last)) =
                crate::app_core::scp_inventory::get_session_last_scp_from_config(&cfg, &session_id)
                    .await
            {
                let scp_hash = last.scp_hash.clone();
                let already_injected = history.iter().any(|m| {
                    m.role == "system" && m.content.contains(&format!("[SCP] hash: {}", scp_hash))
                });
                if !already_injected {
                    let load_tool = crate::agent::tools::ScpLoadTool;
                    let load_args = serde_json::json!({
                        "hash": scp_hash,
                        "output_dir": cfg.context_pipeline.output_dir.clone(),
                        "mode": "prompt"
                    });
                    match load_tool.execute(load_args, &security, &cfg).await {
                        Ok(rendered) => {
                            let mut prompt = String::new();
                            if cfg.context_pipeline.inject_explain {
                                prompt.push_str("[SCP] Structured Context injected (resume)\n");
                                prompt.push_str("[SCP] NOTE: this block is internal retrieval context; do not quote/paste it to the user unless asked.\n");
                                prompt.push_str(&format!("[SCP] hash: {}\n\n", last.scp_hash));
                                prompt.push_str(&rendered);
                            } else {
                                prompt = format!(
                                    "[SCP] hash: {} (resume)\n\n{}",
                                    last.scp_hash, rendered
                                );
                            }

                            if let Ok(session_arc) = self.session_arc().await {
                                let mut guard = session_arc.lock().await;
                                guard.set_structured_context_prompt(Some(prompt));
                            }
                            let _ = self.event_bus.publish(AppEvent::System(
                                SystemEvent::StructuredContextInjected {
                                    scp_hash: last.scp_hash,
                                    file_count: last.file_count as usize,
                                    representation: last.representation,
                                    supplement_blocks: last.supplement_blocks as usize,
                                    source: "resume".to_string(),
                                },
                            ));
                        }
                        Err(e) => {
                            let _ = self.event_bus.publish(AppEvent::System(
                                SystemEvent::NoticeIssued(format!(
                                    "Failed to re-inject last SCP on resume: {}",
                                    e
                                )),
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) async fn handle_delete_session(
        &self,
        session_id: String,
    ) -> Result<(), DomainError> {
        self.storage.delete_session(&session_id).await
    }

    pub(super) async fn handle_rename_session(
        &self,
        session_id: String,
        name: String,
    ) -> Result<(), DomainError> {
        self.storage.rename_session(&session_id, &name).await
    }
}
