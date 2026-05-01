## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Returns a new `Self` instance populated with the configuration system's default values. These defaults ensure safe operation, such as enabling auto-building while disabling optional injection features by default.

**Parameters:**
None.

**Example:**
```rs
let config = Config::default();
// config.enabled is false
// config.auto_build is true
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
- [default](default_9.md)
<!-- OMEN:SEE_ALSO:END -->
