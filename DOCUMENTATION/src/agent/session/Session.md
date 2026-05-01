## Session

**Syntax:**
```rs
pub struct Session {
    pub history: Vec<Message>,
    pub client: OpenAiCompatClient,
    pub tools: Arc<ToolRegistry>,
    pub abort_handle: Option<tokio::task::AbortHandle>,
    pub context_tokens_used: Arc<AtomicUsize>,
    // ... (internal state fields omitted for brevity)
}
```

**Description:**
Represents the active runtime state of an AI agent interaction, managing communication with the LLM client, tool execution history, and context compaction logic.

**Parameters:**
- `history` — The vector of messages exchanged during the session.
- `client` — The underlying `OpenAiCompatClient` used for model inference.
- `tools` — A shared reference to the registry containing available tools.
- `abort_handle` — Optional handle to terminate the current task asynchronously.
- `context_tokens_used` — Atomic counter tracking token consumption for context management.

**Returns:**
N/A (Struct definition only).

**Example:**
```rs
// Initialize a new session with required components
let my_session = Session {
    history: Vec::new(),
    client: OpenAiCompatClient::default(),
    tools: Arc::new(ToolRegistry::new()),
    abort_handle: None,
    context_tokens_used: Arc::new(AtomicUsize::new(0)),
    // ... initialize other fields ...
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
