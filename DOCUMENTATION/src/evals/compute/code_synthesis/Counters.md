## Counters

**Syntax:**
```rs
struct Counters {
    cases_total: usize,
    cases_passed: usize,
    plan_checks_total: usize,
    plan_checks_passed: usize,
    apply_checks_total: usize,
    apply_checks_passed: usize,
    rollback_checks_total: usize,
    rollback_checks_passed: usize,
    compile_checks_total: usize,
    compile_checks_passed: usize,
    targeted_checks_total: usize,
    targeted_checks_passed: usize,
}
```

**Description:**
Tracks the success and total counts for various evaluation stages including test cases, planning, application, rollback, compilation, and targeted checks.

**Parameters:**
- `cases_total` — Total number of test cases evaluated.
- `cases_passed` — Number of test cases that passed successfully.
- `plan_checks_total` — Total number of planning verification checks performed.
- `plan_checks_passed` — Number of successful planning verification checks.
- `apply_checks_total` — Total number of application/execution checks performed.
- `apply_checks_passed` — Number of successful application/execution checks.
- `rollback_checks_total` — Total number of rollback mechanism checks performed.
- `rollback_checks_passed` — Number of successful rollback mechanism checks.
- `compile_checks_total` — Total number of compilation verification checks performed.
- `compile_checks_passed` — Number of successful compilation verification checks.
- `targeted_checks_total` — Total number of targeted evaluation checks performed.
- `targeted_checks_passed` — Number of successful targeted evaluation checks.

**Example:**
```rs
let stats = Counters {
    cases_total: 10,
    cases_passed: 8,
    plan_checks_total: 5,
    plan_checks_passed: 5,
    apply_checks_total: 5,
    apply_checks_passed: 4,
    rollback_checks_total: 2,
    rollback_checks_passed: 2,
    compile_checks_total: 5,
    compile_checks_passed: 5,
    targeted_checks_total: 3,
    targeted_checks_passed: 3,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_103_code_synthesis_correctness](compute_eval_103_code_synthesis_correctness.md)
- [CodeEvalCaseOutcome](CodeEvalCaseOutcome.md)
- [code_eval_valid_apply_case](code_eval_valid_apply_case.md)
- [code_eval_broken_apply_case](code_eval_broken_apply_case.md)
- [code_eval_noop_plan_case](code_eval_noop_plan_case.md)
- [code_eval_unbalanced_braces_case](code_eval_unbalanced_braces_case.md)
- [code_eval_stale_plan_case](code_eval_stale_plan_case.md)
- [code_eval_search_replace_case](code_eval_search_replace_case.md)
<!-- OMEN:SEE_ALSO:END -->
