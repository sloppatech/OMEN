## stream_until_pause

**Syntax:**
```rs
async fn stream_until_pause(
    session_id: String,
    session: Arc<TokioMutex<Session>>,
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    event_bus: Arc<EventBus>,
    config: Config,
) -> Result<(), DomainError>
```

**Description:**
Manages the lifecycle of an LLM streaming session, handling prefill/decode phases, content accumulation, and proactive context management. It coordinates with the event bus to update system state and aborts or pauses execution based on tool call requirements or errors.

**Parameters:**
- `session_id` — Unique identifier for the current conversation session.
- `session` — Thread-safe reference to the active session state containing messages, tools, and context history.
- `llm` — Abstracted LLM provider used to initiate streaming requests.
- `storage` — Persistence layer interface for saving summaries and messages.
- `event_bus` — Communication channel to broadcast system events like phase changes or errors.
- `config` — Application configuration settings, including thresholds for context pressure actions.

**Returns:**
Result indicating success (`Ok(())`) or a fatal error if the session state cannot be prepared or persisted.

**Example:**
```rs
// Minimal usage within an async handler
let result = stream_until_pause(
    session_id.clone(),
    Arc::new(TokioMutex::new(session)),
    llm_provider,
    storage_repo,
    event_bus,
    config,
).await;

if let Err(e) = result {
    // Handle fatal error (e.g., context summarization failure)
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_selfmod_gating_to_allowlist](apply_selfmod_gating_to_allowlist.md)
- [Kickoff](Kickoff.md)
- [run](run.md)
<!-- OMEN:SEE_ALSO:END -->
