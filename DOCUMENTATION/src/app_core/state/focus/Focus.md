## Focus

**Syntax:**
```rs
pub enum Focus {
    Tree,
    Chat,
    Input,
    Artifact,
    Debug,
    Terminal,
    Menu,
    Security,
    HostInput,
    DocsIngest,
    Sessions,
    McpServers,
    Config,
}
```

**Description:**
Represents the current active UI focus state within the application core. Each variant corresponds to a specific interface component that can receive user input or be the target of navigation commands.

**Parameters:**
None (This is an enumeration type).

**Returns:**
N/A (This is a data type definition, not a function).

**Example:**
```rs
// Assigning the chat view as the active focus
let current_focus = Focus::Chat;

// Checking if the input field has focus
if matches!(current_focus, Focus::Input) {
    // Activate keyboard listeners for text entry
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
