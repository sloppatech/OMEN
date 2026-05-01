## build_tools

**Syntax:**
```rs
pub fn build_tools(
    tracker: Arc<parking_lot::Mutex<ReadTracker>>,
    context_tokens: Arc<AtomicUsize>,
    plugins_dir: Option<PathBuf>,
    plan: SharedPlan,
    event_bus: Option<Arc<EventBus>>,
) -> Vec<Box<dyn Tool>>;
```

**Description:**
Constructs and returns the complete registry of available tools for the agent system. It aggregates built-in operation tools (file, search, git) with optional plugin scripts loaded from a directory.

**Parameters:**
- `tracker` — Thread-safe read tracker used to monitor file access patterns across operations.
- `context_tokens` — Atomic counter tracking context window usage for billing or rate limiting.
- `plugins_dir` — Optional path to a directory containing custom script-based tool definitions.
- `plan` — Shared plan reference passed to planning and strategy management tools.
- `event_bus` — Event bus used for asynchronous notifications (e.g., indexing completion).

**Returns:**
A vector of boxed trait objects implementing the `Tool` interface, representing all active capabilities available to the agent.

**Example:**
```rs
let tools = build_tools(
    tracker, 
    tokens, 
    plugins_dir, 
    plan.clone(), 
    event_bus
);
// Iterate over 'tools' to register them with an LLM context or executor loop
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [cached_descriptions](cached_descriptions.md)
<!-- OMEN:SEE_ALSO:END -->
