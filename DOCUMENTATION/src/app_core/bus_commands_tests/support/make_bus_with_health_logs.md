## make_bus_with_health_logs

**Syntax:**
```rs
pub fn make_bus_with_health_logs(
    lines: Vec<crate::app_core::health_logs::AuditLogLine>,
) -> (
    Arc<CommandBus>,
    Arc<EventBus>,
    Arc<MockLlm>,
    Arc<MockStorage>,
    Arc<MockIndexer>,
    Arc<MockHealthLogs>,
);
```

**Description:**
Constructs a fully initialized test environment containing a `CommandBus` and various mock dependencies (LLM, Storage, Indexer) pre-configured with the provided health log entries. This function is designed for unit testing scenarios requiring isolated bus behavior verification.

**Parameters:**
- `lines` — A vector of `AuditLogLine` objects used to initialize the internal state of the mocked health logs repository.

**Returns:**
A tuple containing six shared references (`Arc`) to the created components:
1. `CommandBus` — The main command execution bus configured with the mocks and test security settings.
2. `EventBus` — An event dispatcher initialized with a buffer size of 256.
3. `MockLlm` — A mock language model service tracking load states and stream calls.
4. `MockStorage` — A mock storage backend for managing sessions and messages.
5. `MockIndexer` — A mock indexing service tracking its indexed state.
6. `MockHealthLogs` — The mocked health logs repository populated with the input lines.

**Example:**
```rs
let (bus, _event_bus, llm, storage, indexer, health) = make_bus_with_health_logs(vec![]);
// Use 'bus' to execute commands in a controlled test environment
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
