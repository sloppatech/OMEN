## as_str

**Syntax:**
```rs
pub fn as_str(&self) -> &'static str
```

**Description:**
Converts the `EvalId` variant into its corresponding unique string identifier.

**Parameters:**
- `self` — The `EvalId` instance to be converted.

**Returns:**
A static string slice (`&'static str`) representing the evaluation ID.

**Example:**
```rs
let id = EvalId::Exp001MenuToggle;
assert_eq!(id.as_str(), "EXP_001_menu_toggle");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [as_str](as_str_2.md)
- [as_str](as_str_3.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [parse](parse_2.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
