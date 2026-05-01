## selfmod_plan_prefers_unified_diff_over_new_content_when_both_present

**Syntax:**
```rs
async fn selfmod_plan_prefers_unified_diff_over_new_content_when_both_present()
```

**Description:**
Verifies that when a change request contains both `new_content` and `unified_diff`, the resulting SelfMod plan prioritizes the unified diff to reconstruct the file content correctly. This ensures that patch-based modifications are respected over raw content overrides in complex scenarios.

**Parameters:**
None (This is a unit test function).

**Returns:**
N/A (Test function; panics or asserts on failure rather than returning a value).

**Example:**
```rs
// Usage within the test suite:
#[tokio::test]
async fn run_prefer_diff_test() {
    selfmod_plan_prefers_unified_diff_over_new_content_when_both_present().await;
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_whitespace_in_context_and_deletions](apply_unified_diff_tolerates_whitespace_in_context_and_deletions.md)
- [apply_unified_diff_tolerates_offset](apply_unified_diff_tolerates_offset.md)
- [selfmod_plan_accepts_unified_diff_instead_of_full_content](selfmod_plan_accepts_unified_diff_instead_of_full_content.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
- [selfmod_plan_rejects_noop_change](selfmod_plan_rejects_noop_change.md)
<!-- OMEN:SEE_ALSO:END -->
