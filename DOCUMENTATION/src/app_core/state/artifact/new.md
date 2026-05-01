## new

**Syntax:**
```rs
pub fn new() -> Self;
```

**Description:**
Creates a new instance of the type by initializing all fields to their default values via the `Default` trait implementation.

**Returns:**
A newly constructed instance with default state initialized.

**Example:**
```rs
let artifact = Artifact::new();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [ArtifactState](ArtifactState.md)
- [clear](clear.md)
<!-- OMEN:SEE_ALSO:END -->
