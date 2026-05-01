## app_core_does_not_depend_on_app_rs_types

**Syntax:**
```rs
fn app_core_does_not_depend_on_app_rs_types()
```

**Description:**
Verifies the architectural layer purity by ensuring that source files within `src/app_core` do not import any types from the `app::` crate namespace. The function scans all Rust files in the core directory and panics if any file contains a reference to `crate::app::`.

**Parameters:**
- None

**Returns:**
This function returns nothing; it is designed to panic on failure rather than return a value.

**Example:**
```rs
// Usage within a test suite or integration check
#[test]
fn test_layer_purity() {
    app_core_does_not_depend_on_app_rs_types();
}
```
