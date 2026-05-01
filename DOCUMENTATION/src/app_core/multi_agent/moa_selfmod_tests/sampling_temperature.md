## sampling_temperature

**Syntax:**
```rs
fn sampling_temperature(&self) -> Option<f32>
```

**Description:**  
Returns an optional temperature value used to control probabilistic sampling behavior in multi-agent systems. Currently fixed at 0.7 but extensible for dynamic configuration or disabling via `None`.

**Returns:**  
`Option<f32>` containing the current temperature setting (e.g., `Some(0.7)`) or `None` to disable temperature-based sampling adjustments.

**Example:**
```rs
// Safely handle optional temperature value
if let Some(temp) = self.sampling_temperature() {
    // Apply temperature scaling to sampling logic
} else {
    // Skip temperature-dependent sampling
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MockLlm](MockLlm.md)
- [new](new.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
- [chat_complete_with_sampling](chat_complete_with_sampling.md)
- [chat_complete_stream](chat_complete_stream.md)
- [embeddings](embeddings.md)
<!-- OMEN:SEE_ALSO:END -->
