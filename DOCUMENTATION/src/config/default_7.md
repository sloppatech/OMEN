## default

**Syntax:**
```rs
fn default() -> Self {
    Self::Sqlite
}
```

**Description:**
Implements the Default trait for this configuration type, returning a Sqlite-based instance as the default value.

**Returns:**
A new `Self` instance configured with SQLite settings.

**Example:**
```rs
let config = MyConfig::default();
// Equivalent to: let config = MyConfig::Sqlite;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_8.md)
- [default](default_9.md)
<!-- OMEN:SEE_ALSO:END -->
