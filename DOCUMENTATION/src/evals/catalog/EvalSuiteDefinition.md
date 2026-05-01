## EvalSuiteDefinition

**Syntax:**
```rs
pub struct EvalSuiteDefinition {
    pub id: SuiteId,
    pub display_name: &'static str,
    pub members: Vec<EvalSuiteMemberDefinition>,
}
```

**Description:**
Defines the structural composition and metadata for an evaluation suite within the catalog.

**Parameters:**
- `id` — The unique identifier for the suite.
- `display_name` — A static string containing the human-readable name of the suite.
- `members` — A collection of individual evaluation member definitions that constitute the suite.

**Example:**
```rs
let suite = EvalSuiteDefinition {
    id: SuiteId::from("suite-01"),
    display_name: "Core Regression Suite",
    members: vec![member_def_a, member_def_b],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SuiteId](SuiteId.md)
- [EvalSuiteMemberDefinition](EvalSuiteMemberDefinition.md)
- [EvalId](EvalId.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [EvalExecutionMode](EvalExecutionMode.md)
<!-- OMEN:SEE_ALSO:END -->
