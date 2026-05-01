## EvalSuiteMemberDefinition

**Syntax:**
```rs
pub struct EvalSuiteMemberDefinition {
    pub eval_id: EvalId,
    pub weight: f64,
    pub required: bool,
    pub contribute_to_score: bool,
}
```

**Description:**
Defines the configuration and weighting parameters for an individual evaluation within an evaluation suite.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation.
- `weight` — The numerical weight assigned to this member during score aggregation.
- `required` — Indicates if the evaluation must pass for the suite to be considered successful.
- `contribute_to_score` — Determines whether this member's result impacts the overall aggregate score.

**Example:**
```rs
let member = EvalSuiteMemberDefinition {
    eval_id: some_id,
    weight: 0.5,
    required: true,
    contribute_to_score: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
