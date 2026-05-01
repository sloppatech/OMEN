## sync_latest_eval

**Syntax:**
```rs
pub async fn sync_latest_eval(app: &mut App)
```

**Description:**
Synchronizes the application's UI state with the latest evaluation data by loading pointers, results, and analysis only when necessary. It updates the `ui_state` fields based on the current health visibility flag and cache status to ensure the interface reflects the most recent evaluation metrics efficiently.

**Parameters:**
- `app` — A mutable reference to the application context containing the UI state, evaluation cache, and pane layout configuration.

**Returns:**
None (async void function).

**Example:**
```rs
// Called within an async handler when the health panel visibility changes or refresh is triggered
sync_latest_eval(&mut app_state).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [should_reload](should_reload.md)
- [EvalCache](EvalCache.md)
- [mark_dirty](mark_dirty.md)
<!-- OMEN:SEE_ALSO:END -->
