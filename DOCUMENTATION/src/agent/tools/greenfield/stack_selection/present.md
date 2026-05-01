## present

**Syntax:**
```rs
pub fn present(&self, project_name: &str, choices: &[StackChoice]) -> String
```

**Description:**
Generates a formatted ASCII-art menu box displaying available stack selection options for a given project.

**Parameters:**
- `project_name` — The name of the project to display in the menu header.
- `choices` — A slice of `StackChoice` items to be listed in the menu.

**Returns:**
A string containing the formatted ASCII box.

**Example:**
```rs
let output = selector.present("my-web-app", &choices);
println!("{}", output);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [StackChoice](StackChoice.md)
- [StackSelectionPresenter](StackSelectionPresenter.md)
- [StackSelectionEngine](StackSelectionEngine.md)
- [select_stacks](select_stacks.md)
<!-- OMEN:SEE_ALSO:END -->
