## sha256_hex

**Syntax:**
```rs
fn sha256_hex(content: &str) -> String
```

**Description:**
Computes the SHA-256 hash of a given string and returns the result as a lowercase hexadecimal string.

**Parameters:**
- `content` — The input string slice to be hashed.

**Returns:**
A `String` containing the hex-encoded SHA-256 digest.

**Example:**
```rs
let hash = sha256_hex("hello");
// returns "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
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
