## CodebaseIndexTool

**Syntax:**
```rs
pub struct CodebaseIndexTool {
    pub event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
}
```

**Description:**
Represents the core tool responsible for managing codebase indexing operations via an optional event bus.

**Example:**
```rs
let tool = CodebaseIndexTool {
    event_bus: Some(Arc::new(EventBus::new())),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
