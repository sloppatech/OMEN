## code_eval_search_replace_case

**Syntax:**
```rs
async fn code_eval_search_replace_case(sec: &SecurityConfig) -> Result<CodeEvalCaseOutcome>
```

**Description:**
Executes an evaluation case to test the agent's ability to perform code modifications using a search-and-replace strategy. The function verifies that a plan can be generated to replace specific text patterns and that the resulting changes are successfully applied to the source file.

**Parameters:**
- `sec` — A reference to the `SecurityConfig` defining the security constraints for the evaluation execution.

**Returns:**
A `Result` containing a `CodeEvalCaseOutcome` indicating the success or failure of the plan generation, application, and content verification steps.

**Example:**
```rs
let sec_config = SecurityConfig::default();
let outcome = code_eval_search_replace_case(&sec_config).await?;

if outcome.passed {
    println!("Search/replace modification successful.");
} else if let Some(err) = outcome.failure {
    eprintln!("Evaluation failed: {}", err);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CodeEvalCaseOutcome](CodeEvalCaseOutcome.md)
- [tmp_sqlite_eval_config](tmp_sqlite_eval_config.md)
- [make_temp_eval_crate](make_temp_eval_crate.md)
- [compute_eval_103_code_synthesis_correctness](compute_eval_103_code_synthesis_correctness.md)
- [Counters](Counters.md)
- [code_eval_valid_apply_case](code_eval_valid_apply_case.md)
- [code_eval_broken_apply_case](code_eval_broken_apply_case.md)
- [code_eval_noop_plan_case](code_eval_noop_plan_case.md)
<!-- OMEN:SEE_ALSO:END -->
