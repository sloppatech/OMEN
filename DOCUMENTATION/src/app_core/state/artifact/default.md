## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the structure with default field values. The `active` field is initialized to `None`, while dimensions default to 40x10.

**Parameters:**
- None

**Returns:**
An instance of `Self` (the implementing type) configured with initial state.

**Example:**
```rs
let config = Config::default();
// config.active is None, config.last_width is 40, config.last_height is 10
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactState](ArtifactState.md)
- [new](new.md)
- [clear](clear.md)
<!-- OMEN:SEE_ALSO:END -->
