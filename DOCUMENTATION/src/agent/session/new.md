## new

**Syntax:**
```rs
pub fn new(
    client: OpenAiCompatClient,
    system_prompt: String,
    tools: Arc<ToolRegistry>,
    active_plan: SharedPlan,
    max_steps: usize,
) -> Self;
```

**Description:**
Constructs a new `Session` instance with the provided configuration and initializes its internal state for managing conversation history, tool interactions, and execution limits.

**Parameters:**
- `client` — The `OpenAiCompatClient` used to communicate with the LLM backend.
- `system_prompt` — The initial system instruction string to be prepended to the session history.
- `tools` — An `Arc<ToolRegistry>` containing available tools for the agent to invoke.
- `active_plan` — A `SharedPlan` representing the current execution plan or task context.
- `max_steps` — The maximum number of steps allowed in a single session execution cycle.

**Returns:**
A fully initialized `Session` instance with default empty collections, zero counters, and uninitialized optional fields (e.g., `abort_handle`, `context_summary`).

**Example:**
```rs
let session = Session::new(
    client,
    "You are a helpful assistant.".to_string(),
    tool_registry.clone(),
    plan,
    50,
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Session](Session.md)
- [adopt_mcp_from](adopt_mcp_from.md)
- [context_usage](context_usage.md)
- [cancel_generation](cancel_generation.md)
- [set_structured_context_prompt](set_structured_context_prompt.md)
- [set_tool_router_prompt](set_tool_router_prompt.md)
- [abort_generation](abort_generation.md)
- [begin_user_turn](begin_user_turn.md)
<!-- OMEN:SEE_ALSO:END -->
