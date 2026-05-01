## EvalResult

**Syntax:**
```rs
pub struct EvalResult {
    pub version: String,
    pub scoring_version: String,
    pub eval_id: String,
    pub run_id: String,
    pub started_at_rfc3339: String,
    pub finished_at_rfc3339: String,
    pub code_revision: String,
    pub cwd_canonical: String,
    pub model_id: String,
    pub config_snapshot: String,
    pub notes: Option<String>,
    pub execution_mode: EvalExecutionMode,
    pub capability: String,
    pub gating: bool,
    pub passed: bool,
    pub score: f64,
    pub metrics: serde_json::Value,
    pub failures: Vec<String>,
    pub artifacts: serde_json::Value,
    pub variant: Option<serde_json::Value>,
}
```

**Description:**
Represents the complete metadata, performance metrics, and execution status of a completed evaluation run.

**Parameters:**
- `version` — The schema version of the result object.
- `scoring_version` — The version of the scoring logic applied during evaluation.
- `eval_id` — Unique identifier for the evaluation definition.
- `run_id` — Unique identifier for this specific execution instance.
- `started_at_rfc3339` — Timestamp of when the evaluation began (RFC3339 format).
- `finished_at_rfc3339` — Timestamp of when the evaluation completed (RFC3339 format).
- `code_revision` — The specific code commit or revision used for the run.
- `cwd_canonical` — The canonicalized working directory path used during execution.
- `model_id` — Identifier for the model being evaluated.
- `config_snapshot` — A serialized snapshot of the configuration used for this run.
- `notes` — Optional supplementary text or observations.
- `execution_mode` — The mode (e.g., synchronous or asynchronous) in which the evaluation was performed.
- `capability` — The specific capability being tested.
- `gating` — Indicates whether this result is used as a pass/fail gate for deployment.
- `passed` — Boolean indicating if the evaluation met its success criteria.
- `score` — The final numerical performance score.
- `metrics` — A JSON object containing arbitrary detailed performance metrics.
- `failures` — A collection of strings describing any errors or failed assertions.
- `artifacts` — A JSON object containing files or data generated during the run.
- `variant` — Optional metadata specific to a particular experimental variant.

**Example:**
```rs
let result = EvalResult {
    version: "1.0".to_string(),
    scoring_version: "2.1".to_string(),
    eval_id: "llm-reasoning-test".to_string(),
    run_id: "uuid-1234".to_string(),
    started_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
    finished_at_rfc3339: "2023-10-27T10:05:00Z".to_string(),
    code_revision: "a1b2c3d".to_string(),
    cwd_canonical: "/tmp/eval".to_string(),
    model_id: "gpt-4".to_string(),
    config_snapshot: "{}".to_string(),
    notes: Some("High latency observed".to_string()),
    execution_mode: EvalExecution_Sync, // Assuming enum variant
    capability: "logic".to_string(),
    gating: true,
    passed: true,
    score: 0.95,
    metrics: serde_json::json!({"latency_ms": 120}),
    failures: vec![],
    artifacts: serde_json::json!({}),
    variant: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
