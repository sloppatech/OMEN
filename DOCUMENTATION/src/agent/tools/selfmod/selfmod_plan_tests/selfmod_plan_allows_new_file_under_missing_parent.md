## selfmod_plan_allows_new_file_under_missing_parent

**Syntax:**
```rs
async fn selfmod_plan_allows_new_file_under_missing_parent()
```

**Description:**
Verifies that the self-modification planning tool correctly generates a plan for creating a new file when its parent directory does not yet exist.

**Example:**
```rs
SelfModPlanTool.execute(
    serde_json::json!({ "intent": { "what": "create nested file" }, "changes": [{ "path": "missing_dir/file.rs" }], "impact": { "max_depth": 0 } }),
    &sec, &cfg
).await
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
