## run_eval

**Syntax:**
```rs
pub async fn run_eval(
    eval_id: EvalId,
    config: &Config,
    opts: RunEvalOptions,
) -> Result<(EvalResult, Option<EvalAnalysis>, bool)>
```

**Description:**
Executes a specific evaluation by computing results, persisting logs and artifacts to disk, and optionally generating an automated analysis. It manages the entire lifecycle of a run, including configuration snapshotting, directory management, and audit logging.

**Parameters:**
- `eval_id` — The unique identifier for the evaluation to be executed.
- `config` — A reference to the global configuration containing LLM settings and environment parameters.
- `opts` — Configuration options controlling execution behavior, such as whether to perform analysis or update the latest run pointer.

**Returns:**
A `Result` containing a tuple of:
- `EvalResult`: The detailed outcome of the evaluation (score, pass/fail status, and metrics).
- `Option<EvalAnalysis>`: An optional analysis object if requested via `opts`.
- `bool`: A status flag indicating whether the run met all execution criteria (e.g., passed strict mode checks).

**Example:**
```rs
let opts = RunEvalOptions {
    analyze: true,
    update_latest_pointer: true,
    ..Default::default()
};

let (result, analysis, success) = run_eval(eval_id, &config, opts).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [analyze_eval_run](analyze_eval_run.md)
<!-- OMEN:SEE_ALSO:END -->
