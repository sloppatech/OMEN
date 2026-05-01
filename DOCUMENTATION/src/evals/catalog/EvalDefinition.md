## EvalDefinition

**Syntax:**
```rs
pub struct EvalDefinition {
    pub id: EvalId,
    pub display_name: &'static str,
    pub capability: &'static str,
    pub scoring_version: &'static str,
    pub execution_mode: EvalExecutionMode,
    pub gating: bool,
}
```

**Description:**
Defines the metadata and configuration required to identify and execute a specific evaluation within the catalog.

**Fields:**
- `id` — The unique identifier for the evaluation.
- `display_name` — A human-readable name for the evaluation.
- `capability` — The specific capability or feature being tested.
- `scoring_version` — The version string of the scoring metric used.
- `execution_mode` — The strategy used to perform the evaluation execution.
- `gating` — Indicates whether this evaluation acts as a quality gate for deployment.

**Example:**
```rs
let eval = EvalDefinition {
    id: EvalId::from("accuracy-check"),
    display_name: "Model Accuracy Test",
    capability: "text-generation",
    scoring_version: "v1",
    execution_mode: EvalExecutionMode::Async,
    gating: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
