## compute_exp001_menu_toggle

**Syntax:**
```rs
pub(super) fn compute_exp001_menu_toggle(config: &Config) -> EvalComputation
```

**Description:**
Performs an evaluation of the security menu toggle labels by iterating through permutations of configuration settings. It verifies that the UI menu items correctly reflect the state of `require_confirmation` and `restrict_to_cwd` using the expected "[X]" or "[ ]" notation.

**Parameters:**
- `config` — A reference to the global `Config` object used to initialize the theme manager and drive security setting permutations.

**Returns:**
An `EvalComputation` structure containing the pass/fail status, a numerical score, detailed error messages for label mismatches, and aggregated metrics.

**Example:**
```rs
let config = Config::default();
let result = compute_exp001_menu_toggle(&config);

if !result.passed {
    println!("Menu toggle evaluation failed: {:?}", result.failures);
}
```
