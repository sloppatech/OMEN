## apply_unified_diff_tolerates_offset

**Syntax:**
```rs
fn apply_unified_diff_tolerates_offset()
```

**Description:**
Verifies that the `apply_unified_diff` function can successfully locate and apply a hunk even when the line number specified in the diff header differs from the actual location of the content within the file. This ensures robust fuzzy matching capabilities for patch application.

**Example:**
```rs
// Minimal usage example demonstrating offset tolerance
let old = "preamble\nextra\nalpha\nbeta\ngamma\n";
let diff = "@@ -1,3 +1,3 @@\n alpha\n beta\n-gamma\n+delta\n";
let result = apply_unified_diff("test.txt", old, diff).unwrap();
assert_eq!(result, "preamble\nextra\nalpha\nbeta\ndelta\n");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [tmp_sqlite_config](tmp_sqlite_config.md)
- [selfmod_plan_creates_plan_record](selfmod_plan_creates_plan_record.md)
- [apply_unified_diff_tolerates_whitespace_in_context_and_deletions](apply_unified_diff_tolerates_whitespace_in_context_and_deletions.md)
- [selfmod_plan_accepts_unified_diff_instead_of_full_content](selfmod_plan_accepts_unified_diff_instead_of_full_content.md)
- [selfmod_plan_prefers_unified_diff_over_new_content_when_both_present](selfmod_plan_prefers_unified_diff_over_new_content_when_both_present.md)
- [selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present](selfmod_plan_errors_if_unified_diff_invalid_even_if_new_content_present.md)
- [selfmod_plan_rejects_noop_change](selfmod_plan_rejects_noop_change.md)
<!-- OMEN:SEE_ALSO:END -->
