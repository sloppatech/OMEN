## EvalExecutionMode

**Syntax:**
```rs
pub enum EvalExecutionMode {
    InProcess,
    BlackBox,
}
```

**Description:**
Defines the execution strategy used for running evaluations, specifying whether they run within the current process or in an isolated environment.

**Example:**
```rs
let mode = EvalExecutionMode::InProcess;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [EvalId](EvalId.md)
- [as_str](as_str.md)
- [parse](parse.md)
- [SuiteId](SuiteId.md)
- [as_str](as_str_2.md)
- [parse](parse_2.md)
- [default](default.md)
- [as_str](as_str_3.md)
<!-- OMEN:SEE_ALSO:END -->
