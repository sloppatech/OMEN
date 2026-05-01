## eval_definition

**Syntax:**
```rs
pub fn eval_definition(eval_id: EvalId) -> EvalDefinition
```

**Description:**
Retrieves the configuration metadata for a specified evaluation ID.

**Parameters:**
- `eval_id` — The unique identifier of the evaluation to look up.

**Returns:**
An `EvalDefinition` struct containing the display name, capability, scoring version, and execution mode for the given ID.

**Example:**
```rs
let definition = eval_definition(EvalId::Exp001MenuToggle);
assert_eq!(definition.display_name, "Security menu toggle invariant");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [EvalDefinition](EvalDefinition.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
<!-- OMEN:SEE_ALSO:END -->
