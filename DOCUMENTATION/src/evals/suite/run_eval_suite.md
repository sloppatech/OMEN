## run_eval_suite

**Syntax:**
```rs
pub async fn run_eval_suite(
    suite_id: SuiteId,
    config: &Config,
    opts: RunSuiteOptions,
) -> Result<EvalSuiteSummary>
```

**Description:**
Executes all evaluations defined within a specific suite, calculating an aggregate weighted score and generating a detailed execution summary. It handles individual member runs, tracks pass/fail status for required members, and optionally performs epistemic analysis.

**Parameters:**
- `suite_id` — The unique identifier of the evaluation suite to be executed.
- `config` — A reference to the global configuration used to drive the evaluation process.
- `opts` — Configuration options for the suite run, including flags for analysis and custom notes.

**Returns:**
A `Result` containing an `EvalSuiteSummary` on success, or an error if the execution fails or if `opts.strict` is enabled and a required member fails.

**Example:**
```rs
let opts = RunSuiteOptions {
    analyze: true,
    notes: Some("Regression test".to_string()),
    strict: false,
};

let summary = run_eval_suite(SuiteId::Eval104, &config, opts).await?;
println!("Suite Score: {}", summary.score);
```
