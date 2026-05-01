## should_reload

**Syntax:**
```rs
fn should_reload(&self) -> bool
```

**Description:**
Determines whether a cached item needs to be reloaded based on its dirty state or the elapsed time since it was last loaded. It returns true immediately if the item is marked as dirty, or if it has not been loaded before.

**Parameters:**
- `self` — The instance of the struct containing the evaluation status, accessed by reference to check internal fields `dirty` and `last_loaded_at`.

**Returns:**
- `true` — If the item is dirty (`dirty == true`), if it has never been loaded (`last_loaded_at` is None), or if 2 seconds have elapsed since the last load.
- `false` — If the item is clean and was loaded within the last 2 seconds.

**Example:**
```rs
// Returns true because the item has not been loaded yet (None)
let status = EvalStatus { dirty: false, last_loaded_at: None };
status.should_reload(); // true

// Returns true if sufficient time has passed
// let status = EvalStatus { dirty: false, last_loaded_at: Some(Instant::now() - Duration::from_secs(3)) };
// status.should_reload(); // true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalCache](EvalCache.md)
- [mark_dirty](mark_dirty.md)
- [sync_latest_eval](sync_latest_eval.md)
<!-- OMEN:SEE_ALSO:END -->
