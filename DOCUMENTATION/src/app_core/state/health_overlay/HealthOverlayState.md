## HealthOverlayState

**Syntax:**
```rs
pub struct HealthOverlayState {
    pub tab: HealthTab,
    pub scroll: u16,
    pub audit_tail: Vec<AuditLogLine>,
    pub last_load_error: Option<String>,
}
```

**Description:**
Represents the persistent state of the health overlay UI component. It tracks the active tab, scroll position, recent audit logs, and any errors encountered during data loading.

**Parameters:**
- `tab` — The currently selected view or category (HealthTab) within the overlay.
- `scroll` — The current vertical scroll offset for the content area.
- `audit_tail` — A vector containing the most recent entries from the audit log history.
- `last_load_error` — An optional string describing an error that occurred during a data load operation, or None if no error exists.

**Example:**
```rs
// Initializing a new state with default values
let mut state = HealthOverlayState {
    tab: HealthTab::Overview,
    scroll: 0,
    audit_tail: Vec::new(),
    last_load_error: Some("Connection timeout".to_string()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HealthTab](HealthTab.md)
- [default](default.md)
- [tab_index](tab_index.md)
- [set_tab_index](set_tab_index.md)
<!-- OMEN:SEE_ALSO:END -->
