## mark_model_management_unsupported

**Syntax:**
```rs
fn mark_model_management_unsupported(&self)
```

**Description:**  
Marks model management as unsupported by setting an internal atomic flag with relaxed ordering, indicating that related features should not be used.

**Example:**
```rs
// Mark model management as unsupported for this instance
instance.mark_model_management_unsupported();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [supports_model_management](supports_model_management.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
<!-- OMEN:SEE_ALSO:END -->
