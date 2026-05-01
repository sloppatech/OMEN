## selfmod_plan_rejects_noop_change

**Syntax:**
```rs
async fn selfmod_plan_rejects_noop_change()
```

**Description:**
This test verifies that the `SelfModPlanTool` rejects change plans where the proposed file content is identical to the current content. It asserts that the execution fails with an error message containing "no-op" when a non-changing modification is attempted.

**Parameters:**
- None (Test function)

**Returns:**
None (Test function, panics on failure via `unwrap_err` or assertion failure).

**Example:**
```rs
// Minimal usage context: The tool receives a plan where new_content matches the existing file content.
let args = serde_json::json!({
    "intent": { "what": "noop", "why": "test" },
    "changes": [
        { "path": "/tmp/file.rs", "new_content": "fn main() {}\n" } // Matches current file
    ]
});
let err = tool.execute(args, &sec, &cfg).await.unwrap_err().to_string();
assert!(err.contains("no-op"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_whitespace_in_context_and_deletions](apply_unified_diff_tolerates_whitespace_in_context_and_deletions.md)
- [apply_unified_diff_tolerates_offset](apply_unified_diff_tolerates_offset.md)
- [selfmod_plan_accepts_unified_diff_instead_of_full_content](selfmod_plan_accepts_unified_diff_instead_of_full_content.md)
- [selfmod_plan_prefers_unified_diff_over_new_content_when_both_present](selfmod_plan_prefers_unified_diff_over_new_content_when_both_present.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
<!-- OMEN:SEE_ALSO:END -->
