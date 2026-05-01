## FileReadTool

**Syntax:**
```rs
pub struct FileReadTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}
```

**Description:**
Represents the file reading tool instance containing a thread-safe reference to the read operation tracker. It encapsulates state management for concurrent file access operations.

**Example:**
```rs
// Minimal instantiation example (requires valid ReadTracker context)
let _tool = FileReadTool {
    tracker: Arc::new(Mutex::new(read_tracker)),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
