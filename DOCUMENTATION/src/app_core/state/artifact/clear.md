## clear

**Syntax:**
```rs
pub fn clear(&mut self);
```

**Description:**
Resets the `active` state of the artifact by setting it to `None`, effectively clearing any currently active selection or operation.

**Parameters:**
- None

**Example:**
```rs
// Clears the current active artifact
artifact.clear(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ArtifactState](ArtifactState.md)
- [default](default.md)
- [new](new.md)
<!-- OMEN:SEE_ALSO:END -->
