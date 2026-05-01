## set_sampling_temperature

**Syntax:**
```rs
fn set_sampling_temperature(&self, temperature: f32)
```

**Description:**
Sets the sampling temperature parameter for LLM text generation, which controls the randomness of model outputs. Higher values produce more diverse responses while lower values yield more deterministic results.

**Parameters:**
- `temperature` — The temperature value (f32) to set; typically between 0.0 and 1.0

**Example:**
```rs
// Set sampling temperature for more creative output
model.set_sampling_temperature(0.8);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [set_temperature](set_temperature.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [new](new.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
<!-- OMEN:SEE_ALSO:END -->
