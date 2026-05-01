## chat_request_serializes_stop_sequences

**Syntax:**
```rs
fn chat_request_serializes_stop_sequences()
```

**Description:**
Verifies that the `stop` field in a `ChatRequest` object is correctly serialized into a JSON array of strings.

**Example:**
```rs
// Validates that stop sequences are preserved during JSON serialization
let request = ChatRequest {
    stop: vec!["<end>".to_string()],
    ..Default::default()
};
let body = serde_json::to_value(request).unwrap();
assert_eq!(body["stop"], serde_json::json!(["<end>"]));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [chat_request_omits_empty_stop_sequences](chat_request_omits_empty_stop_sequences.md)
<!-- OMEN:SEE_ALSO:END -->
