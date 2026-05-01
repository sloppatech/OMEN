## app_core_ui_imports_are_restricted

**Syntax:**
```rs
fn app_core_ui_imports_are_restricted()
```

**Description:**
This test function enforces Phase 5 layering rules by ensuring `app_core` does not import UI shell types from the `ui` module, except for a strict allowlist of stable surgical structs. It scans all `.rs` files in `src/app_core` and panics if any imports violate the defined coupling restrictions.

**Parameters:**
None

**Returns:**
This function returns nothing; it terminates execution via panic if violations are detected.

**Example:**
```rs
// Usage within a test suite to validate layering rules:
#[test]
fn enforce_layer_purity() {
    app_core_ui_imports_are_restricted();
}
```
