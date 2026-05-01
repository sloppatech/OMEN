## default

**Syntax:**
```rs
fn default() -> Self;
```

**Description:**
Implements the Default trait for Focus, returning Input as the default state value.

**Returns:**
Returns a new Focus instance initialized to the Input variant (Focus::Input).

**Example:**
```rs
let focus = Focus::default(); // Results in Focus::Input
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Focus](Focus.md)
<!-- OMEN:SEE_ALSO:END -->
