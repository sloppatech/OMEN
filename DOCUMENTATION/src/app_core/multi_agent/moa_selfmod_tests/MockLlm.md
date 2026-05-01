## MockLlm

**Syntax:**
```rs
struct MockLlm {
    responses: parking_lot::Mutex<VecDeque<Value>>,
    seen_tool_names: parking_lot::Mutex<Vec<Vec<String>>>,
    seen_temperatures: parking_lot::Mutex<Vec<f32>>,
}
```

**Description:**
A test utility struct that simulates an LLM by providing deterministic responses and recording observed tool names and temperatures for verification. It uses mutex-protected collections to ensure thread-safe access during multi-agent testing scenarios.

**Parameters:**
None (This is a data structure definition).

**Example:**
```rs
// Initialize the mock with pre-set responses
let mock = MockLlm {
    responses: parking_lot::Mutex::new(VecDeque::from(vec![
        Value::String("Hello".to_string())
    ])),
    seen_tool_names: parking_lot::Mutex::new(Vec::new()),
    seen_temperatures: parking_lot::Mutex::new(Vec::new()),
};

// Accessing responses safely
let mut res = mock.responses.lock();
if let Some(val) = res.pop_front() {
    println!("{}", val);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
