## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a string describing how to report current context window usage, including tokens used, max capacity, margin, and fill percentage. This method should be called before performing additional work to verify proximity to the context limit.

**Parameters:**
- None (Method on `&self`)

**Returns:**
A static string explaining the purpose of the tool and the metrics it reports.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextStatusTool](ContextStatusTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
