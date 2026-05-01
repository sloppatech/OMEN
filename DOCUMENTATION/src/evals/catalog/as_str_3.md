## as_str

**Syntax:**
```rs
pub fn as_str(&self) -> &'static str
```

**Description:**
Returns a string representation of the catalog type.

**Parameters:**
- `self` — The catalog instance to convert.

**Returns:**
A static string slice containing either `"in_process"` or `"black_box"`.

**Example:**
```rs
let catalog = Catalog::InProcess;
assert_eq!(catalog.as_str(), "in_process");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [as_str](as_str.md)
- [as_str](as_str_2.md)
- [EvalId](EvalId.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [parse](parse_2.md)
- [EvalExecutionMode](EvalExecutionMode.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
