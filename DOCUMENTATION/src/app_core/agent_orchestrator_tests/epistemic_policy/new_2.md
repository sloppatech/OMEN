## new

**Syntax:**
```rs
fn new(chunks: &[&str], verifier_response: &str) -> Self
```

**Description:**
Constructs a new instance of the structure, initializing it with provided text chunks and a verification response string.

**Parameters:**
- `chunks` — A slice of string slices representing the initial textual content to be processed.
- `verifier_response` — The string containing the output or result from an external verifier process.

**Returns:**
A newly initialized instance (`Self`) containing the provided chunks and response.

**Example:**
```rs
let chunks = &["first chunk", "second chunk"];
let response = "verification successful";
let policy_instance = Policy::new(chunks, response);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [LlmSnapshot](LlmSnapshot.md)
- [CapturingEpistemicLlm](CapturingEpistemicLlm.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_stream](chat_complete_stream.md)
<!-- OMEN:SEE_ALSO:END -->
