## set_temperature

**Syntax:**
```rs
pub fn set_temperature(&self, temperature: f32)
```

**Description:**
Sets the sampling temperature parameter for the LLM configuration stored within this instance. This value influences the randomness of generated text output.

**Parameters:**
- `temperature` — The floating-point value to assign as the generation temperature setting.

**Example:**
```rs
lm.set_temperature(0.7);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
