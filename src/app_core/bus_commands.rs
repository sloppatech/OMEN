use crate::agent::plan::SharedPlan;
use crate::agent::session::Session;
use crate::agent::tools::ToolRegistry;
use crate::app_core::agent_orchestrator::{self, Kickoff};
use crate::app_core::bus::EventBus;
#[allow(dead_code)]
use crate::app_core::commands::{AgentCommand, CommandResult};
use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent};
use crate::app_core::interfaces::{
    DomainError, HealthLogRepo, Indexer, LlmProvider, StorageRepo, StreamEvent,
};
use crate::config::{Config, SecurityConfig};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex as TokioMutex, RwLock as TokioRwLock};

mod model;
mod sessions;
mod tool_batch;
use tool_batch::ToolBatch;

pub struct CommandBus {
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    indexer: Arc<dyn Indexer>,
    tools: Arc<ToolRegistry>,
    health_logs: Arc<dyn HealthLogRepo>,
    security: TokioRwLock<SecurityConfig>,
    config: TokioRwLock<Config>,
    event_bus: Arc<EventBus>,
    session: TokioMutex<Option<Arc<TokioMutex<Session>>>>,
    model_op: TokioMutex<Option<String>>,
    tool_batches: TokioMutex<HashMap<String, ToolBatch>>,
}

impl CommandBus {
    async fn execute_tool_call(
        &self,
        mut tool_call: crate::agent::tools::ToolCall,
        session_id: Option<&str>,
    ) -> (String, std::time::Duration) {
        let _start = std::time::Instant::now();
        let name = tool_call.name.clone();
        let tool_call_for_side_effects = tool_call.clone();

        // Inject session_id into tool args for session-scoped tools (e.g. context_explain).
        // This is intentionally namespaced to avoid collisions with user/tool schemas.
        if let Some(sid) = session_id {
            if let Some(obj) = tool_call.arguments.as_object_mut() {
                obj.entry("__omen_session_id".to_string())
                    .or_insert_with(|| serde_json::Value::String(sid.to_string()));
            }
        }
        // Inject tool-call origin for Phase 5 selfmod gating.
        if let Some(obj) = tool_call.arguments.as_object_mut() {
            obj.entry("__omen_tool_origin".to_string())
                .or_insert_with(|| {
                    serde_json::Value::String(if session_id.is_some() {
                        "agent".to_string()
                    } else {
                        "user".to_string()
                    })
                });
        }

        let args = serde_json::to_string(&tool_call.arguments).unwrap_or_default();

        let _ = self
            .event_bus
            .publish(AppEvent::Domain(DomainEvent::ToolCallStarted {
                name: name.clone(),
                args: args.clone(),
            }));

        let security = self.security.read().await.clone();
        let config = self.config.read().await.clone();
        let (raw_result, elapsed) = self.tools.call(tool_call, &security, &config).await;
        let elapsed_ms = elapsed.as_millis() as u64;
        let session_arc = if session_id.is_some() {
            self.session_arc().await.ok()
        } else {
            None
        };

        // Shell compression (ADR 0018 §6): compress noisy command output before it reaches
        // the model. Raw output is retained inside CompressedShellOutput for audit/drill-down.
        let mut shell_artifact = None;
        let result = if config.context_assembly.shell_compression_enabled
            && !raw_result.starts_with("Error: ")
            && Self::is_compressible_tool(&name)
        {
            let (stdout, stderr, exit_code) = split_stdout_stderr(&raw_result);
            let compressed =
                crate::app_core::command_output::compress_shell_output(&stdout, &stderr, exit_code);
            let source = format!(
                "tool:{}:{}",
                name,
                &compressed.raw_content_hash[..compressed.raw_content_hash.len().min(12)]
            );
            shell_artifact = Some(crate::app_core::command_output::to_artifact(
                source,
                compressed,
                config.context_assembly.prefer_compressed,
            ));
            let artifact = shell_artifact.as_ref().expect("shell artifact");
            if matches!(
                artifact.kind,
                crate::app_core::context_artifacts::ArtifactKind::ShellSummary
            ) {
                artifact.content.clone()
            } else {
                raw_result.clone()
            }
        } else {
            raw_result.clone()
        };

        if let (Some(session_arc), Some(artifact)) = (session_arc.as_ref(), shell_artifact) {
            let mut guard = session_arc.lock().await;
            guard.register_turn_artifact(artifact);
        }

        crate::app_core::tool_side_effects::after_tool_call(
            &tool_call_for_side_effects,
            &raw_result,
            elapsed_ms,
            session_id,
            session_arc.as_ref(),
            &config,
        )
        .await;

        if result.starts_with("Error: ") || raw_result.starts_with("Error: ") {
            let _ = self
                .event_bus
                .publish(AppEvent::Domain(DomainEvent::ToolCallFailed {
                    name,
                    args,
                    error: raw_result.clone(),
                }));
        } else {
            let _ = self
                .event_bus
                .publish(AppEvent::Domain(DomainEvent::ToolCallCompleted {
                    name,
                    args,
                    result: result.clone(),
                    elapsed_ms,
                }));
        }

        (result, elapsed)
    }

    pub fn new(
        llm: Arc<dyn LlmProvider>,
        storage: Arc<dyn StorageRepo>,
        indexer: Arc<dyn Indexer>,
        tools: Arc<ToolRegistry>,
        health_logs: Arc<dyn HealthLogRepo>,
        security: SecurityConfig,
        config: Config,
        event_bus: Arc<EventBus>,
    ) -> Self {
        Self {
            llm,
            storage,
            indexer,
            tools,
            health_logs,
            security: TokioRwLock::new(security),
            config: TokioRwLock::new(config),
            event_bus,
            session: TokioMutex::new(None),
            model_op: TokioMutex::new(None),
            tool_batches: TokioMutex::new(HashMap::new()),
        }
    }

    pub fn set_session(&self, session: Arc<TokioMutex<Session>>) {
        let rt = tokio::runtime::Handle::current();
        rt.block_on(async {
            *self.session.lock().await = Some(session);
        });
    }

    pub fn set_llm_model(&self, model: String) {
        // Downcast the Arc<dyn LlmProvider> to the OpenAI-compatible client and call set_model
        let any = self.llm.as_ref();
        if let Some(client) = (any as &dyn std::any::Any)
            .downcast_ref::<crate::llm::openai_compat::OpenAiCompatClient>()
        {
            client.set_model(model);
        }
    }

    pub async fn set_session_async(&self, session: Arc<TokioMutex<Session>>) {
        *self.session.lock().await = Some(session);
    }

    pub fn set_session_on_arc(arc_bus: &Arc<CommandBus>, session: Arc<TokioMutex<Session>>) {
        arc_bus.set_session(session);
    }

    pub async fn execute(&self, command: AgentCommand) -> Result<(), DomainError> {
        match command {
            AgentCommand::StartChat {
                input,
                session_id,
                turn_context,
            } => {
                let session = self.session_arc().await?;
                let llm = self.llm.clone();
                let storage = self.storage.clone();
                let event_bus = self.event_bus.clone();
                let security = self.security.read().await.clone();
                let config = self.config.read().await.clone();
                tokio::spawn(async move {
                    let _ = agent_orchestrator::run(
                        Kickoff::UserInput {
                            session_id,
                            input,
                            turn_context,
                        },
                        session,
                        llm,
                        storage,
                        event_bus,
                        security,
                        config,
                    )
                    .await;
                });
            }
            AgentCommand::CompleteChat {
                messages,
                tools: tool_schemas,
            } => {
                let event_bus = self.event_bus.clone();
                let llm = self.llm.clone();
                let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);

                tokio::spawn(async move {
                    match llm.chat_complete_stream(messages, tool_schemas, tx).await {
                        Ok(()) => {}
                        Err(e) => {
                            let _ = event_bus.publish(AppEvent::Domain(
                                DomainEvent::ErrorOccurred(e.to_string()),
                            ));
                        }
                    }
                });

                while let Some(stream_event) = rx.recv().await {
                    match stream_event {
                        StreamEvent::Chunk(chunk) => {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::MessageChunk(chunk)));
                        }
                        StreamEvent::Done(content) => {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::MessageDone(content)));
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                            break;
                        }
                        StreamEvent::Stop(content, reason) => {
                            let _ = self.event_bus.publish(AppEvent::Domain(
                                DomainEvent::MessageStop { content, reason },
                            ));
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                            break;
                        }
                        StreamEvent::Error(err) => {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::ErrorOccurred(err)));
                            break;
                        }
                    }
                }
            }
            AgentCommand::LoadModel {
                model_id,
                context_length,
            } => {
                self.handle_load_model(model_id, context_length).await?;
            }
            AgentCommand::UnloadModel { model_id } => {
                self.handle_unload_model(model_id).await?;
            }
            AgentCommand::RefreshModels => {
                self.handle_refresh_models().await;
            }
            AgentCommand::SaveMessage { session_id, msg } => {
                self.handle_save_message(session_id, msg).await?;
            }
            AgentCommand::CreateSession { name, model } => {
                self.handle_create_session(name, model).await?;
            }
            AgentCommand::ListSessions { exclude_session_id } => {
                self.handle_list_sessions(exclude_session_id).await?;
            }
            AgentCommand::LoadSession { session_id } => {
                self.handle_load_session(session_id).await?;
            }
            AgentCommand::DeleteSession { session_id } => {
                self.handle_delete_session(session_id).await?;
            }
            AgentCommand::RenameSession { session_id, name } => {
                self.handle_rename_session(session_id, name).await?;
            }
            AgentCommand::ExecuteTool { tool_call } => {
                let _ = self.execute_tool_call(tool_call, None).await;
            }
            AgentCommand::LoadAuditTail { max_lines } => {
                match self.health_logs.tail_audit_log(max_lines).await {
                    Ok(lines) => {
                        let _ = self
                            .event_bus
                            .publish(AppEvent::System(SystemEvent::AuditTailLoaded { lines }));
                    }
                    Err(e) => {
                        let _ = self.event_bus.publish(AppEvent::System(
                            SystemEvent::AuditTailLoadFailed {
                                error: e.to_string(),
                            },
                        ));
                    }
                }
            }
            AgentCommand::SetUnsafeSelfMod { enabled } => {
                {
                    let mut sec = self.security.write().await;
                    sec.session_allow_unsafe_selfmod = enabled;
                }
                let msg = if enabled {
                    "Unsafe self-mod direct edits ENABLED for this session.".to_string()
                } else {
                    "Unsafe self-mod direct edits DISABLED for this session.".to_string()
                };
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::NoticeIssued(msg)));
                let _ =
                    self.event_bus
                        .publish(AppEvent::System(SystemEvent::UnsafeSelfModChanged {
                            enabled,
                        }));
            }
            AgentCommand::BeginToolBatch { session_id, calls } => {
                {
                    let mut batches = self.tool_batches.lock().await;
                    batches.insert(
                        session_id.clone(),
                        ToolBatch {
                            current: None,
                            queue: calls.into_iter().collect(),
                            exchanges: Vec::new(),
                        },
                    );
                }
                let _ = self.event_bus.publish(AppEvent::Domain(
                    crate::app_core::events::DomainEvent::ToolPromptCleared {
                        session_id: session_id.clone(),
                    },
                ));
                self.progress_tool_batch(&session_id).await?;
            }
            AgentCommand::ToolBatchConfirm {
                session_id,
                call,
                allow_session,
            } => {
                // If there's no active batch, treat it as a single-item batch.
                {
                    let mut batches = self.tool_batches.lock().await;
                    batches
                        .entry(session_id.clone())
                        .or_insert_with(|| ToolBatch {
                            current: None,
                            queue: VecDeque::new(),
                            exchanges: Vec::new(),
                        });
                }

                if allow_session {
                    self.allow_tool_for_session(&call).await;
                }

                // Clear the current prompt (if any) and execute the tool.
                {
                    let mut batches = self.tool_batches.lock().await;
                    if let Some(batch) = batches.get_mut(&session_id) {
                        batch.current = None;
                    }
                }

                // "Allow once" semantics for `execute_command` when the command is not already allowed.
                let mut ephemeral_cmd_base: Option<String> = None;
                if call.name == "execute_command" && !allow_session {
                    let cmd = call
                        .arguments
                        .get("command")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let cmd_base = cmd.split_whitespace().next().unwrap_or(cmd).to_string();

                    let security = self.security_snapshot().await;
                    let already_allowed = security
                        .allowed_commands
                        .iter()
                        .any(|allowed| allowed == cmd || allowed == &cmd_base)
                        || security
                            .session_allowed_commands
                            .iter()
                            .any(|allowed| allowed == cmd || allowed == &cmd_base);

                    if !already_allowed && !cmd_base.is_empty() {
                        if self.allow_session_command(&cmd_base).await {
                            ephemeral_cmd_base = Some(cmd_base);
                        }
                    }
                }

                let (result, _) = self
                    .execute_tool_call(call.clone(), Some(&session_id))
                    .await;
                if let Some(cmd_base) = ephemeral_cmd_base {
                    self.remove_session_command(&cmd_base).await;
                }

                {
                    let mut batches = self.tool_batches.lock().await;
                    if let Some(batch) = batches.get_mut(&session_id) {
                        batch.exchanges.push((call, result));
                    }
                }

                self.progress_tool_batch(&session_id).await?;
            }
            AgentCommand::ToolBatchDeny { session_id, call } => {
                // If there's no active batch, treat it as a single-item batch.
                {
                    let mut batches = self.tool_batches.lock().await;
                    batches
                        .entry(session_id.clone())
                        .or_insert_with(|| ToolBatch {
                            current: None,
                            queue: VecDeque::new(),
                            exchanges: Vec::new(),
                        });
                }

                {
                    let mut batches = self.tool_batches.lock().await;
                    if let Some(batch) = batches.get_mut(&session_id) {
                        batch.current = None;
                        batch
                            .exchanges
                            .push((call, "Cancelled by user.".to_string()));
                    }
                }
                self.progress_tool_batch(&session_id).await?;
            }
            AgentCommand::IndexCodebase => {
                let _ = self
                    .event_bus
                    .publish(AppEvent::System(SystemEvent::IndexStarted));
                match self.indexer.index_codebase().await {
                    Ok(()) => {
                        let _ = self
                            .event_bus
                            .publish(AppEvent::System(SystemEvent::IndexCompleted));
                    }
                    Err(e) => {
                        let _ = self
                            .event_bus
                            .publish(AppEvent::System(SystemEvent::IndexFailed(e.to_string())));
                        return Err(e);
                    }
                }
            }
            AgentCommand::CancelGeneration => {
                let _ = self
                    .event_bus
                    .publish(AppEvent::Domain(DomainEvent::ErrorOccurred(
                        "Generation cancelled".to_string(),
                    )));
            }
        }
        Ok(())
    }

    async fn session_arc(&self) -> Result<Arc<TokioMutex<Session>>, DomainError> {
        let guard = self.session.lock().await;
        guard
            .clone()
            .ok_or_else(|| DomainError::Fatal("Session not set".to_string()))
    }

    pub async fn session_cancel_generation(&self) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let mut guard = session.lock().await;
        guard.cancel_generation();
        Ok(())
    }

    pub async fn session_context_usage(&self) -> Result<(usize, usize, usize), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        Ok(guard.context_usage())
    }

    pub async fn session_active_plan(&self) -> Result<SharedPlan, DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        Ok(guard.active_plan.clone())
    }

    pub async fn session_history(&self) -> Result<Vec<crate::llm::Message>, DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        Ok(guard.history.clone())
    }

    pub async fn session_set_history(
        &self,
        history: Vec<crate::llm::Message>,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let mut guard = session.lock().await;
        guard.history = history;
        Ok(())
    }

    pub async fn session_set_context_summary(
        &self,
        summary: Option<String>,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let mut guard = session.lock().await;
        guard.set_context_summary(summary);
        Ok(())
    }

    pub async fn session_set_llm_host_port(
        &self,
        host: String,
        port: u16,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_host_port(host, port);
        Ok(())
    }

    pub async fn session_set_llm_model(&self, model: String) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_model(model);
        Ok(())
    }

    pub async fn session_set_llm_temperature(&self, temperature: f32) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_temperature(temperature);
        Ok(())
    }

    pub async fn session_set_llm_reasoning_mode(&self, enabled: bool) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_reasoning_mode(enabled);
        Ok(())
    }

    pub async fn session_set_llm_context_summarize(
        &self,
        enabled: bool,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_context_summarize(enabled);
        Ok(())
    }

    pub async fn session_set_llm_kv_cache_offload(&self, enabled: bool) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.get_config().kv_cache_offload = enabled;
        Ok(())
    }

    pub async fn session_set_llm_context_length(
        &self,
        context_length: usize,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.get_config().context_length = context_length;
        Ok(())
    }

    pub async fn session_set_llm_context_safety_margin(
        &self,
        margin: usize,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.get_config().context_safety_margin = margin;
        Ok(())
    }

    pub async fn session_set_llm_provider(
        &self,
        provider: crate::config::LlmProviderType,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.set_provider(provider);
        Ok(())
    }

    pub async fn session_set_llm_context_keep_last_messages(
        &self,
        keep_last: usize,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let guard = session.lock().await;
        guard.client.get_config().context_keep_last_messages = keep_last;
        Ok(())
    }

    pub async fn session_send_message(
        &self,
        session_id: String,
        input: String,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let llm = self.llm.clone();
        let storage = self.storage.clone();
        let event_bus = self.event_bus.clone();
        let security = self.security.read().await.clone();
        let config = self.config.read().await.clone();
        tokio::spawn(async move {
            let res = agent_orchestrator::run(
                Kickoff::UserInput {
                    session_id,
                    input,
                    turn_context: None,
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

    pub async fn session_continue_generation(&self, session_id: String) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let llm = self.llm.clone();
        let storage = self.storage.clone();
        let event_bus = self.event_bus.clone();
        let security = self.security.read().await.clone();
        let config = self.config.read().await.clone();
        tokio::spawn(async move {
            let res = agent_orchestrator::run(
                Kickoff::Continue { session_id },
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

    pub async fn session_resume_with_tool_result(
        &self,
        session_id: String,
        result: String,
        tool_call: &crate::agent::tools::ToolCall,
    ) -> Result<(), DomainError> {
        let session = self.session_arc().await?;
        let llm = self.llm.clone();
        let storage = self.storage.clone();
        let event_bus = self.event_bus.clone();
        let tool_call = tool_call.clone();
        let security = self.security.read().await.clone();
        let config = self.config.read().await.clone();
        tokio::spawn(async move {
            let res = agent_orchestrator::run(
                Kickoff::ToolResult {
                    session_id,
                    tool_call,
                    result,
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

    fn parse_tool_calls(content: &Option<String>) -> Vec<crate::agent::tools::ToolCall> {
        let mut tool_calls = Vec::new();
        if let Some(ref c) = content {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(c) {
                if let Some(choices) = json.get("choices") {
                    if let Some(msg) = choices.get(0).and_then(|c| c.get("message")) {
                        if let Some(tcs) = msg.get("tool_calls") {
                            if let Ok(parsed) = serde_json::from_value::<
                                Vec<crate::llm::openai_compat::ApiToolCall>,
                            >(tcs.clone())
                            {
                                for tc in parsed {
                                    let args = serde_json::from_str(&tc.function.arguments)
                                        .unwrap_or_else(|_| {
                                            serde_json::Value::String(tc.function.arguments.clone())
                                        });
                                    tool_calls.push(crate::agent::tools::ToolCall {
                                        name: tc.function.name,
                                        arguments: args,
                                        id: tc.id,
                                    });
                                }
                            }
                        }
                    }
                }
            }
        }
        tool_calls
    }

    pub async fn execute_with_result(
        &self,
        command: AgentCommand,
    ) -> Result<CommandResult, DomainError> {
        match command {
            AgentCommand::ExecuteTool { tool_call } => {
                let (result, elapsed) = self.execute_tool_call(tool_call, None).await;
                Ok(CommandResult::ToolExecution { result, elapsed })
            }
            AgentCommand::CompleteChat {
                messages,
                tools: tool_schemas,
            } => {
                let event_bus = self.event_bus.clone();
                let llm = self.llm.clone();
                let (tx, mut rx) = mpsc::channel::<StreamEvent>(64);

                tokio::spawn(async move {
                    match llm.chat_complete_stream(messages, tool_schemas, tx).await {
                        Ok(()) => {}
                        Err(e) => {
                            let _ = event_bus.publish(AppEvent::Domain(
                                DomainEvent::ErrorOccurred(e.to_string()),
                            ));
                        }
                    }
                });

                let mut tool_calls: Vec<crate::agent::tools::ToolCall> = Vec::new();
                let mut finish_reason: Option<String> = None;
                while let Some(stream_event) = rx.recv().await {
                    match stream_event {
                        StreamEvent::Chunk(chunk) => {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::MessageChunk(chunk)));
                        }
                        StreamEvent::Done(content) => {
                            tool_calls = Self::parse_tool_calls(&content);
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::MessageDone(content)));
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                            break;
                        }
                        StreamEvent::Stop(content, reason) => {
                            tool_calls = Self::parse_tool_calls(&content);
                            finish_reason = Some(reason.clone());
                            let _ = self.event_bus.publish(AppEvent::Domain(
                                DomainEvent::MessageStop { content, reason },
                            ));
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::AgentTurnComplete));
                            break;
                        }
                        StreamEvent::Error(err) => {
                            let _ = self
                                .event_bus
                                .publish(AppEvent::Domain(DomainEvent::ErrorOccurred(err.clone())));
                            return Err(DomainError::Fatal(err));
                        }
                    }
                }

                Ok(CommandResult::ChatStream {
                    tool_calls,
                    finish_reason,
                })
            }
            AgentCommand::StartChat {
                input,
                session_id,
                turn_context,
            } => {
                let session = self.session_arc().await?;
                let llm = self.llm.clone();
                let storage = self.storage.clone();
                let event_bus = self.event_bus.clone();
                let security = self.security.read().await.clone();
                let config = self.config.read().await.clone();
                tokio::spawn(async move {
                    let _ = agent_orchestrator::run(
                        Kickoff::UserInput {
                            session_id,
                            input,
                            turn_context,
                        },
                        session,
                        llm,
                        storage,
                        event_bus,
                        security,
                        config,
                    )
                    .await;
                });
                Ok(CommandResult::Unit)
            }
            AgentCommand::CancelGeneration => {
                let session_arc = {
                    let guard = self.session.lock().await;
                    guard.clone()
                };
                if let Some(ref session_arc) = session_arc {
                    let mut session = session_arc.lock().await;
                    session.abort_generation();
                }
                Ok(CommandResult::Unit)
            }
            _ => {
                self.execute(command).await?;
                Ok(CommandResult::Unit)
            }
        }
    }

    pub async fn security_snapshot(&self) -> SecurityConfig {
        self.security.read().await.clone()
    }

    pub async fn update_config(&self, cfg: Config) {
        *self.config.write().await = cfg.clone();
        let mut security = self.security.write().await;
        security.allowed_commands = cfg.security.allowed_commands.clone();
        security.require_confirmation = cfg.security.require_confirmation;
        security.restrict_to_cwd = cfg.security.restrict_to_cwd;
        security.max_steps = cfg.security.max_steps;
    }

    /// Allow a tool (or an `execute_command` command base) for the current session.
    pub async fn allow_tool_for_session(&self, call: &crate::agent::tools::ToolCall) {
        let mut security = self.security.write().await;
        if call.name == "execute_command" {
            let cmd = call
                .arguments
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let cmd_base = cmd.split_whitespace().next().unwrap_or(cmd).to_string();
            if !cmd_base.is_empty()
                && !security
                    .session_allowed_commands
                    .iter()
                    .any(|c| c == &cmd_base)
            {
                security.session_allowed_commands.push(cmd_base);
            }
        } else if !security
            .session_allowed_tools
            .iter()
            .any(|t| t == &call.name)
        {
            security.session_allowed_tools.push(call.name.clone());
        }
    }

    /// Allow a command base for the current session. Returns true if it was newly added.
    pub async fn allow_session_command(&self, cmd_base: &str) -> bool {
        let mut security = self.security.write().await;
        if security
            .session_allowed_commands
            .iter()
            .any(|c| c == cmd_base)
        {
            return false;
        }
        security.session_allowed_commands.push(cmd_base.to_string());
        true
    }

    /// Remove a session-allowed command base (used to implement "allow once").
    pub async fn remove_session_command(&self, cmd_base: &str) {
        let mut security = self.security.write().await;
        if let Some(pos) = security
            .session_allowed_commands
            .iter()
            .position(|c| c == cmd_base)
        {
            security.session_allowed_commands.remove(pos);
        }
    }

    pub fn tools(&self) -> Arc<ToolRegistry> {
        self.tools.clone()
    }

    /// Tools whose output is worth compressing before sending to the model.
    fn is_compressible_tool(name: &str) -> bool {
        matches!(
            name,
            "execute_command" | "git_log" | "git_status" | "file_diff"
        )
    }
}

/// Parse the `"EXIT_CODE:{n}\nSTDOUT:\n...\n\nSTDERR:\n..."` format produced by
/// `ShellTool` into (stdout, stderr, exit_code). Handles both the new format
/// (with EXIT_CODE prefix) and the legacy format (without) gracefully.
fn split_stdout_stderr(result: &str) -> (String, String, Option<i32>) {
    let (exit_code, rest) = if let Some(after) = result.strip_prefix("EXIT_CODE:") {
        let newline = after.find('\n').unwrap_or(after.len());
        let code: Option<i32> = after[..newline].parse().ok();
        (code, &after[newline.min(after.len())..])
    } else {
        (None, result)
    };

    // Strip leading newline left after EXIT_CODE line.
    let rest = rest.strip_prefix('\n').unwrap_or(rest);

    if let Some(stderr_pos) = rest.find("\n\nSTDERR:\n") {
        let stdout = rest
            .strip_prefix("STDOUT:\n")
            .unwrap_or(rest)
            .get(..stderr_pos.saturating_sub("STDOUT:\n".len()))
            .unwrap_or("")
            .to_string();
        let stderr = rest[stderr_pos + "\n\nSTDERR:\n".len()..].to_string();
        (stdout, stderr, exit_code)
    } else {
        (rest.to_string(), String::new(), exit_code)
    }
}

#[cfg(test)]
#[path = "bus_commands_tests/mod.rs"]
mod tests;
