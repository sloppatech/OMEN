use crate::agent::session::Session;
use crate::agent::tools::ToolCall;
use crate::app_core::bus::EventBus;
use crate::app_core::epistemic_policy::PolicyOutcome;
use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent};
use crate::app_core::interfaces::{DomainError, LlmProvider, StorageRepo, StreamEvent};
use crate::app_core::tool_router::RouterIntent;
use crate::app_core::tool_router::{HeuristicToolRouter, ToolRouter};
use crate::config::{Config, SecurityConfig};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex as TokioMutex};

mod memory;
mod text;
mod verifier;

use memory::{promote_working_memory_to_episodic, record_assistant_if_nonempty};
use text::{extract_last_think_block, finalize_assistant_text, strip_think_tags};
use verifier::apply_epistemic_verifier;

fn apply_selfmod_gating_to_allowlist(
    allow: &mut std::collections::HashSet<String>,
    config: &Config,
    security: &SecurityConfig,
    intent: &RouterIntent,
) {
    // When selfmod gating is enabled, hide direct mutation tools from the LLM-visible allowlist
    // for edit/patch intent to steer towards `selfmod_plan` + `selfmod_apply` instead.
    if config.selfmod.enabled
        && !security.session_allow_unsafe_selfmod
        && *intent == RouterIntent::EditPatch
    {
        allow.remove("write_file");
        allow.remove("append_file");
        allow.remove("search_replace");
        allow.remove("create_plan");
        allow.insert("selfmod_plan".to_string());
        allow.insert("selfmod_apply".to_string());
    }
}

pub enum Kickoff {
    UserInput {
        session_id: String,
        input: String,
        turn_context: Option<String>,
    },
    Continue {
        session_id: String,
    },
    ToolResult {
        session_id: String,
        tool_call: ToolCall,
        result: String,
    },
    ToolBatchResults {
        session_id: String,
        exchanges: Vec<(ToolCall, String)>,
    },
}

pub async fn run(
    kickoff: Kickoff,
    session: Arc<TokioMutex<Session>>,
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    event_bus: Arc<EventBus>,
    security: SecurityConfig,
    config: Config,
) -> Result<(), DomainError> {
    {
        let mut guard = session.lock().await;
        guard.set_epistemic_policy_config(config.epistemic_policy.clone());
    }

    // 1) Record the kickoff event and persist the deterministic history changes.
    match kickoff {
        Kickoff::UserInput {
            session_id,
            input,
            turn_context,
        } => {
            let query_for_context = input.clone();
            let decision = HeuristicToolRouter::decide(&query_for_context);
            let mut routed_tool_count = None;
            let mut epistemic_result = None;
            let user_msg = {
                let mut guard = session.lock().await;
                guard.cancel_generation();
                if let Some(ref d) = decision {
                    let mut allow = d.allowlist.clone();
                    apply_selfmod_gating_to_allowlist(&mut allow, &config, &security, &d.intent);
                    routed_tool_count = Some(allow.len());
                    guard.set_tool_schema_allowlist(Some(allow.clone()));
                    guard.set_tool_router_prompt(Some(
                        crate::app_core::tool_router::router_prompt_for_allowlist(
                            &query_for_context,
                            &allow,
                        ),
                    ));
                } else {
                    guard.set_tool_schema_allowlist(None);
                    guard.set_tool_router_prompt(None);
                }
                let user_msg = guard.begin_user_turn(input.clone());
                if config.epistemic_policy.enabled
                    && config.epistemic_policy.challenge_mode != "off"
                {
                    let (signals, outcome) = guard.classify_epistemic_user_turn(&query_for_context);
                    epistemic_result = Some((signals, outcome));
                }
                guard.set_retrieval_context_prompt(turn_context);
                user_msg
            };
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::ChatStarted));
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageAdded(vec![
                user_msg.clone()
            ])));
            storage.save_message(&session_id, &user_msg).await?;

            if let Some((signals, outcome)) = epistemic_result {
                publish_epistemic_events(
                    &event_bus,
                    &session_id,
                    &signals,
                    &outcome,
                    config.epistemic_policy.deescalation_window_turns,
                );
            }

            if let Some(d) = decision {
                let intent = format!("{:?}", d.intent);
                let _ = event_bus.publish(AppEvent::System(SystemEvent::ToolRouterActivated {
                    session_id: session_id.clone(),
                    intent,
                    tool_count: routed_tool_count.unwrap_or(d.allowlist.len()),
                }));
            }

            // Phase 4: deterministic structured context injection (SCP) driven by GraphStore.
            if let Some(built) = crate::app_core::context_pipeline::maybe_inject_structured_context(
                &session,
                &session_id,
                &query_for_context,
                &security,
                &config,
            )
            .await
            {
                let _ =
                    event_bus.publish(AppEvent::System(SystemEvent::StructuredContextInjected {
                        scp_hash: built.scp_hash,
                        file_count: built.files.len(),
                        representation: built.representation,
                        supplement_blocks: built.supplements.len(),
                        source: "context_pipeline".to_string(),
                    }));
            }
            stream_until_pause(session_id, session, llm, storage, event_bus, config, false).await?;
        }
        Kickoff::Continue { session_id } => {
            let continue_msg = {
                let mut guard = session.lock().await;
                guard.cancel_generation();
                guard.begin_continue_turn()
            };
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::ChatContinued));
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageAdded(vec![
                continue_msg.clone(),
            ])));
            storage.save_message(&session_id, &continue_msg).await?;
            stream_until_pause(session_id, session, llm, storage, event_bus, config, false).await?;
        }
        Kickoff::ToolResult {
            session_id,
            tool_call,
            result,
        } => {
            let added = {
                let mut guard = session.lock().await;
                guard.cancel_generation();
                guard.record_tool_result_exchange(result.clone(), &tool_call)
            };
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::ToolResumed {
                tool_name: tool_call.name.clone(),
                result: result.clone(),
            }));
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageAdded(added.clone())));
            for msg in &added {
                storage.save_message(&session_id, msg).await?;
            }
            stream_until_pause(session_id, session, llm, storage, event_bus, config, false).await?;
        }
        Kickoff::ToolBatchResults {
            session_id,
            exchanges,
        } => {
            let added = {
                let mut guard = session.lock().await;
                guard.cancel_generation();
                guard.record_tool_results_batch(exchanges.clone())
            };
            // Emit a minimal resume signal; individual tool timings/results are already
            // reported via ToolCallCompleted/Failed events during execution.
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::ToolResumed {
                tool_name: "tool_batch".to_string(),
                result: format!("{} tool call(s) resolved", exchanges.len()),
            }));
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageAdded(added.clone())));
            for msg in &added {
                storage.save_message(&session_id, msg).await?;
            }
            stream_until_pause(session_id, session, llm, storage, event_bus, config, false).await?;
        }
    }
    Ok(())
}

async fn stream_until_pause(
    session_id: String,
    session: Arc<TokioMutex<Session>>,
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    event_bus: Arc<EventBus>,
    config: Config,
    is_retry: bool,
) -> Result<(), DomainError> {
    let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
        phase: "prefill".to_string(),
    }));

    // Prepare request from session state.
    let (messages, tool_schemas, summary_update, assembly_snapshot) = {
        let mut guard = session.lock().await;
        let messages = match guard.messages_for_llm().await {
            Ok(m) => m,
            Err(e) => {
                let reason = e.to_string();
                let _ = event_bus.publish(AppEvent::System(SystemEvent::ContextSummaryFailed {
                    reason: reason.clone(),
                }));
                let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                    "Context summarization failed; aborting this turn. Error: {}",
                    reason
                ))));
                return Err(DomainError::Fatal(reason));
            }
        };
        let tools = guard.tool_schemas_for_llm();
        let summary = guard.take_context_summary_if_dirty();
        let assembly = guard.last_assembly_snapshot();
        (messages, tools, summary, assembly)
    };

    if let Some(snapshot) = assembly_snapshot {
        crate::app_core::prompt_assembly::record_last_assembly(&session_id, snapshot.clone());
        let _ = event_bus.publish(AppEvent::System(SystemEvent::PromptAssemblyCompleted {
            session_id: session_id.clone(),
            snapshot,
        }));
    }

    if let Some(summary) = summary_update {
        let _ = event_bus.publish(AppEvent::System(SystemEvent::SessionSummaryUpdated(
            summary.clone(),
        )));
        match storage.save_session_summary(&session_id, &summary).await {
            Ok(()) => {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::ContextSummaryPersisted {
                    session_id: session_id.clone(),
                }));
            }
            Err(e) => {
                let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                    "Failed to persist session summary: {}",
                    e
                ))));
            }
        }
    }

    let (stream_tx, mut stream_rx) = mpsc::channel::<StreamEvent>(64);
    let event_bus_for_llm = event_bus.clone();
    let llm2 = llm.clone();

    let llm_handle = tokio::spawn(async move {
        if let Err(e) = llm2
            .chat_complete_stream(messages, tool_schemas, stream_tx)
            .await
        {
            let _ = event_bus_for_llm
                .publish(AppEvent::Domain(DomainEvent::ErrorOccurred(e.to_string())));
        }
    });
    // Ensure CancelGeneration can abort the active stream task.
    {
        let mut guard = session.lock().await;
        guard.abort_handle = Some(llm_handle.abort_handle());
    }

    // High-risk turns with the verifier enabled must not leak assistant chunks before the
    // verifier approves or replaces the draft.
    let emit_message_chunks = {
        let guard = session.lock().await;
        let outcome = guard.current_epistemic_turn_outcome();
        !config.epistemic_policy.high_risk_verifier
            || !matches!(outcome, Some(outcome) if outcome.is_high_risk())
    };

    let mut assistant_accum = String::new();
    let mut phase_decode_emitted = false;
    while let Some(ev) = stream_rx.recv().await {
        match ev {
            StreamEvent::Chunk(chunk) => {
                if !phase_decode_emitted {
                    let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                        phase: "decode".to_string(),
                    }));
                    phase_decode_emitted = true;
                }
                assistant_accum.push_str(&chunk);
                if emit_message_chunks {
                    let _ = event_bus
                        .publish(AppEvent::Domain(DomainEvent::MessageChunk(chunk.clone())));
                }
            }
            StreamEvent::Done(content) => {
                let (final_text, used_fallback) = finalize_assistant_text(
                    &assistant_accum,
                    &content,
                    None,
                    config.llm.context_length,
                );
                let final_text = apply_epistemic_verifier(
                    final_text,
                    &llm,
                    &session,
                    &config,
                    &event_bus,
                    &session_id,
                )
                .await;

                let assistant_msg =
                    record_assistant_if_nonempty(&session, final_text.clone()).await;
                if let Some(msg) = assistant_msg {
                    storage.save_message(&session_id, &msg).await?;
                }

                // Only omit state content when user-visible chunks already rendered the response.
                let state_content = if emit_message_chunks && !assistant_accum.is_empty() {
                    None
                } else {
                    Some(final_text.clone())
                };
                let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageDone(
                    state_content.clone(),
                )));
                if used_fallback {
                    let raw_len = content
                        .as_deref()
                        .map(|s| s.len())
                        .unwrap_or(assistant_accum.len());
                    let raw_preview = content
                        .as_deref()
                        .unwrap_or(&assistant_accum)
                        .chars()
                        .take(120)
                        .collect::<String>()
                        .replace('\n', "\\n");
                    {
                        use std::io::Write;
                        let ts = chrono::Utc::now().to_rfc3339();
                        let line = format!(
                            "[{}] [empty_completion] session={} raw_bytes={} no_finish_reason preview={:?}\n",
                            ts, session_id, raw_len, raw_preview
                        );
                        if let Ok(mut f) = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open("error.log")
                        {
                            let _ = f.write_all(line.as_bytes());
                        }
                    }
                    let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                        "Model completed without emitting assistant text; substituted a fallback note."
                            .to_string(),
                    )));
                }
                let _ = event_bus.publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                    phase: "idle".to_string(),
                }));

                // ADR0007 Slice 3: proactive context pressure actions after each agent turn.
                let (pct_before, summary_update, compaction_err, compacted_count) = {
                    let mut guard = session.lock().await;
                    let pct = guard.estimated_context_fill_pct();
                    if pct < 75 {
                        (pct, None, None, 0usize)
                    } else {
                        let mut compacted = 0usize;
                        let mut err: Option<String> = None;
                        match guard.pressure_compact_history(65).await {
                            Ok(n) => compacted = n,
                            Err(e) => err = Some(e.to_string()),
                        }
                        let summary = guard.take_context_summary_if_dirty();
                        (pct, summary, err, compacted)
                    }
                };

                if let Some(reason) = compaction_err {
                    let _ =
                        event_bus.publish(AppEvent::System(SystemEvent::ContextSummaryFailed {
                            reason: reason.clone(),
                        }));
                    let _ =
                        event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                            "Context pressure compaction failed (summary not updated): {}",
                            reason
                        ))));
                }

                if pct_before >= 75 {
                    let mut actions: Vec<String> = Vec::new();
                    if compacted_count > 0 {
                        actions.push(format!("compacted_messages={}", compacted_count));
                    }

                    match promote_working_memory_to_episodic(&config).await {
                        Ok(changed) => {
                            if changed > 0 {
                                actions.push(format!("promoted_working_memory={}", changed));
                            } else {
                                actions.push("promoted_working_memory=0".to_string());
                            }
                        }
                        Err(e) => {
                            actions.push("promote_working_memory_failed".to_string());
                            let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                                format!("Failed to promote working memory: {}", e),
                            )));
                        }
                    }

                    if let Some(summary) = summary_update {
                        let _ = event_bus.publish(AppEvent::System(
                            SystemEvent::SessionSummaryUpdated(summary.clone()),
                        ));
                        match storage.save_session_summary(&session_id, &summary).await {
                            Ok(()) => {
                                let _ = event_bus.publish(AppEvent::System(
                                    SystemEvent::ContextSummaryPersisted {
                                        session_id: session_id.clone(),
                                    },
                                ));
                            }
                            Err(e) => {
                                let _ =
                                    event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                                        format!("Failed to persist session summary: {}", e),
                                    )));
                            }
                        }
                    }

                    let threshold = if pct_before >= 90 { 90u8 } else { 75u8 };
                    if threshold == 90 {
                        actions.push("critical_notice".to_string());
                    }
                    let _ =
                        event_bus.publish(AppEvent::System(SystemEvent::ContextPressureAction {
                            threshold_pct: threshold,
                            actions,
                        }));
                }
                break;
            }
            StreamEvent::Stop(content, reason) => {
                if reason == "tool_calls" {
                    let mut tool_calls =
                        crate::app_core::llm_tool_calls::parse_tool_calls(&content);
                    if tool_calls.is_empty() {
                        let final_text = if !assistant_accum.is_empty() {
                            strip_think_tags(&assistant_accum)
                        } else {
                            "OMEN internal note: model stopped for tool calls, but no valid tool-call payload could be parsed. Please retry.".to_string()
                        };
                        let final_text = apply_epistemic_verifier(
                            final_text,
                            &llm,
                            &session,
                            &config,
                            &event_bus,
                            &session_id,
                        )
                        .await;
                        let assistant_msg =
                            record_assistant_if_nonempty(&session, final_text.clone()).await;
                        if let Some(msg) = assistant_msg {
                            storage.save_message(&session_id, &msg).await?;
                        }

                        let state_content = if emit_message_chunks && !assistant_accum.is_empty() {
                            None
                        } else {
                            Some(final_text.clone())
                        };
                        let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageStop {
                            content: state_content,
                            reason: "tool_calls_unparsed".to_string(),
                        }));
                        let _ = event_bus.publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                        let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                            "Model stopped for tool_calls, but no valid tool call payload could be parsed; falling back to plain assistant output.".to_string(),
                        )));
                        let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                            phase: "idle".to_string(),
                        }));
                        break;
                    }

                    {
                        // Phase 4 Step D: separate selection from arguments.
                        // The primary LLM call selects tools; if argument JSON is invalid/incomplete
                        // per schema, run a bounded follow-up "argument emitter" repair pass.
                        let (query, tool_schemas) = {
                            let guard = session.lock().await;
                            (
                                guard.last_user_query().unwrap_or_default(),
                                guard.tool_schemas_for_llm(),
                            )
                        };
                        if tool_calls.len() == 1
                            && tool_calls[0].name == "selfmod_plan"
                            && config.selfmod.enabled
                            && config.selfmod.candidate_count > 1
                        {
                            if let Some((selected, sel)) =
                                crate::app_core::multi_agent::moa_selfmod::select_selfmod_plan_call(
                                    llm.as_ref(),
                                    &session,
                                    &query,
                                    &tool_schemas,
                                    &config,
                                )
                                .await
                            {
                                tool_calls = vec![selected];
                                let _ = event_bus.publish(AppEvent::System(
                                    SystemEvent::MoaSelectionCompleted { report: sel },
                                ));
                            }
                        }
                        let original_calls = tool_calls;
                        let (repaired_calls, report) =
                            match crate::app_core::tool_arg_emitter::repair_calls_if_needed(
                                llm.as_ref(),
                                &query,
                                &tool_schemas,
                                original_calls.clone(),
                            )
                            .await
                            {
                                Ok(v) => v,
                                Err(_) => (
                                    original_calls,
                                    crate::app_core::tool_arg_emitter::RepairReport::default(),
                                ),
                            };

                        if report.repaired_count > 0 {
                            let _ = event_bus.publish(AppEvent::System(
                                SystemEvent::ToolArgsRepaired {
                                    session_id: session_id.clone(),
                                    repaired_count: report.repaired_count,
                                },
                            ));
                        }

                        let _ =
                            event_bus.publish(AppEvent::Domain(DomainEvent::ToolCallsProposed {
                                session_id: session_id.clone(),
                                calls: repaired_calls,
                            }));
                    }
                    // Pause: awaiting tool execution/confirmation.
                    let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                        phase: "awaiting_tool".to_string(),
                    }));
                    break;
                }

                let (final_text, used_fallback) = finalize_assistant_text(
                    &assistant_accum,
                    &content,
                    Some(reason.as_str()),
                    config.llm.context_length,
                );
                let final_text = apply_epistemic_verifier(
                    final_text,
                    &llm,
                    &session,
                    &config,
                    &event_bus,
                    &session_id,
                )
                .await;

                // Auto-retry once when the model produced no text: do NOT record the
                // fallback as a history message (confuses the model on retry), just
                // inject a nudge and re-call.  Only skip on context overflow or when we
                // are already the retry turn.
                if used_fallback && !is_retry && reason != "length" {
                    let raw_len = content
                        .as_ref()
                        .map(|s| s.len())
                        .unwrap_or(assistant_accum.len());
                    let raw_preview = content
                        .as_deref()
                        .unwrap_or(&assistant_accum)
                        .chars()
                        .take(120)
                        .collect::<String>()
                        .replace('\n', "\\n");
                    {
                        use std::io::Write;
                        let ts = chrono::Utc::now().to_rfc3339();
                        let line = format!(
                            "[{}] [empty_completion_retry] session={} raw_bytes={} finish_reason={} preview={:?}\n",
                            ts, session_id, raw_len, reason, raw_preview
                        );
                        if let Ok(mut f) = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open("error.log")
                        {
                            let _ = f.write_all(line.as_bytes());
                        }
                    }
                    let _ = event_bus
                        .publish(AppEvent::System(SystemEvent::NoticeIssued(format!(
                        "Model stopped with finish_reason='{}' but emitted no text; retrying once.",
                        reason
                    ))));
                    session.lock().await.inject_system_nudge(
                        "Your previous response contained only internal reasoning with no output. \
                         Please now call the appropriate tools or write your response directly."
                            .to_string(),
                    );
                    return Box::pin(stream_until_pause(
                        session_id, session, llm, storage, event_bus, config, true,
                    ))
                    .await;
                }

                // Not retrying — record assistant message and publish stop event.
                let assistant_msg =
                    record_assistant_if_nonempty(&session, final_text.clone()).await;
                if let Some(msg) = assistant_msg {
                    storage.save_message(&session_id, &msg).await?;
                }

                // Avoid leaking raw tool-call JSON into state; content is already in chunks.
                let _ = event_bus.publish(AppEvent::Domain(DomainEvent::MessageStop {
                    content: if emit_message_chunks && !assistant_accum.is_empty() {
                        None
                    } else {
                        Some(final_text.clone())
                    },
                    reason: reason.clone(),
                }));
                if used_fallback {
                    let raw_len = content
                        .as_ref()
                        .map(|s| s.len())
                        .unwrap_or(assistant_accum.len());
                    let raw_preview = content
                        .as_deref()
                        .unwrap_or(&assistant_accum)
                        .chars()
                        .take(120)
                        .collect::<String>()
                        .replace('\n', "\\n");
                    {
                        use std::io::Write;
                        let ts = chrono::Utc::now().to_rfc3339();
                        let line = format!(
                            "[{}] [empty_completion] session={} raw_bytes={} finish_reason={} preview={:?}\n",
                            ts, session_id, raw_len, reason, raw_preview
                        );
                        if let Ok(mut f) = std::fs::OpenOptions::new()
                            .create(true)
                            .append(true)
                            .open("error.log")
                        {
                            let _ = f.write_all(line.as_bytes());
                        }
                    }
                    let _ = event_bus.publish(AppEvent::System(SystemEvent::NoticeIssued(
                        format!(
                            "Model stopped with finish_reason='{}' but emitted no assistant text; substituted a fallback note.",
                            reason
                        ),
                    )));
                }
                let _ = event_bus.publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                    phase: "idle".to_string(),
                }));
                break;
            }
            StreamEvent::Error(err) => {
                let _ =
                    event_bus.publish(AppEvent::Domain(DomainEvent::ErrorOccurred(err.clone())));
                let _ = event_bus.publish(AppEvent::System(SystemEvent::LlmPhaseChanged {
                    phase: "error".to_string(),
                }));
                break;
            }
        }
    }

    Ok(())
}

fn publish_epistemic_events(
    event_bus: &Arc<EventBus>,
    session_id: &str,
    signals: &crate::app_core::epistemic_policy::EpistemicSignals,
    outcome: &PolicyOutcome,
    deescalation_window_turns: usize,
) {
    if matches!(outcome, PolicyOutcome::Proceed) {
        return;
    }

    let _ = event_bus.publish(AppEvent::Domain(DomainEvent::EpistemicRiskDetected {
        session_id: session_id.to_string(),
        outcome: outcome.label().to_string(),
        triggers: signals.triggers.clone(),
    }));

    match outcome {
        PolicyOutcome::Proceed | PolicyOutcome::ProceedWithUncertainty => {}
        PolicyOutcome::Challenge { .. } => {
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::BeliefChallengeIssued {
                session_id: session_id.to_string(),
                triggers: signals.triggers.clone(),
            }));
        }
        PolicyOutcome::RefuseValidation { .. } => {
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::ValidationRefused {
                session_id: session_id.to_string(),
                triggers: signals.triggers.clone(),
            }));
        }
        PolicyOutcome::ExternalizeVerification { suggested_paths } => {
            let _ = event_bus.publish(AppEvent::Domain(
                DomainEvent::ExternalVerificationRequested {
                    session_id: session_id.to_string(),
                    suggested_paths: suggested_paths.clone(),
                },
            ));
        }
        PolicyOutcome::Deescalate { .. } => {
            let _ = event_bus.publish(AppEvent::Domain(DomainEvent::DeescalationModeEntered {
                session_id: session_id.to_string(),
                triggers: signals.triggers.clone(),
                turns_remaining: deescalation_window_turns,
            }));
        }
    }
}

#[cfg(test)]
#[path = "agent_orchestrator_tests/mod.rs"]
mod tests;
