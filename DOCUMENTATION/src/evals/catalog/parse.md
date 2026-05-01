## parse

**Syntax:**
```rs
pub fn parse(s: &str) -> Option<Self>
```

**Description:**
Converts a string identifier into its corresponding `EvalId` variant.

**Parameters:**
- `s` — A string slice representing the evaluation ID name.

**Returns:**
An `Option` containing the matched `EvalId`, or `None` if the string does not match a known identifier.

**Example:**
```rs
let eval_id = EvalId::parse("EVAL_101_TOOL_CALL_QUALITY");
// Returns Some(EvalId::Eval101ToolCallQuality)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [as_str](as_str.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [as_str](as_str_3.md)
- [SuiteId](SuiteId.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
