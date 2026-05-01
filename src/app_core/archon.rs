use crate::app_core::audit::AuditLogger;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent, UIEvent};
#[allow(dead_code)]
use crate::app_core::registry::CapabilityRegistry;
use crate::app_core::state::archon::ArchonState;
use crate::vectordb::VectorDb;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

pub struct ArchonManager {
    pub registry: Arc<CapabilityRegistry>,
    pub state: Arc<Mutex<ArchonState>>,
    pub audit: AuditLogger,
    pub vectordb: Option<Arc<VectorDb>>,
}

impl ArchonManager {
    pub fn new(registry: Arc<CapabilityRegistry>, health_log_dir: std::path::PathBuf) -> Self {
        Self {
            registry: registry.clone(),
            state: Arc::new(Mutex::new(ArchonState::new())),
            audit: AuditLogger::new(health_log_dir.join("audit.jsonl")),
            vectordb: None,
        }
    }

    pub fn set_vectordb(&mut self, vdb: Arc<VectorDb>) {
        self.vectordb = Some(vdb);
    }

    pub async fn run(self: Arc<Self>) {
        let mut receiver = self.registry.event_bus.subscribe();
        let state = self.state.clone();
        let audit = self.audit.clone();
        let command_bus = self.registry.command_bus.clone();
        let event_bus = self.registry.event_bus.clone();
        let sync_pending = Arc::new(AtomicBool::new(false));

        tokio::spawn(async move {
            while let Ok(event) = receiver.recv().await {
                // Skip StateSynced events to avoid infinite loops
                if matches!(event, AppEvent::System(SystemEvent::StateSynced)) {
                    continue;
                }

                // 1. Apply event to state
                {
                    let mut s = state.lock().await;
                    s.apply(&event);
                }

                // 2. Audit log
                let _ = audit.log(event.category(), &event).await;

                // 3. Reactive command dispatch based on events
                match &event {
                    AppEvent::UI(UIEvent::FocusChanged) => {}
                    AppEvent::UI(UIEvent::RedrawRequested) => {}
                    // InputSubmitted is a UI fact (used for sovereignty + input buffer clearing).
                    // Chat streaming is initiated by the Session layer (`session_send_message`) during migration.
                    AppEvent::UI(UIEvent::InputSubmitted(_input)) => {}
                    // When generation is cancelled
                    AppEvent::UI(UIEvent::CancelGeneration) => {
                        let _ = command_bus.execute(AgentCommand::CancelGeneration).await;
                    }
                    AppEvent::UI(UIEvent::SetPaneVisible { pane, visible }) => {
                        if *pane == crate::app_core::state::ui_chrome::PaneId::Health && *visible {
                            let cb = command_bus.clone();
                            tokio::spawn(async move {
                                let _ = cb
                                    .execute(AgentCommand::LoadAuditTail { max_lines: 200 })
                                    .await;
                            });
                        }
                    }
                    // Model selection requested
                    AppEvent::UI(UIEvent::ModelSelectionRequested) => {
                        let _ = command_bus.execute(AgentCommand::RefreshModels).await;
                    }
                    // Session list requested
                    AppEvent::UI(UIEvent::SessionListRequested) => {
                        // Session listing would be dispatched here
                    }
                    // Config opened
                    AppEvent::UI(UIEvent::ConfigOpened) => {
                        let _ = audit.log("ui", &"Config view opened").await;
                    }
                    // Help toggled
                    AppEvent::UI(UIEvent::HelpToggled) => {}
                    // Quit requested
                    AppEvent::UI(UIEvent::QuitRequested) => {}
                    // History cleared
                    AppEvent::UI(UIEvent::ClearHistory) => {}
                    // History loaded
                    AppEvent::UI(UIEvent::HistoryLoaded(_)) => {}
                    // System events
                    AppEvent::System(SystemEvent::Connected(connected)) => {
                        let _ = audit
                            .log("system", &format!("Connection status: {}", connected))
                            .await;
                    }
                    AppEvent::System(SystemEvent::ModelsAvailable(models)) => {
                        let _ = audit
                            .log(
                                "system",
                                &format!("Models available: {} models", models.len()),
                            )
                            .await;
                    }
                    AppEvent::System(SystemEvent::ModelLoaded(model)) => {
                        let _ = audit
                            .log("system", &format!("Model loaded: {}", model))
                            .await;
                    }
                    AppEvent::System(SystemEvent::ModelUnloaded(model)) => {
                        let _ = audit
                            .log("system", &format!("Model unloaded: {}", model))
                            .await;
                    }
                    AppEvent::System(SystemEvent::SessionStarted(sid)) => {
                        let _ = audit
                            .log("system", &format!("Session started: {}", sid))
                            .await;
                    }
                    AppEvent::System(SystemEvent::MessageSaved { session_id }) => {
                        let _ = audit
                            .log("system", &format!("Message saved: {}", session_id))
                            .await;
                    }
                    AppEvent::System(SystemEvent::StructuredContextInjected {
                        scp_hash,
                        file_count,
                        representation,
                        supplement_blocks,
                        source,
                    }) => {
                        let _ = audit
                            .log(
                                "context",
                                &format!(
                                    "SCP injected: {} ({} files, {} supplements, rep {}, source {})",
                                    scp_hash, file_count, supplement_blocks, representation, source
                                ),
                            )
                            .await;
                    }
                    AppEvent::System(SystemEvent::ContextSummaryPersisted { session_id }) => {
                        let _ = audit
                            .log(
                                "context",
                                &format!("Session summary persisted: {}", session_id),
                            )
                            .await;
                    }
                    AppEvent::System(SystemEvent::PromptAssemblyCompleted {
                        session_id,
                        snapshot,
                    }) => {
                        let _ = audit
                            .log(
                                "context",
                                &format!(
                                    "Prompt assembly: {} [{}] included={} dropped={} tokens={}",
                                    session_id,
                                    snapshot.profile,
                                    snapshot.included_count,
                                    snapshot.dropped_count,
                                    snapshot.total_tokens
                                ),
                            )
                            .await;
                    }
                    AppEvent::System(SystemEvent::ContextSummaryFailed { reason }) => {
                        let _ = audit
                            .log("context", &format!("Session summary failed: {}", reason))
                            .await;
                    }
                    AppEvent::System(SystemEvent::ContextPressureAction {
                        threshold_pct,
                        actions,
                    }) => {
                        let _ = audit
                            .log(
                                "context",
                                &format!(
                                    "Context pressure action at {}%: {}",
                                    threshold_pct,
                                    actions.join(", ")
                                ),
                            )
                            .await;
                    }
                    AppEvent::System(SystemEvent::MoaSelectionCompleted { report }) => {
                        let _ = audit.log("selfmod", report).await;
                    }
                    AppEvent::System(SystemEvent::ConfigChanged(cfg)) => {
                        command_bus.update_config(cfg.clone()).await;
                    }
                    // Domain events
                    AppEvent::Domain(DomainEvent::MessageAdded(_)) => {}
                    AppEvent::Domain(DomainEvent::MessageChunk(_)) => {}
                    AppEvent::Domain(DomainEvent::MessageDone(_)) => {}
                    AppEvent::Domain(DomainEvent::MessageStop { .. }) => {}
                    AppEvent::Domain(DomainEvent::ToolCallStarted { name, .. }) => {
                        let _ = audit
                            .log("domain", &format!("Tool started: {}", name))
                            .await;
                    }
                    AppEvent::Domain(DomainEvent::ToolCallCompleted {
                        name, elapsed_ms, ..
                    }) => {
                        let _ = audit
                            .log(
                                "domain",
                                &format!("Tool completed: {} ({}ms)", name, elapsed_ms),
                            )
                            .await;
                    }
                    AppEvent::Domain(DomainEvent::ToolCallFailed { name, error, .. }) => {
                        let _ = audit
                            .log("domain", &format!("Tool failed: {} - {}", name, error))
                            .await;
                    }
                    AppEvent::Domain(DomainEvent::ErrorOccurred(err)) => {
                        let _ = audit.log("domain", &format!("Error: {}", err)).await;
                    }
                    AppEvent::Domain(DomainEvent::AgentTurnComplete) => {
                        let _ = audit.log("domain", &"Agent turn complete").await;
                    }
                    AppEvent::Domain(DomainEvent::ChatStarted) => {
                        let _ = audit.log("domain", &"Chat started").await;
                    }
                    AppEvent::Domain(DomainEvent::ChatContinued) => {
                        let _ = audit.log("domain", &"Chat continued").await;
                    }
                    AppEvent::Domain(DomainEvent::ToolResumed { tool_name, .. }) => {
                        let _ = audit
                            .log("domain", &format!("Tool resumed: {}", tool_name))
                            .await;
                    }
                    AppEvent::Domain(DomainEvent::ToolCallsProposed { session_id, calls }) => {
                        let _ = audit
                            .log(
                                "domain",
                                &format!("Tool calls proposed: {} call(s)", calls.len()),
                            )
                            .await;
                        let cb = command_bus.clone();
                        let sid = session_id.clone();
                        let calls = calls.clone();
                        tokio::spawn(async move {
                            let _ = cb
                                .execute(AgentCommand::BeginToolBatch {
                                    session_id: sid,
                                    calls,
                                })
                                .await;
                        });
                    }
                    AppEvent::Domain(DomainEvent::ToolPromptPresented { call, .. }) => {
                        let _ = audit
                            .log("domain", &format!("Tool prompt presented: {}", call.name))
                            .await;
                    }
                    AppEvent::Domain(DomainEvent::ToolPromptCleared { .. }) => {
                        let _ = audit.log("domain", &"Tool prompt cleared").await;
                    }
                    AppEvent::Domain(DomainEvent::ToolDecisionConfirmed {
                        session_id,
                        call,
                        allow_session,
                    }) => {
                        let cb = command_bus.clone();
                        let sid = session_id.clone();
                        let call = call.clone();
                        let allow_session = *allow_session;
                        tokio::spawn(async move {
                            let _ = cb
                                .execute(AgentCommand::ToolBatchConfirm {
                                    session_id: sid,
                                    call,
                                    allow_session,
                                })
                                .await;
                        });
                    }
                    AppEvent::Domain(DomainEvent::ToolDecisionDenied { session_id, call }) => {
                        let cb = command_bus.clone();
                        let sid = session_id.clone();
                        let call = call.clone();
                        tokio::spawn(async move {
                            let _ = cb
                                .execute(AgentCommand::ToolBatchDeny {
                                    session_id: sid,
                                    call,
                                })
                                .await;
                        });
                    }
                    // Epistemic policy events are audit-logged by the audit step above;
                    // no command dispatch required in Phase 0.
                    AppEvent::Domain(DomainEvent::EpistemicRiskDetected { .. }) => {}
                    AppEvent::Domain(DomainEvent::BeliefChallengeIssued { .. }) => {}
                    AppEvent::Domain(DomainEvent::ValidationRefused { .. }) => {}
                    AppEvent::Domain(DomainEvent::ExternalVerificationRequested { .. }) => {}
                    AppEvent::Domain(DomainEvent::DeescalationModeEntered { .. }) => {}
                    AppEvent::Domain(DomainEvent::EpistemicPolicyOverridden { .. }) => {}
                    AppEvent::Domain(DomainEvent::VerifierVerdictRecorded { .. }) => {}
                    AppEvent::System(SystemEvent::VerifierSidecarStarting) => {}
                    AppEvent::System(SystemEvent::VerifierSidecarOnline { .. }) => {}
                    AppEvent::System(SystemEvent::VerifierSidecarOffline { .. }) => {}
                    AppEvent::System(SystemEvent::VerifierSidecarOutput { .. }) => {}
                    AppEvent::System(SystemEvent::VerifierCheckStarted { .. }) => {}
                    AppEvent::System(SystemEvent::VerifierCheckCompleted { .. }) => {}
                    AppEvent::UI(_) => {}
                    AppEvent::System(_) => {}
                }

                // 4. Notify subscribers that state has been synced.
                //
                // Coalesce redraw/sync notifications: streaming and tool events can arrive in bursts.
                // Scheduling a sync at most once per short interval avoids doubling bus traffic and
                // reduces UI thrash without affecting correctness (state remains the source of truth).
                // UI events should feel instantaneous; stream/domain/system bursts can be coalesced.
                if matches!(event, AppEvent::UI(_)) {
                    let _ = event_bus.publish(AppEvent::System(SystemEvent::StateSynced));
                } else if !sync_pending.swap(true, Ordering::SeqCst) {
                    let event_bus = event_bus.clone();
                    let sync_pending = sync_pending.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(16)).await;
                        let _ = event_bus.publish(AppEvent::System(SystemEvent::StateSynced));
                        sync_pending.store(false, Ordering::SeqCst);
                    });
                }
            }
        });

        println!("Archon Manager Initialized and Sovereign.");
    }

    pub async fn dispatch(
        &self,
        command: AgentCommand,
    ) -> Result<(), crate::app_core::interfaces::DomainError> {
        // 1. Simulate: predict state changes before execution
        {
            let state = self.state.lock().await;
            let diff = state.simulate(&command);
            if diff.is_none() {
                // Non-deterministic command (e.g., CompleteChat, ExecuteTool)
                // Log that simulation couldn't predict outcome
                let _ = self
                    .audit
                    .log("simulate", &format!("{:?} — unpredictable", command))
                    .await;
            } else {
                let _ = self
                    .audit
                    .log(
                        "simulate",
                        &format!("{:?} — predicted diff: {:?}", command, diff),
                    )
                    .await;
            }
        }

        // 2. Audit log
        let _ = self.audit.log("command", &command).await;

        // 3. Execute
        self.registry.command_bus.execute(command).await
    }

    pub fn storage(&self) -> Arc<dyn crate::app_core::interfaces::StorageRepo> {
        self.registry.storage.clone()
    }

    pub fn command_bus(&self) -> Arc<crate::app_core::bus_commands::CommandBus> {
        self.registry.command_bus.clone()
    }
}
