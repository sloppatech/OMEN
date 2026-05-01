## new

**Syntax:**
```rs
fn new(responses: Vec<Value>) -> Self
```

**Description:**
Constructs a new instance initialized with the provided response history and empty tracking vectors for tool names and temperatures, using mutexes for thread safety.

**Parameters:**
- `responses` — The initial vector of values to store in the response tracker.

**Returns:**
A fully constructed instance configured with the given responses and protected state variables.

**Example:**
```rs
// Initialize with test data
let instance = SomeStruct::new(vec![Value::Null]);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [sampling_temperature](sampling_temperature.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
