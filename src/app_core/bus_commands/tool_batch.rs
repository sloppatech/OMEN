use super::CommandBus;
use crate::agent::tools::ToolCall;
use crate::app_core::agent_orchestrator::{self, Kickoff};
use crate::app_core::events::{AppEvent, DomainEvent};
use crate::app_core::interfaces::DomainError;
use crate::app_core::tool_policy::{ToolPolicy, ToolPolicyDecision};
use std::collections::VecDeque;

#[derive(Debug, Clone)]
pub(super) struct ToolBatch {
    pub(super) current: Option<ToolCall>,
    pub(super) queue: VecDeque<ToolCall>,
    pub(super) exchanges: Vec<(ToolCall, String)>,
}

impl CommandBus {
    pub(super) async fn progress_tool_batch(&self, session_id: &str) -> Result<(), DomainError> {
        loop {
            // Determine the next action (pop next call, or finalize).
            let next_call = {
                let mut batches = self.tool_batches.lock().await;
                let Some(batch) = batches.get_mut(session_id) else {
                    return Ok(());
                };
                if batch.current.is_some() {
                    // Waiting for user decision.
                    return Ok(());
                }
                batch.queue.pop_front()
            };

            let Some(call) = next_call else {
                // Finalize: resume the model with the batched tool results.
                let exchanges = {
                    let mut batches = self.tool_batches.lock().await;
                    let batch = batches.remove(session_id);
                    batch.map(|b| b.exchanges).unwrap_or_default()
                };
                if exchanges.is_empty() {
                    return Ok(());
                }
                let _ = self
                    .session_resume_with_tool_batch_results(session_id.to_string(), exchanges)
                    .await;
                return Ok(());
            };

            let security = self.security_snapshot().await;
            match ToolPolicy::decide(&security, &call) {
                ToolPolicyDecision::AutoExecute => {
                    let (result, _) = self.execute_tool_call(call.clone(), Some(session_id)).await;
                    let mut batches = self.tool_batches.lock().await;
                    if let Some(batch) = batches.get_mut(session_id) {
                        batch.exchanges.push((call, result));
                    }
                    continue;
                }
                ToolPolicyDecision::PromptUser => {
                    {
                        let mut batches = self.tool_batches.lock().await;
                        if let Some(batch) = batches.get_mut(session_id) {
                            batch.current = Some(call.clone());
                        }
                    }
                    let _ = self.event_bus.publish(AppEvent::Domain(
                        crate::app_core::events::DomainEvent::ToolPromptPresented {
                            session_id: session_id.to_string(),
                            call,
                        },
                    ));
                    return Ok(());
                }
            }
        }
    }

    pub(super) async fn session_resume_with_tool_batch_results(
        &self,
        session_id: String,
        exchanges: Vec<(ToolCall, String)>,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let llm = self.llm.clone();
        let storage = self.storage.clone();
        let event_bus = self.event_bus.clone();
        let security = self.security.read().await.clone();
        let config = self.config.read().await.clone();
        tokio::spawn(async move {
            let res = agent_orchestrator::run(
                Kickoff::ToolBatchResults {
                    session_id,
                    exchanges,
                },
                session,
                llm,
                storage,
                event_bus.clone(),
                security,
                config,
            )
            .await;
            if let Err(e) = res {
                let _ =
                    event_bus.publish(AppEvent::Domain(DomainEvent::ErrorOccurred(e.to_string())));
            }
        });
        Ok(())
    }
}
