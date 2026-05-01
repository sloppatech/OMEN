## mark_dirty

**Syntax:**
```rs
pub(crate) fn mark_dirty(app: &mut App)
```

**Description:**
Marks the evaluation cache within the application state as dirty to indicate that pending changes require processing or persistence.

**Parameters:**
- `app` — A mutable reference to the application instance containing the evaluation cache state.

**Example:**
```rs
// Mark the current app's eval_cache as dirty
mark_dirty(&mut app);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalCache](EvalCache.md)
- [should_reload](should_reload.md)
- [sync_latest_eval](sync_latest_eval.md)
<!-- OMEN:SEE_ALSO:END -->
