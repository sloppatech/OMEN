## acquire_gate

**Syntax:**
```rs
fn acquire_gate(&self) -> OwnedSemaphorePermit
```

**Description:**
Acquires a permit from the internal semaphore, returning an `OwnedSemaphorePermit` that must be dropped to release the gate. Panics if the semaphore has been closed and no permits are available.

**Parameters:**
- None

**Returns:**
An `OwnedSemaphorePermit` representing the acquired permission to proceed past the gate.

**Example:**
```rs
let permit = lm_instance.acquire_gate().await;
// Use resource while holding the permit
drop(permit); // Release the gate
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
