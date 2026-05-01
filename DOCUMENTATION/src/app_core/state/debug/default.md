## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Implements the `Default` trait for this state struct, initializing internal fields to safe defaults.

**Returns:**
A new instance with an empty output buffer, scroll position set to 0, and autoscroll enabled.

**Example:**
```rs
let debug_state = Default::default();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [DebugState](DebugState.md)
- [cap_output](cap_output.md)
- [append](append.md)
<!-- OMEN:SEE_ALSO:END -->
