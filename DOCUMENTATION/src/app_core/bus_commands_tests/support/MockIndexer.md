## MockIndexer

**Syntax:**
```rs
pub struct MockIndexer {
    pub indexed: Arc<AtomicBool>,
}
```

**Description:**
A test helper struct used within bus commands tests to simulate indexing state via a shared, thread-safe atomic boolean flag wrapped in an `Arc`.

**Example:**
```rs
let mock = MockIndexer { indexed: Arc::new(AtomicBool::new(false)) };
mock.indexed.store(true, Ordering::SeqCst);
assert!(mock.indexed.load(Ordering::SeqCst));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockHealthLogs](MockHealthLogs.md)
- [tail_audit_log](tail_audit_log.md)
- [MockLlm](MockLlm.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
