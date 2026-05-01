## SessionInfo

**Syntax:**
```rs
pub struct SessionInfo {
    pub id: String,
    pub model: String,
    pub created_at: DateTime<Utc>,
    pub name: Option<String>,
}
```

**Description:**
Represents the metadata for a single session within the application state. It stores unique identifiers, model references, creation timestamps, and optional user-defined names.

**Parameters:**
- `id` — The unique identifier string for this session.
- `model` — The name of the AI model associated with this session.
- `created_at` — The UTC timestamp when the session was created.
- `name` — An optional custom name provided by the user; may be absent (`None`).

**Returns:**
N/A (This is a struct definition, not a function).

**Example:**
```rs
let info = SessionInfo {
    id: "sess_123".to_string(),
    model: "gpt-4o".to_string(),
    created_at: Utc::now(),
    name: Some("Project Alpha".to_string()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionListState](SessionListState.md)
- [default](default.md)
- [new](new.md)
- [close_dialog](close_dialog.md)
- [refresh_marked](refresh_marked.md)
- [mark_all](mark_all.md)
- [unmark_all](unmark_all.md)
- [toggle_mark](toggle_mark.md)
<!-- OMEN:SEE_ALSO:END -->
