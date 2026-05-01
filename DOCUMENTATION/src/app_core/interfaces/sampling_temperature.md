## sampling_temperature

**Syntax:**
```rs
fn sampling_temperature(&self) -> Option<f32>;
```

**Description:**
Returns the current sampled temperature value if available. This default implementation in the interface always returns `None`, indicating no data is currently present.

**Parameters:**
- None (Instance method using `&self`)

**Returns:**
`Option<f32>` — The temperature reading as a 32-bit floating-point number, or `None` if no measurement has been taken yet.

**Example:**
```rs
// Check if a temperature value is available before use
if let Some(temp) = sensor.sampling_temperature() {
    println!("Current temp: {}°C", temp);
} else {
    println!("Temperature not sampled yet.");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DomainError](DomainError.md)
- [fmt](fmt.md)
- [from](from.md)
- [StreamEvent](StreamEvent.md)
- [LlmModelInfo](LlmModelInfo.md)
- [LlmProvider](LlmProvider.md)
- [supports_model_management](supports_model_management.md)
- [set_sampling_temperature](set_sampling_temperature.md)
<!-- OMEN:SEE_ALSO:END -->
