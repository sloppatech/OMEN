## SearchReplaceTool

**Syntax:**
```rs
pub struct SearchReplaceTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}
```

**Description:**
Represents a thread-safe agent tool for performing file system search and replace operations. It encapsulates state tracking via an internal mutex-guarded reference counter.

**Example:**
```rs
// Initialize the tool with a new read tracker
let tool = SearchReplaceTool {
    tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::default())),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
