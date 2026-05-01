## model_load_body

**Syntax:**
```rs
fn model_load_body(model_id: &str, load_config: &LlmResolvedLoadConfig) -> serde_json::Value
```

**Description:**
Constructs a JSON payload containing the model identifier and resolved loading configuration. It always includes mandatory fields and conditionally appends optional tuning parameters when present in the configuration.

**Parameters:**
- `model_id` — The string identifier of the model to be loaded.
- `load_config` — A reference to the resolved load configuration containing context length, KV cache offloading settings, and optional tuning flags.

**Returns:**
A `serde_json::Value` object representing the constructed model loading parameters.

**Example:**
```rs
let payload = model_load_body("llama-3-8b", &resolved_config);
let json_bytes = serde_json::to_vec(&payload).unwrap();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
- [OpenAiCompatClient](OpenAiCompatClient.md)
- [mark_model_management_unsupported](mark_model_management_unsupported.md)
- [is_model_management_unsupported_status](is_model_management_unsupported_status.md)
- [host_has_explicit_port](host_has_explicit_port.md)
<!-- OMEN:SEE_ALSO:END -->
