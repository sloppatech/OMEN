## StackChoice

**Syntax:**
```rs
pub struct StackChoice {
    pub name: String,
    pub rationale: String,
    pub is_recommended: bool,
}
```

**Description:**
Represents a specific technology stack selection including its justification and recommendation status.

**Parameters:**
- `name` — The identifier or label of the selected stack.
- `rationale` — A detailed explanation justifying the choice.
- `is_recommended` — A boolean flag indicating if this is the preferred option.

**Example:**
```rs
let choice = StackChoice {
    name: String::from("Rust/Axum"),
    rationale: String::from("High performance and type safety."),
    is_recommended: true,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StackSelectionPresenter](StackSelectionPresenter.md)
- [present](present.md)
- [StackSelectionEngine](StackSelectionEngine.md)
- [select_stacks](select_stacks.md)
<!-- OMEN:SEE_ALSO:END -->
