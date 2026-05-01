## sampling_temperature

**Syntax:**
```rs
fn sampling_temperature(&self) -> Option<f32>
```

**Description:**  
Retrieves the current temperature setting used for LLM generation sampling.

**Returns:**  
An `Option<f32>` containing the configured temperature value, or `None` if not set.

**Example:**
```rs
if let Some(temp) = llm.sampling_temperature() {
    println!("Sampling temperature: {}", temp);
} else {
    eprintln!("Temperature not configured");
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
- [host_has_explicit_port](host_has_explicit_port.md)
<!-- OMEN:SEE_ALSO:END -->
