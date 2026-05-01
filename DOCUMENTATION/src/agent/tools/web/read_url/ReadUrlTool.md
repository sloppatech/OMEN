## ReadUrlTool

**Syntax:**
```rs
pub struct ReadUrlTool;
```

**Description:**
An empty marker struct used to represent the `ReadUrl` tool within the agent's tool registry. It serves as a type identifier for the URL fetching functionality without holding any state itself.

**Parameters:**
None.

**Returns:**
N/A (This is a struct, not a function).

**Example:**
```rs
// Usage typically involves creating an instance to register with the tool executor:
let tool = ReadUrlTool;
registry.register(tool);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
