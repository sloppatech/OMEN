## test_load_model_is_idempotent_when_already_loaded

**Syntax:**
```rs
async fn test_load_model_is_idempotent_when_already_loaded()
```

**Description:**
Verifies that executing a `LoadModel` command when the model is already loaded does not trigger redundant loading logic. It ensures idempotency by confirming zero load calls occur while still emitting the expected sequence of system events for a successful load operation.

**Parameters:**
None (This is an async test function).

**Returns:**
This is a test function and returns `()` upon completion or panics if assertions fail.

**Example:**
```rs
// Minimal usage context within a test suite:
#[tokio::test]
async fn test_load_model_is_idempotent_when_already_loaded() {
    let (bus, event_bus, llm, _, _) = make_bus();
    // ... setup and assertions as shown in source ...
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_load_model_publishes_event](test_load_model_publishes_event.md)
- [test_load_model_dedupes_concurrent_requests](test_load_model_dedupes_concurrent_requests.md)
- [test_load_model_warns_when_inventory_does_not_show_loaded](test_load_model_warns_when_inventory_does_not_show_loaded.md)
- [test_unload_model_publishes_event](test_unload_model_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
