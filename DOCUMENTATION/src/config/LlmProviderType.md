## LlmProviderType

**Syntax:**
```rs
pub enum LlmProviderType {
    #[default] LmStudio,
    Vllm,
    Hosted,
}
```

**Description:**
Defines the supported Large Language Model (LLM) backend providers and their API capabilities. This enumeration determines whether the system can manage model lifecycle (load/unload) or if it only supports standard OpenAI-compatible inference endpoints.

**Parameters:**
- `LmStudio` — The default provider; exposes the model management API for loading and unloading models locally.
- `Vllm` — Targets vLLM servers which support standard OpenAI-compat APIs but do not allow dynamic model loading/unloading; all listed models are actively served.
- `Hosted` — Represents any other hosted OpenAI-compatible API (e.g., RunPod serverless) with behavior identical to `vLLm`: no model management supported, only inference on ready models.

**Returns:**
None (This is an enumeration type).

**Example:**
```rs
// Selecting the default provider
let provider: LlmProviderType = Default::default(); // Resolves to LmStudio

// Explicit usage for a hosted service
if matches!(provider, LlmProviderType::Hosted) {
    println!("Using external inference endpoint.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
<!-- OMEN:SEE_ALSO:END -->
