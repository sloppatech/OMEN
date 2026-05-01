## default

**Syntax:**
```rs
fn default() -> Self
```

**Description:**
Creates a new instance of the `UiChrome` struct with standard initial focus states and visibility flags. This implementation initializes most view panels to hidden by default, except for artifacts, tree, and debug views.

**Parameters:**
None

**Returns:**
A `UiChrome` instance configured with:
- Focus set to `Input` (current), `Input` (last center), and `Artifact` (last right).
- Visibility flags enabling artifacts, tree, and debug; disabling terminal, host, security, help, sessions, MCP servers, config, plan, and health views.
- Scroll and cursor counters initialized to zero.

**Example:**
```rs
let chrome = UiChrome::default();
assert!(chrome.show_artifacts);
assert!(!chrome.show_terminal);
assert_eq!(chrome.focus, Focus::Input);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PaneId](PaneId.md)
- [UiChromeState](UiChromeState.md)
- [from_config](from_config.md)
- [set_focus](set_focus.md)
- [set_pane_visible](set_pane_visible.md)
- [toggle_pane](toggle_pane.md)
<!-- OMEN:SEE_ALSO:END -->
