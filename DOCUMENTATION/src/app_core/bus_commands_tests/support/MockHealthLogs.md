## MockHealthLogs

**Syntax:**
```rs
pub struct MockHealthLogs {
    pub lines: Arc<std::sync::Mutex<Vec<crate::app_core::health_logs::AuditLogLine>>>,
}
```

**Description:**
A mock implementation of health logs used in bus command tests. It encapsulates a thread-safe collection of `AuditLogLine` entries for verification purposes during unit testing.

**Parameters:**
None (Constructor not shown in snippet; initialization typically involves creating an empty `Arc<Mutex<Vec<...>>>`).

**Returns:**
N/A

**Example:**
```rs
// Initialize the mock with a thread-safe vector of audit lines
let mock = MockHealthLogs {
    lines: Arc::new(Mutex::new(Vec::<crate::app_core::health_logs::AuditLogLine>::new())),
};

// Access logs in a test (requires locking)
let guard = mock.lines.lock().unwrap();
assert!(guard.is_empty());
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
- [load_model](load_model.md)
<!-- OMEN:SEE_ALSO:END -->
