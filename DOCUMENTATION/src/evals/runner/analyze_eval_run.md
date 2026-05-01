## analyze_eval_run

**Syntax:**
```rs
pub async fn analyze_eval_run(eval_id: EvalId, run_id: &str) -> Result<EvalAnalysis>
```

**Description:**
Processes a completed evaluation run by parsing its result file, generating an analysis report, and updating the global latest run pointer.

**Parameters:**
- `eval_id` — The unique identifier for the evaluation task.
- `run_id` — A string slice identifying the specific execution instance of the evaluation.

**Returns:**
A `Result` containing the generated `EvalAnalysis` on success, or an error if file I/O or deserialization fails.

**Example:**
```rs
let analysis = analyze_eval_run(eval_id, "run_001").await?;
println!("Analysis completed: {:?}", analysis);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [run_eval](run_eval.md)
<!-- OMEN:SEE_ALSO:END -->
