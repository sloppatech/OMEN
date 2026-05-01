## UIToolCall

**Syntax:**
```rs
pub struct UIToolCall {
    pub name: String,
    pub args: String,
}
```

**Description:**
Represents a call to a UI tool, storing the tool's identifier and its associated arguments.

**Parameters:**
- `name` — The unique string identifier for the UI tool being called.
- `args` — A string containing the arguments passed to the tool (typically serialized as JSON or similar format).

**Example:**
```rs
let call = UIToolCall {
    name: String::from("search"),
    args: String::from(r#"{"query": "Delphi help"}"#),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [UIState](UIState.md)
- [UIMcpServer](UIMcpServer.md)
- [UIToolCallEntry](UIToolCallEntry.md)
- [new](new.md)
- [sync_from_archon](sync_from_archon.md)
<!-- OMEN:SEE_ALSO:END -->
