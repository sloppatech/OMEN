## UIModelState

**Syntax:**
```rs
pub struct UIModelState {
    loaded_id: Option<String>,
    available: Vec<String>,
    declined_load: bool,
    pending_change: Option<String>,
    unload_confirm_index: usize,
    generating_since: Option<Instant>,
    pending_chunk_count: usize,
    last_toks_per_sec: Option<f32>,
}
```

**Description:**
Holds the runtime state of the UI model manager, tracking loaded files, available options, and generation metrics. It also manages user interaction flags for load declines, unconfirmed changes, and chunk processing status.

**Parameters:**
- `loaded_id` — The unique identifier (ID) of the currently loaded model, or `None` if no model is active.
- `available` — A list of string identifiers representing all models currently available to be loaded.
- `declined_load` — A flag indicating whether a previous load request was declined by the user.
- `pending_change` — An identifier for a model that has been selected but not yet confirmed or applied, or `None`.
- `unload_confirm_index` — The index of a specific item in the list awaiting user confirmation before unloading.
- `generating_since` — A timestamp (`Instant`) marking when the current generation task started, if active; otherwise `None`.
- `pending_chunk_count` — The number of data chunks waiting to be processed or generated.
- `last_toks_per_sec` — The measured text generation speed (tokens per second) from the last update cycle, or `None`.

**Example:**
```rs
// Initialize a fresh state with no active model
let mut state = UIModelState {
    loaded_id: None,
    available: vec!["model_a".to_string(), "model_b".to_string()],
    declined_load: false,
    pending_change: None,
    unload_confirm_index: 0,
    generating_since: None,
    pending_chunk_count: 0,
    last_toks_per_sec: Some(45.2),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [start_generating](start_generating.md)
- [stop_generating](stop_generating.md)
- [increment_chunks](increment_chunks.md)
- [calculate_toks_per_sec](calculate_toks_per_sec.md)
<!-- OMEN:SEE_ALSO:END -->
