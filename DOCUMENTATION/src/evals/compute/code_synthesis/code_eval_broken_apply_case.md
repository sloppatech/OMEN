## code_eval_broken_apply_case

**Syntax:**
```rs
async fn code_eval_broken_apply_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome>
```

**Description:**
Tests the system's ability to detect a failed self-modification attempt and verify that the source code is correctly rolled back to its original state. It specifically simulates a broken application process where validation fails, ensuring no permanent changes are applied to the crate.

**Parameters:**
- `sec` — A reference to the `SecurityConfig` used for executing the evaluation tool.

**Returns:**
A `Result` containing a `CodeEvalCaseOutcome` which indicates whether the rollback was successful and if the error was correctly identified as a "rolled back" event.

**Example:**
```rs
let config = SecurityConfig::default();
let outcome = code_eval_broken_apply_case(&config).await?;

assert!(outcome.passed);
assert!(outcome.rollback_integrity_passed.unwrap());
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
- [code_eval_noop_plan_case](code_eval_noop_plan_case.md)
<!-- OMEN:SEE_ALSO:END -->
