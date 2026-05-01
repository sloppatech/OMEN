## FileWriteTool

**Syntax:**
```rs
pub struct FileWriteTool {
    pub tracker: Arc<parking_lot::Mutex<ReadTracker>>,
}
```

**Description:**
A tool wrapper for file write operations that maintains thread-safe access to a read tracker for monitoring file system activity.

**Parameters:**
- `tracker` — Shared mutex-guarded reference counting pointer to a ReadTracker instance for coordinating concurrent file operations

**Returns:**
N/A (struct definition only)

**Example:**
```rs
let write_tool = FileWriteTool { 
    tracker: Arc::new(parking_lot::Mutex::new(ReadTracker::new())) 
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
