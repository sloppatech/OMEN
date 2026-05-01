## suite_definition

**Syntax:**
```rs
pub fn suite_definition(suite_id: SuiteId) -> EvalSuiteDefinition
```

**Description:**
Retrieves the configuration, metadata, and member specifications for a specific evaluation suite identified by its ID.

**Parameters:**
- `suite_id` — The unique identifier of the evaluation suite to retrieve.

**Returns:**
An `EvalSuiteDefinition` containing the display name, weighted members, and requirements for the specified suite.

**Example:**
```rs
let definition = suite_definition(SuiteId::Suite101GeneralClosedLoop);
assert_eq!(definition.display_name, "General closed-loop suite");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [SuiteId](SuiteId.md)
- [EvalSuiteMemberDefinition](EvalSuiteMemberDefinition.md)
- [EvalSuiteDefinition](EvalSuiteDefinition.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
<!-- OMEN:SEE_ALSO:END -->
