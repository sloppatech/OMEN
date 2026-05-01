## StatusBarState

**Syntax:**
```rs
pub struct StatusBarState<'a> {
    pub connected: bool,
    pub model_loaded: bool,
    pub loaded_model_id: Option<&'a str>,
    pub model_name: &'a str,
    pub host: &'a str,
    pub port: u16,
    pub show_host: bool,
    pub reasoning_mode: bool,
    pub focus: &'a str,
    pub context_tokens_used: usize,
    pub context_max: usize,
    pub context_safety_margin: usize,
    pub qdrant_healthy: Option<bool>,
    pub plan_total: usize,
    pub plan_done: usize,
    pub plan_in_progress: usize,
    pub generating: bool,
    pub generating_since: Option<Instant>,
    pub tool_name: Option<&'a str>,
    pub tool_elapsed_ms: Option<u64>,
    pub last_toks_per_sec: Option<f32>,
    pub llm_phase: Option<&'a str>,
}
```

**Description:**
Represents the complete state of the application's status bar, aggregating connection details, model information, context usage metrics, and generation progress for UI rendering.

**Parameters:**
- `connected` — Indicates if the remote host is currently connected.
- `model_loaded` — True if a model has been successfully loaded into memory.
- `loaded_model_id` — Optional identifier of the currently active model.
- `model_name` — Display name of the current model.
- `host` — Hostname or IP address of the server.
- `port` — Network port used for communication.
- `show_host` — Visibility flag for displaying host details in the status bar.
- `reasoning_mode` — True if the system is currently operating in reasoning mode.
- `focus` — Current UI focus state identifier.
- `context_tokens_used` — Number of tokens consumed from the context window.
- `context_max` — Maximum capacity of the context window.
- `context_safety_margin` — Buffer size maintained within the context limit.
- `qdrant_healthy` — Optional status indicating if the vector database (Qdrant) is healthy.
- `plan_total` — Total number of tasks in the current execution plan.
- `plan_done` — Number of completed tasks.
- `plan_in_progress` — Count of tasks currently being executed.
- `generating` — Flag indicating if token generation is active.
- `generating_since` — Timestamp marking when generation started (if applicable).
- `tool_name` — Optional name of the tool currently in use.
- `tool_elapsed_ms` — Duration the current tool has been running in milliseconds.
- `last_toks_per_sec` — Most recent token generation rate.
- `llm_phase` — Current operational phase of the Large Language Model (e.g., "Prompt", "Completion").

**Returns:**
N/A (This is a data structure used to pass state, not a function).

**Example:**
```rs
// Initialize a status bar state for a connected model in reasoning mode
let mut status = StatusBarState {
    connected: true,
    model_loaded: true,
    loaded_model_id: Some("llama-3"),
    model_name: "Llama 3",
    host: "localhost",
    port: 8080,
    show_host: true,
    reasoning_mode: true,
    focus: "input",
    context_tokens_used: 1250,
    context_max: 4096,
    context_safety_margin: 100,
    qdrant_healthy: Some(true),
    plan_total: 3,
    plan_done: 1,
    plan_in_progress: 1,
    generating: true,
    generating_since: Some(Instant::now()),
    tool_name: None,
    tool_elapsed_ms: None,
    last_toks_per_sec: Some(45.2),
    llm_phase: Some("Completion"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_status_bar](draw_status_bar.md)
- [format_elapsed](format_elapsed.md)
- [draw_status](draw_status.md)
<!-- OMEN:SEE_ALSO:END -->
