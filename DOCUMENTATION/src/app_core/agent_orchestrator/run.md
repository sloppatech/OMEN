## run

**Syntax:**
```rs
pub async fn run(
    kickoff: Kickoff,
    session: Arc<TokioMutex<Session>>,
    llm: Arc<dyn LlmProvider>,
    storage: Arc<dyn StorageRepo>,
    event_bus: Arc<EventBus>,
    security: SecurityConfig,
    config: Config,
) -> Result<(), DomainError>
```

**Description:**
Orchestrates the agent's execution flow by handling four distinct kickoff scenarios (user input, continuation, single tool result, or batch tool results), updating session state, persisting messages, and triggering a streaming generation loop until a pause condition is met.

**Parameters:**
- `kickoff` — The event type initiating this turn of the conversation (e.g., new user input, resuming a chat, or processing tool outputs).
- `session` — An atomic reference to the mutable session state, used for locking and updating context during execution.
- `llm` — The Large Language Model provider instance responsible for generating responses.
- `storage` — The repository interface used to persist conversation messages to disk or a database.
- `event_bus` — The event publication system for emitting domain and system events (e.g., chat started, tool activated).
- `security` — Configuration governing security gating, allowlists, and intent-based restrictions.
- `config` — General application configuration settings used by the context pipeline and tool router.

**Returns:**
A `Result<(), DomainError>` indicating success or a domain-specific error encountered during state updates, persistence, or streaming initialization.

**Example:**
```rs
// Example: Initiating a new user turn via the event bus (pseudo-code)
let kickoff = Kickoff::UserInput { session_id, input: "Analyze logs".to_string() };
run(kickoff, session_arc, llm_arc, storage_arc, bus_arc, security, config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [apply_selfmod_gating_to_allowlist](apply_selfmod_gating_to_allowlist.md)
- [Kickoff](Kickoff.md)
- [stream_until_pause](stream_until_pause.md)
<!-- OMEN:SEE_ALSO:END -->
