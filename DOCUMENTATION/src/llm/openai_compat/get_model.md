## get_model

**Syntax:**
```rs
pub fn get_model(&self) -> String
```

**Description:**
Retrieves the currently configured model identifier from the internal configuration lock.

**Returns:**
A `String` containing the name or path of the loaded LLM model.

**Example:**
```rs
let current = lm_instance.get_model();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
