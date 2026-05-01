## make_bus

**Syntax:**
```rs
pub fn make_bus() -> (Arc<CommandBus>, Arc<EventBus>, Arc<MockLlm>, Arc<MockStorage>, Arc<MockIndexer>)
```

**Description:**
Creates and returns a tuple of mock infrastructure components initialized with zero delay for testing purposes. This function acts as a convenience wrapper that configures the system without artificial latency.

**Parameters:**
None.

**Returns:**
A tuple containing five `Arc`-wrapped mocks:
- `CommandBus`: The command bus instance.
- `EventBus`: The event bus instance.
- `MockLlm`: A mock Large Language Model service.
- `MockStorage`: A mock storage backend.
- `MockIndexer`: A mock data indexer.

**Example:**
```rs
let (bus, events, llm_mock, storage_mock, indexer_mock) = make_bus();
// Use the mocks in integration tests without network or DB latency.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [MockStorage](MockStorage.md)
- [MockIndexer](MockIndexer.md)
- [make_bus_with_delay](make_bus_with_delay.md)
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
<!-- OMEN:SEE_ALSO:END -->
