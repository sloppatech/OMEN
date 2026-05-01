## get_config

**Syntax:**
```rs
pub fn get_config(&self) -> parking_lot::MutexGuard<'_, LlmConfig>
```

**Description:**
Returns a mutable lock guard to the internal `LlmConfig` instance, allowing safe concurrent access. This method locks the configuration mutex and returns a handle that must be dropped to release the lock.

**Parameters:**
None.

**Returns:**
A `MutexGuard<'_, LlmConfig>` which provides temporary exclusive access to the underlying `LlmConfig` data until the guard is dropped or goes out of scope.

**Example:**
```rs
// Safe read-only access within a block
let config = lm_instance.get_config();
println!("Model: {}", config.model_name);
// Lock automatically released here when 'config' drops
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
