## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the configuration struct with standard default values for Qdrant connection settings, embedding parameters, and timeout limits.

**Parameters:**
None

**Returns:**
A fully initialized configuration struct where `enabled` is false, network endpoints point to localhost, and collection/embedding model names are set to their defaults.

**Example:**
```rs
let config = MyConfig::default();
// config.enabled == false
// config.qdrant_url == "http://localhost:6333"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
- [default](default_8.md)
<!-- OMEN:SEE_ALSO:END -->
