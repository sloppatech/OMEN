## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Creates a new instance of the configuration struct with standard default values for all fields.

**Parameters:**
None

**Returns:**
A `Self` instance initialized with `enabled: true`, `embed_to_vectordb: false`, `vectordb_collection: "omen_memory_items"`, `vectordb_top_k: 8`, and `max_context_items: 4`.

**Example:**
```rs
let config = MyConfig::default();
// config.enabled is now true
// config.vectordb_top_k is now 8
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
