## ArtifactState

**Syntax:**
```rs
pub struct ArtifactState {
    pub active: Option<Artifact>,
    pub last_width: u16,
    pub last_height: u16,
}
```

**Description:**
Represents the current state of an artifact, tracking its activation status and previous display dimensions.

**Example:**
```rs
let state = ArtifactState {
    active: Some(my_artifact),
    last_width: 800,
    last_height: 600,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [new](new.md)
- [clear](clear.md)
<!-- OMEN:SEE_ALSO:END -->
