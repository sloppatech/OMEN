## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Creates a new instance of the struct with predefined configuration defaults. This function is typically used to implement the `Default` trait for the type.

**Parameters:**
None.

**Returns:**
A new instance initialized with `enabled` set to `false`, and default strategy strings defined as `"targeted_then_full"` and `"inplace"`.

**Example:**
```rs
let config = MyConfig::default();
// config.enabled is false
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
- [default](default_9.md)
<!-- OMEN:SEE_ALSO:END -->
