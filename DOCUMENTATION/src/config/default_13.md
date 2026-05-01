## default

**Syntax:**
```rs
fn default() -> Self {
```

**Description:**
Creates a new instance of the configuration struct with predefined default values for vector database settings and chunking parameters.

**Parameters:**
None.

**Returns:**
An instance of `Self` (the configuration struct) initialized with defaults: `embed_to_vectordb` set to false, collection name "omen_docs", top-k 8, and standard character lengths.

**Example:**
```rs
let config = Config::default();
// Returns a config where embed_to_vectordb is false and vectordb_collection is "omen_docs"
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
