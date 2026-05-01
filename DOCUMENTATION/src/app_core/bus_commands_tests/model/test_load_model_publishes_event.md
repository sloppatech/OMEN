## test_load_model_publishes_event

**Description:**
Verifies that executing a `LoadModel` command triggers the correct sequence of system events (`ModelLoadStarted` and `ModelLoaded`) on the event bus. It also asserts that the underlying LLM state reflects the successful load operation and call count.

**Parameters:**
None (This is a unit test function).

**Example:**
```rs
// Minimal usage to verify event flow for LoadModel command
let (bus, event_bus, llm, _, _) = make_bus();
let mut rx = event_bus.subscribe();

bus.execute(AgentCommand::LoadModel {
    model_id: "test-model".to_string(),
    context_length: Some(4096),
})
.await
.unwrap();

// Verify LLM state
assert!(llm.loaded.load(Ordering::SeqCst));
assert_eq!(llm.load_calls.load(Ordering::SeqCst), 1);

// Verify events on bus
let start_event = rx.try_recv().unwrap();
match start_event {
    AppEvent::System(SystemEvent::ModelLoadStarted { model_id }) => assert_eq!(model_id, "test-model"),
    _ => panic!("Expected ModelLoadStarted event"),
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [test_load_model_is_idempotent_when_already_loaded](test_load_model_is_idempotent_when_already_loaded.md)
- [test_load_model_dedupes_concurrent_requests](test_load_model_dedupes_concurrent_requests.md)
- [test_load_model_warns_when_inventory_does_not_show_loaded](test_load_model_warns_when_inventory_does_not_show_loaded.md)
- [test_unload_model_publishes_event](test_unload_model_publishes_event.md)
<!-- OMEN:SEE_ALSO:END -->
