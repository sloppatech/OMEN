## EvalCache

**Syntax:**
```rs
pub(crate) struct EvalCache {
    last_loaded_at: Option<Instant>,
    last_show_health: bool,
    dirty: bool,
    ptr: Option<LatestEvalPointer>,
    result: Option<EvalResult>,
    analysis: Option<EvalAnalysis>,
}
```

**Description:**
Internal cache structure for storing evaluation state, including timestamps, modification flags, and cached results.

**Parameters:**
- `last_loaded_at` — Timestamp when the cache was last loaded or refreshed.
- `last_show_health` — Flag indicating if health status was previously displayed.
- `dirty` — Boolean flag indicating whether the cache has unsaved changes.
- `ptr` — Optional pointer to the latest evaluation position.
- `result` — Cached evaluation result data.
- `analysis` — Cached analysis data associated with the evaluation.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [should_reload](should_reload.md)
- [mark_dirty](mark_dirty.md)
- [sync_latest_eval](sync_latest_eval.md)
<!-- OMEN:SEE_ALSO:END -->
