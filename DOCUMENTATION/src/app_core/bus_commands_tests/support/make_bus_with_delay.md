## make_bus_with_delay

**Syntax:**
```rs
pub fn make_bus_with_delay(
    load_delay_ms: u64,
    inventory_reflects_loaded: bool,
) -> (Arc<CommandBus>, Arc<EventBus>, Arc<MockLlm>, Arc<MockStorage>, Arc<MockIndexer>)
```

**Description:**
Creates a fully initialized set of mocked components for testing the command bus with configurable LLM loading delays. It returns a tuple containing the `CommandBus`, `EventBus`, and various mock services configured to simulate specific runtime behaviors.

**Parameters:**
- `load_delay_ms` — The duration in milliseconds to artificially delay the LLM's load operation.
- `inventory_reflects_loaded` — A boolean flag indicating whether the inventory state should update immediately when the LLM reports as loaded.

**Returns:**
A tuple containing:
1.  `Arc<CommandBus>` — The configured command bus instance wired to the mocks.
2.  `Arc<EventBus>` — The event bus used for internal communication within the test scope.
3.  `Arc<MockLlm>` — A mock LLM provider with configurable delays and state tracking.
4.  `Arc<MockStorage>` — A mock storage layer that records sessions and messages.
5.  `Arc<MockIndexer>` — A mock indexer to simulate indexing behavior.

**Example:**
```rs
let (bus, event_bus, llm, storage, indexer) = make_bus_with_delay(1000, true);
// Use 'bus' for testing commands with a 1-second simulated LLM load delay.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [MockLlm](MockLlm.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [tail_audit_log](tail_audit_log.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
