## app_event_serialization_preserves_structured_payloads

**Syntax:**
```rs
fn app_event_serialization_preserves_structured_payloads() -> ()
```

**Description:**
Verifies that serializing an `AppEvent::System` containing a complex `MoaSelectionReport` preserves the structured payload fields (such as counts and optional temperatures) when converted to JSON.

**Parameters:**
None

**Returns:**
This function returns nothing; it panics if serialization fails or if expected fields are missing from the resulting JSON structure.

**Example:**
```rs
// Minimal usage of the test logic
let event = AppEvent::System(SystemEvent::MoaSelectionCompleted {
    report: MoaSelectionReport { /* ... */ },
});
let json_value = serde_json::to_value(event).expect("serialize AppEvent");
// Verify specific fields exist and match expected values
assert_eq!(json_value.get("event").and_then(|v| v.get("MoaSelectionCompleted")), Some(&...));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SystemEvent](SystemEvent.md)
- [AppEvent](AppEvent.md)
- [DomainEvent](DomainEvent.md)
- [UIEvent](UIEvent.md)
- [category](category.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
