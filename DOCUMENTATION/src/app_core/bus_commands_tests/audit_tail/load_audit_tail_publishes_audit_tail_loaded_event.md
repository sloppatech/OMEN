## load_audit_tail_publishes_audit_tail_loaded_event

**Syntax:**
```rs
async fn load_audit_tail_publishes_audit_tail_loaded_event();
```

**Description:**
This test function verifies that executing the `LoadAuditTail` command successfully publishes an `AuditTailLoaded` event containing the expected audit log lines to the event bus.

**Parameters:**
None (Test function).

**Example:**
```rs
// Usage within a test suite context:
let (bus, event_bus, _llm, _storage, _indexer, _health) = make_bus_with_health_logs(lines);
let mut rx = event_bus.subscribe();

bus.execute(AgentCommand::LoadAuditTail { max_lines: 200 })
    .await
    .unwrap();

// Verify the event was received and contains data
let e = rx.try_recv().unwrap();
assert!(matches!(e, AppEvent::System(SystemEvent::AuditTailLoaded { ref lines }) if lines.len() == expected_count));
```
