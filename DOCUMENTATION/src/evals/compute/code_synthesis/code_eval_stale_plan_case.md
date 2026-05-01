## code_eval_stale_plan_case

**Syntax:**
```rs
async fn code_eval_stale_plan_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome>
```

**Description:**
Tests whether the self-modification tool correctly identifies and rejects a plan that has become stale due to external changes to the target file. It verifies that the tool detects the version mismatch and prevents an out-of-date plan from overwriting newer file contents.

**Parameters:**
- `sec` — A reference to the `SecurityConfig` used to govern the execution environment and permissions for the evaluation.

**Returns:**
A `Result` containing a `CodeEvalCaseOutcome` which tracks if the stale plan was rejected, if the error message contained the expected "stale plan" notification, and if the file integrity remained intact.

**Example:**
```rs
let sec_config = SecurityConfig::default();
let outcome = code_eval_stale_plan_case(&sec_config).await?;

if outcome.passed {
    println!("Stale plan detection test passed.");
} else {
    eprintln!("Stale plan detection test failed: {:?}", outcome.failure);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeEvalCaseOutcome](CodeEvalCaseOutcome.md)
- [tmp_sqlite_eval_config](tmp_sqlite_eval_config.md)
- [make_temp_eval_crate](make_temp_eval_crate.md)
- [insert_selfmod_plan](insert_selfmod_plan.md)
- [compute_eval_103_code_synthesis_correctness](compute_eval_103_code_synthesis_correctness.md)
- [Counters](Counters.md)
- [code_eval_valid_apply_case](code_eval_valid_apply_case.md)
- [code_eval_broken_apply_case](code_eval_broken_apply_case.md)
<!-- OMEN:SEE_ALSO:END -->
