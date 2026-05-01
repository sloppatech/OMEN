## weighted_mean

**Syntax:**
```rs
fn weighted_mean(parts: &[(f64, f64)]) -> f64
```

**Description:**
Calculates the weighted arithmetic mean of a collection of values and their corresponding weights.

**Parameters:**
- `parts` — A slice of tuples, where each element contains a value (`f64`) and its associated weight (`f64`).

**Returns:**
The calculated weighted mean, or `0.0` if the sum of all weights is zero.

**Example:**
```rs
let data = vec![(10.0, 1.0), (20.0, 3.0)];
let result = weighted_mean(&data); 
// result is 17.5
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval](compute_eval.md)
- [compute_eval_async](compute_eval_async.md)
- [build_tool_registry](build_tool_registry.md)
- [ratio](ratio.md)
<!-- OMEN:SEE_ALSO:END -->
