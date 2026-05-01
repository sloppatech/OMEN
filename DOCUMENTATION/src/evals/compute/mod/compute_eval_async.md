## compute_eval_async

**Syntax:**
```rs
pub(crate) async fn compute_eval_async(
    eval_id: EvalId,
    config: &Config,
) -> Result<EvalComputation>
```

**Description:**
Asynchronously dispatches and executes the specific computation logic associated with the provided evaluation ID.

**Parameters:**
- `eval_id` — The unique identifier representing the specific evaluation task to be performed.
- `config` — A reference to the configuration object containing settings required for certain evaluations.

**Returns:**
A `Result` containing the resulting `EvalComputation` or an error if the dispatch or computation fails.

**Example:**
```rs
let result = compute_eval_async(EvalId::Exp001MenuToggle, &config).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval](compute_eval.md)
- [build_tool_registry](build_tool_registry.md)
- [ratio](ratio.md)
- [weighted_mean](weighted_mean.md)
<!-- OMEN:SEE_ALSO:END -->
