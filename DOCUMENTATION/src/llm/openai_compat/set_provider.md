## set_provider

**Syntax:**
```rs
pub fn set_provider(&self, provider: crate::config::LlmProviderType)
```

**Description:**
Updates the configuration with a new LLM provider and resets the `model_management_supported` runtime flag to reflect whether the new provider supports model management.

**Parameters:**
- `provider` — The new `LlmProviderType` to set in the configuration.

**Example:**
```rs
// minimal usage example
my_llm_instance.set_provider(crate::config::LlmProviderType::OpenAi);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [supports_model_management](supports_model_management.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
<!-- OMEN:SEE_ALSO:END -->
