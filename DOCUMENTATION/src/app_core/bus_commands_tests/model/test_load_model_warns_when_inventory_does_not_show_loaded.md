## test_load_model_warns_when_inventory_does_not_show_loaded

**Syntax:**
```rs
async fn test_load_model_warns_when_inventory_does_not_show_loaded()
```

**Description:**
Verifies that the system issues a warning and fails gracefully when attempting to load a model ID that does not exist in the inventory. It confirms that the LLM load attempt is made but results in an error event rather than success.

**Parameters:**
None

**Returns:**
This is a test function; it returns no value directly (returns `()`). It asserts conditions and panics if they fail.

**Example:**
```rs
// Minimal usage context within the test suite:
let res = bus.execute(AgentCommand::LoadModel {
    model_id: "non-existent-model".to_string(),
    context_length: Some(64000),
}).await;
assert!(res.is_err()); // Expects failure when inventory is missing the model
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_load_model_publishes_event](test_load_model_publishes_event.md)
- [test_load_model_is_idempotent_when_already_loaded](test_load_model_is_idempotent_when_already_loaded.md)
- [test_load_model_dedupes_concurrent_requests](test_load_model_dedupes_concurrent_requests.md)
- [test_unload_model_publishes_event](test_unload_model_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
