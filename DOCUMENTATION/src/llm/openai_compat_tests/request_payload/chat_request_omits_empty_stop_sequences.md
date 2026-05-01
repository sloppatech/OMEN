## chat_request_omits_empty_stop_sequences

**Syntax:**
```rs
fn chat_request_omits_empty_stop_sequences()
```

**Description:**
Verifies that the "stop" key is omitted from the serialized JSON payload when the stop sequence vector is empty.

**Example:**
```rs
// Unit test execution
chat_request_omits_empty_stop_sequences();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [chat_request_serializes_stop_sequences](chat_request_serializes_stop_sequences.md)
<!-- OMEN:SEE_ALSO:END -->
