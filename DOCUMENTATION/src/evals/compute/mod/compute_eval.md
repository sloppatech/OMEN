## compute_eval

**Syntax:**
```rs
pub fn compute_eval(eval_id: EvalId, config: &Config) -> EvalComputation
```

**Description:**
Dispatches the evaluation logic based on the provided `EvalId`. It executes specific registered computations or returns a failure status for evaluations requiring an asynchronous runner.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation to be performed.
- `config` — A reference to the configuration settings used during computation.

**Returns:**
An `EvalComputation` object containing the success status, score, metrics, and any error messages.

**Example:**
```rs
let result = compute_eval(EvalId::Exp001MenuToggle, &config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_async](compute_eval_async.md)
- [build_tool_registry](build_tool_registry.md)
- [ratio](ratio.md)
- [weighted_mean](weighted_mean.md)
<!-- OMEN:SEE_ALSO:END -->
