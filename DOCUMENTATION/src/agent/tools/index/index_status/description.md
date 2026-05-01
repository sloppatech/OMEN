## description

**Syntax:**
```rs
pub fn description(&self) -> &str;
```

**Description:**
Returns a string describing the index status, including file counts and changes since the last run. Use this to determine if a codebase rebuild is necessary without triggering an actual rebuild.

**Parameters:**
None

**Returns:**
A descriptive string detailing total indexed files, new/modified/deleted on-disk files, and the previous file count.

**Example:**
```rs
let status = agent.index_status();
println!("{}", status.description());
// Output: "Index is stale. 5 new, 2 modified, 0 deleted since last run."
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [IndexStatusTool](IndexStatusTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
