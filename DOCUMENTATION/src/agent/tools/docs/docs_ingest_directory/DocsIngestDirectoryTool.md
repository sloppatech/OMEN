## DocsIngestDirectoryTool

**Syntax:**
```rs
pub struct DocsIngestDirectoryTool {
    pub event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
}
```

**Description:**
A tool structure for ingesting documentation from a directory, containing an optional reference to the application's event bus.

**Parameters:**
- `event_bus` — An optional shared handle (`Arc`) to the global `EventBus` used for dispatching events during the ingestion process.

**Example:**
```rs
// Minimal usage example in Rust context
let tool = DocsIngestDirectoryTool {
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
