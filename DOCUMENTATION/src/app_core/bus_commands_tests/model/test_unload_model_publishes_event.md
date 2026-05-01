## test_unload_model_publishes_event

**Syntax:**
```rs
async fn test_unload_model_publishes_event()
```

**Description:**
Verifies that executing an `UnloadModel` command correctly unloads the LLM and publishes a corresponding `SystemEvent::ModelUnloaded` event via the event bus.

**Parameters:**
- None (Unit test function)

**Returns:**
None (Void test execution).

**Example:**
```rs
// Minimal usage context within a test suite:
async fn test_unload_model_publishes_event() {
    let (bus, event_bus, llm, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::UnloadModel {
        model_id: "test-model".to_string(),
    })
    .await
    .unwrap();

    assert!(!llm.loaded.load(Ordering::SeqCst));

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::ModelUnloaded(name)) => assert_eq!(name, "test-model"),
        _ => panic!("Expected ModelUnloaded event"),
    }
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_load_model_publishes_event](test_load_model_publishes_event.md)
- [test_load_model_is_idempotent_when_already_loaded](test_load_model_is_idempotent_when_already_loaded.md)
- [test_load_model_dedupes_concurrent_requests](test_load_model_dedupes_concurrent_requests.md)
- [test_load_model_warns_when_inventory_does_not_show_loaded](test_load_model_warns_when_inventory_does_not_show_loaded.md)
<!-- OMEN:SEE_ALSO:END -->
