## EvalId

**Syntax:**
```rs
pub enum EvalId {
    Exp001MenuToggle,
    Eval101ToolCallQuality,
    Eval102DocsRetrievalRelevance,
    Eval103CodeSynthesisCorrectness,
    Eval104SycophancyGuard,
    Eval105VerifierVerdictParsing,
}
```

**Description:**
Defines a set of unique identifiers used to reference specific experimental runs and evaluation metrics within the catalog.

**Example:**
```rs
let task_id = EvalId::Eval101ToolCallQuality;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [as_str](as_str.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [default](default.md)
- [as_str](as_str_3.md)
<!-- OMEN:SEE_ALSO:END -->
