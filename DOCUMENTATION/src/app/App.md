## App

**Syntax:**
```rs
pub struct App { /* ... */ }
```

**Description:**
Represents the main application state and orchestrates UI components, tool execution, model management, and system health monitoring. It maintains persistent data such as configuration, session lists, and cached evaluation results across redraw cycles.

**Parameters:**
None (Struct definition).

**Example:**
```rs
// Instantiation example context
let app = App {
    menu_bar: MenuBar::default(),
    host_input_buffer: String::new(),
    // ... other fields initialized from source or defaults
    should_quit: false,
    needs_redraw: true,
    archon: Arc::new(ArchonManager::new()),
    // ...
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Snippet](Snippet.md)
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [SnippetManifest](SnippetManifest.md)
- [save_config](save_config.md)
- [load_snippets](load_snippets.md)
- [new](new.md)
- [set_mcp_manager](set_mcp_manager.md)
<!-- OMEN:SEE_ALSO:END -->
