## tmp_sqlite_eval_config

**Syntax:**
```rs
fn tmp_sqlite_eval_config(label: &str) -> Config
```

**Description:**
Initializes a configuration object configured to use an SQLite storage backend with a uniquely named temporary database file.

**Parameters:**
- `label` — A string slice used as a prefix for the generated temporary database filename.

**Returns:**
A `Config` instance containing the path to the newly created SQLite database in the system's temporary directory.

**Example:**
```rs
let config = tmp_sqlite_eval_config("code_synth_test");
// Creates a database path similar to: /tmp/omen_eval_code_synth_test_uuid.db
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_103_code_synthesis_correctness](compute_eval_103_code_synthesis_correctness.md)
- [Counters](Counters.md)
- [CodeEvalCaseOutcome](CodeEvalCaseOutcome.md)
- [code_eval_valid_apply_case](code_eval_valid_apply_case.md)
- [code_eval_broken_apply_case](code_eval_broken_apply_case.md)
- [code_eval_noop_plan_case](code_eval_noop_plan_case.md)
- [code_eval_unbalanced_braces_case](code_eval_unbalanced_braces_case.md)
- [code_eval_stale_plan_case](code_eval_stale_plan_case.md)
<!-- OMEN:SEE_ALSO:END -->
