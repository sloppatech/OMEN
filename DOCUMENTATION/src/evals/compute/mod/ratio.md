## ratio

**Syntax:**
```rs
fn ratio(numer: usize, denom: usize) -> f64
```

**Description:**
Calculates the floating-point quotient of two unsigned integers, returning 0.0 if the denominator is zero.

**Parameters:**
- `numer` — The numerator value.
- `denom` — The denominator value.

**Returns:**
A 64-bit float representing the result of the division.

**Example:**
```rs
let result = ratio(10, 4); // Returns 2.5
let safety = ratio(10, 0); // Returns 0.0
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval](compute_eval.md)
- [compute_eval_async](compute_eval_async.md)
- [build_tool_registry](build_tool_registry.md)
- [weighted_mean](weighted_mean.md)
<!-- OMEN:SEE_ALSO:END -->
