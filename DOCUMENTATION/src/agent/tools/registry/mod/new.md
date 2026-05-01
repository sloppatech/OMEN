## new

**Syntax:**
```rs
pub fn new(
    context_tokens: Arc<AtomicUsize>,
    plugins_dir: Option<PathBuf>,
    plan: SharedPlan,
    event_bus: Option<Arc<EventBus>>,
) -> Self
```

**Description:**
Creates a new instance of the tool registry, initializing its internal tools, cached descriptions, and read tracker based on the provided configuration.

**Parameters:**
- `context_tokens` — An atomic reference to track context token usage across operations.
- `plugins_dir` — Optional path where external plugins are located; if `None`, only built-in tools are initialized.
- `plan` — The shared execution plan used during tool construction and resolution.
- `event_bus` — Optional event bus for broadcasting registry lifecycle events or errors.

**Returns:**
A fully initialized `Self` instance containing the constructed tools, their cached descriptions, a read tracker mutex, and an empty MCP tool catalog.

**Example:**
```rs
let registry = Registry::new(
    Arc::new(AtomicUsize::new(0)),
    Some(PathBuf::from("./plugins")),
    SharedPlan::default(),
    Some(event_bus),
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ToolRegistry](ToolRegistry.md)
- [set_mcp_tools](set_mcp_tools.md)
- [current_mcp_version](current_mcp_version.md)
- [mcp_descriptions](mcp_descriptions.md)
- [call](call.md)
- [get_schemas](get_schemas.md)
<!-- OMEN:SEE_ALSO:END -->
