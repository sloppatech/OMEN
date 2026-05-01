## RunEvalOptions

**Syntax:**
```rs
pub struct RunEvalOptions {
    pub strict: bool,
    pub analyze: bool,
    pub notes: Option<String>,
    pub variant: Option<serde_json::Value>,
    pub update_latest_pointer: bool,
}
```

**Description:**
Defines the configuration settings and metadata used to control the behavior of an evaluation execution.

**Parameters:**
- `strict` — When true, enables strict validation mode during the evaluation process.
- `analyze` — If true, triggers an automated analysis pass following the evaluation.
- `notes` — An optional string containing supplemental information or annotations for the run.
- `variant` — An optional JSON value used to specify a particular configuration variant.
- `update_latest_pointer` — If true, updates the global pointer to reference this evaluation as the most recent.

**Example:**
```rs
let options = RunEvalOptions {
    strict: true,
    analyze: false,
    notes: Some("Testing edge cases".to_string()),
    variant: None,
    update_latest_pointer: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunSuiteOptions](RunSuiteOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
