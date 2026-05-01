## supports_model_management

**Syntax:**
```rs
pub fn supports_model_management(&self) -> bool
```

**Description:**
Checks if the LM Studio client instance has model management capabilities enabled via its internal atomic flag.

**Returns:**
`true` if the `model_management_supported` flag is set; otherwise returns `false`.

**Example:**
```rs
let can_manage = lm_client.supports_model_management();
if can_manage {
    // Proceed with model operations
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
<!-- OMEN:SEE_ALSO:END -->
