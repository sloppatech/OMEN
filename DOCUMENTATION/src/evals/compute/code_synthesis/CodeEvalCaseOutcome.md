## CodeEvalCaseOutcome

**Syntax:**
```rs
struct CodeEvalCaseOutcome {
    passed: bool,
    failure: Option<String>,
    plan_check_passed: Option<bool>,
    apply_check_passed: Option<bool>,
    rollback_integrity_passed: Option<bool>,
    compile_success_passed: Option<bool>,
    targeted_test_passed: Option<bool>,
}
```

**Description:**
Represents the detailed results of an individual code synthesis evaluation case, tracking success status and specific verification stages.

**Parameters:**
- `passed` — Indicates if the overall evaluation was successful.
- `failure` — An optional error message describing why the evaluation failed.
- `plan_check_passed` — Result of the initial plan validation step.
- `apply_check_passed` — Result of the code application phase.
- `rollback_integrity_passed` — Indicates if system integrity was maintained during a rollback operation.
- `compile_success_passed` — Whether the synthesized code successfully passed compilation.
- `targeted_test_passed` — Result of specific targeted test execution.

**Example:**
```rs
let outcome = CodeEvalCaseOutcome {
    passed: false,
    failure: Some("Compilation error at line 10".to_string()),
    plan_check_passed: Some(true),
    apply_check_passed: Some(true),
    rollback_integrity_passed: Some(true),
    compile_success_passed: Some(false),
    targeted_test_passed: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_103_code_synthesis_correctness](compute_eval_103_code_synthesis_correctness.md)
- [Counters](Counters.md)
- [code_eval_valid_apply_case](code_eval_valid_apply_case.md)
- [code_eval_broken_apply_case](code_eval_broken_apply_case.md)
- [code_eval_noop_plan_case](code_eval_noop_plan_case.md)
- [code_eval_unbalanced_braces_case](code_eval_unbalanced_braces_case.md)
- [code_eval_stale_plan_case](code_eval_stale_plan_case.md)
- [code_eval_search_replace_case](code_eval_search_replace_case.md)
<!-- OMEN:SEE_ALSO:END -->
