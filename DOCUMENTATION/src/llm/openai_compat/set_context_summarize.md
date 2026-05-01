## set_context_summarize

**Syntax:**
```rs
pub fn set_context_summarize(&self, enabled: bool)
```

**Description:**
Enables or disables context summarization within the LLM configuration state.

**Parameters:**
- `enabled` — Boolean flag; true enables summarization, false disables it.

**Example:**
```rs
// Enable context summarization
lm_ctx.set_context_summarize(true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
