## new

**Syntax:**
```delphi
fn new() -> Self;
```

**Description:**
Creates a new instance of the struct by delegating to `Self::default()`. This is a standard constructor pattern used when the default initialization logic fully satisfies the creation requirements.

**Parameters:**
None

**Returns:**
A new instance of the type in its default state.

**Example:**
```delphi
let state = MyStruct::new();
// state is now initialized with all fields set to their default values.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIState](UIState.md)
- [UIMcpServer](UIMcpServer.md)
- [UIToolCallEntry](UIToolCallEntry.md)
- [UIToolCall](UIToolCall.md)
- [sync_from_archon](sync_from_archon.md)
<!-- OMEN:SEE_ALSO:END -->
