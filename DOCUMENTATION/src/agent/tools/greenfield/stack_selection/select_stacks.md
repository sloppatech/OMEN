## select_stacks

**Syntax:**
```rs
pub fn select_stacks(brief: &Brief) -> Vec<StackChoice>
```

**Description:**
Evaluates the provided project brief to determine and return a list of suitable technology stack options.

**Parameters:**
- `brief` — A reference to a `Brief` struct containing project requirements and constraints.

**Returns:**
A vector of `StackChoice` objects, each containing a name, rationale, and recommendation status.

**Example:**
```rs
let choices = select_stacks(&my_project_brief);
for choice in choices {
    println!("Selected: {}", choice.name);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StackChoice](StackChoice.md)
- [StackSelectionPresenter](StackSelectionPresenter.md)
- [present](present.md)
- [StackSelectionEngine](StackSelectionEngine.md)
<!-- OMEN:SEE_ALSO:END -->
