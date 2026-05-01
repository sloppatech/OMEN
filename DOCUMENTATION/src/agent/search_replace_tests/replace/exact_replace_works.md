## exact_replace_works

**Syntax:**
```rs
fn exact_replace_works()
```

**Description:**
This unit test verifies that the `flexible_search_replace` function correctly performs an exact string replacement when the search term is found within the input text. It ensures that the specific substring "b\n" is replaced with "B\n" while preserving the rest of the content structure.

**Parameters:**
None (Unit Test)

**Returns:**
None (Test Assertion)

**Example:**
```rs
// Original: "a\nb\nc\n"
// Search:   "b\n"
// Replace:  "B\n"
// Result:   "a\nB\nc\n"
fn exact_replace_works() {
    let original = "a\nb\nc\n";
    let search = "b\n";
    let replace = "B\n";
    let out = flexible_search_replace(original, search, replace, true, 0.9)
        .unwrap()
        .unwrap();
    assert_eq!(out, "a\nB\nc\n");
}
```
