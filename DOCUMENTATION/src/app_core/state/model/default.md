## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the model with all fields initialized to their default values. This method implements the `Default` trait, allowing for easy instantiation of a blank state object.

**Example:**
```rs
let empty_model = MyModel::default();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIModelState](UIModelState.md)
- [start_generating](start_generating.md)
- [stop_generating](stop_generating.md)
- [increment_chunks](increment_chunks.md)
- [calculate_toks_per_sec](calculate_toks_per_sec.md)
<!-- OMEN:SEE_ALSO:END -->
