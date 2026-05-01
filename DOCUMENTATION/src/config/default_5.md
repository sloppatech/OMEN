## default

**Syntax:**
```rs
fn default() -> Self {
    Self { enabled: true }
}
```

**Description:**
Creates a new instance with the `enabled` field set to `true`. This is typically used for implementing the Default trait.

**Returns:**
A new instance of the config struct where `enabled` is initialized to `true`.

**Example:**
```rs
let cfg = Config::default();
assert_eq!(cfg.enabled, true);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
- [default](default_9.md)
<!-- OMEN:SEE_ALSO:END -->
