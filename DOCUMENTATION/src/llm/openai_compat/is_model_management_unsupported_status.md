## is_model_management_unsupported_status

**Syntax:**
```rs
fn is_model_management_unsupported_status(status: reqwest::StatusCode) -> bool
```

**Description:**
Determines whether a given HTTP status code indicates that model management operations are unsupported by the server. It specifically checks for 404 Not Found or 405 Method Not Allowed responses.

**Parameters:**
- `status` — The HTTP response status code to evaluate against known unsupported states.

**Returns:**
True if the status corresponds to an unsupported model management state; otherwise, false.

**Example:**
```rs
let is_unsupported = is_model_management_unsupported_status(response.status());
if is_unsupported {
    // Handle unsupported feature scenario
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [supports_model_management](supports_model_management.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
<!-- OMEN:SEE_ALSO:END -->
