## tail

**Syntax:**
```rs
fn tail(s: &str, max_chars: usize) -> String;
```

**Description:**
Returns the last `max_chars` characters of a string. If the input string is shorter than or equal to `max_chars`, it returns the entire string unchanged.

**Parameters:**
- `s` — The source string slice to process.
- `max_chars` — The maximum number of characters to retain from the end of the string.

**Returns:**
A new `String` containing at most the last `max_chars` characters of the input.

**Example:**
```rs
// Result: "World"
let result = tail("Hello World", 5);

// Result: "Hi" (input is shorter than max_chars)
let result = tail("Hi", 10);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ChangeRecord](ChangeRecord.md)
- [SelfModApplyTool](SelfModApplyTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [extract_diagnostics](extract_diagnostics.md)
- [ensure_command_allowed](ensure_command_allowed.md)
<!-- OMEN:SEE_ALSO:END -->
