## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the struct with standard configuration values and sensible defaults for search operations.

**Parameters:**
None

**Returns:**
A configured instance where `enabled` is false, default URLs and timeouts are set, caching is enabled by default (60s), and Jina Reader usage is active.

**Example:**
```rs
let config = MyStruct::default();
// config.enabled is now false
// config.searxng_url is "http://searxng.example.com/searxng"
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
