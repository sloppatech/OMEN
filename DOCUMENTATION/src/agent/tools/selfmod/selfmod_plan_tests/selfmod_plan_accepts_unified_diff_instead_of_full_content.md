## selfmod_plan_accepts_unified_diff_instead_of_full_content

**Syntax:**
```rs
async fn selfmod_plan_accepts_unified_diff_instead_of_full_content()
```

**Description:**
This test verifies that the `SelfModPlanTool` correctly processes a plan where file changes are specified using a unified diff string rather than full content strings. It ensures the tool can parse the diff and generate a valid execution plan for the specified modifications.

**Parameters:**
- *None* (This is an async unit test function).

**Returns:**
- *None* (Test functions do not return values; they assert internal state or output).

**Example:**
```rs
// Minimal usage context from the test logic:
let diff = selfmod_unified_diff_text(&file_path_str, &old_content, &new_content, 3);

let plan_result = SelfModPlanTool.execute(
    json!({
        "intent": { "what": "diff change", "why": "test", "risks": "low" },
        "changes": [{ "path": file_path_str, "unified_diff": diff }],
        "impact": { "max_depth": 0, "max_nodes": 10 }
    }),
    &security_config,
    &db_config,
).await;

assert!(plan_result.contains("Selfmod plan created:"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_whitespace_in_context_and_deletions](apply_unified_diff_tolerates_whitespace_in_context_and_deletions.md)
- [apply_unified_diff_tolerates_offset](apply_unified_diff_tolerates_offset.md)
- [selfmod_plan_prefers_unified_diff_over_new_content_when_both_present](selfmod_plan_prefers_unified_diff_over_new_content_when_both_present.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
- [selfmod_plan_rejects_noop_change](selfmod_plan_rejects_noop_change.md)
<!-- OMEN:SEE_ALSO:END -->
