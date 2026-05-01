## RunSuiteOptions

**Syntax:**
```rs
pub struct RunSuiteOptions {
    pub strict: bool,
    pub analyze: bool,
    pub notes: Option<String>,
}
```

**Description:**
Defines the configuration parameters used when executing an evaluation suite.

**Parameters:**
- `strict` — If true, enables strict validation mode during execution.
- `analyze` — If true, triggers automated analysis of the results upon completion.
- `notes` — An optional string containing additional metadata or annotations for the run.

**Example:**
```rs
let options = RunSuiteOptions {
    strict: true,
    analyze: false,
    notes: Some("Regression test".to_string()),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LatestEvalPointer](LatestEvalPointer.md)
- [EvalResult](EvalResult.md)
- [EvalAnalysis](EvalAnalysis.md)
- [EvalComputation](EvalComputation.md)
- [RunEvalOptions](RunEvalOptions.md)
- [EvalSearchTrialSummary](EvalSearchTrialSummary.md)
- [EvalSearchSummary](EvalSearchSummary.md)
- [EvalSuiteMemberRunSummary](EvalSuiteMemberRunSummary.md)
<!-- OMEN:SEE_ALSO:END -->
