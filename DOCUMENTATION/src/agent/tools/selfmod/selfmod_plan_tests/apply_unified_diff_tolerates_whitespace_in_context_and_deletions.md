## apply_unified_diff_tolerates_whitespace_in_context_and_deletions

**Syntax:**
```rs
fn apply_unified_diff_tolerates_whitespace_in_context_and_deletions() -> ()
```

**Description:**
This test function verifies that the `apply_unified_diff` logic correctly handles unified diffs containing trailing whitespace in context and deletion lines. It ensures that model-generated diffs with inconsistent spacing do not cause application failures when the target code matches the logical content despite formatting differences.

**Parameters:**
None (Test case entry point).

**Example:**
```rs
// Demonstrates handling of trailing spaces in diff context/deletions
fn apply_unified_diff_tolerates_whitespace_in_context_and_deletions() {
    let old = "fn foo() {\n    let x = 1;\n    let y = 2;\n}\n";
    let diff = "@@ -1,4 +1,4 @@\n fn foo() {  \n-    let x = 1;  \n+    let x = 99;\n     let y = 2;\n }\n";
    let result = apply_unified_diff("test.rs", old, diff).unwrap();
    assert_eq!(result, "fn foo() {\n    let x = 99;\n    let y = 2;\n}\n");
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_offset](apply_unified_diff_tolerates_offset.md)
- [selfmod_plan_accepts_unified_diff_instead_of_full_content](selfmod_plan_accepts_unified_diff_instead_of_full_content.md)
- [selfmod_plan_prefers_unified_diff_over_new_content_when_both_present](selfmod_plan_prefers_unified_diff_over_new_content_when_both_present.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
- [selfmod_plan_rejects_noop_change](selfmod_plan_rejects_noop_change.md)
<!-- OMEN:SEE_ALSO:END -->
