## ContextAssemblyProfileKind

**Syntax:**
```rs
pub enum ContextAssemblyProfileKind {
    Planning,
    Debugging,
    PatchGeneration,
    DocsOrSummary,
    EvalOrReplay,
}
```

**Description:**
Defines various operational profiles or contexts that determine how the system should assemble and process information for different use cases. This enumeration dictates the intended purpose of the context assembly phase.

**Parameters:**
(N/A)

**Returns:**
(N/A)

**Example:**
```rs
let profile = ContextAssemblyProfileKind::Planning;

if profile == ContextAssemblyProfileKind::Debugging {
    // Handle debugging specific setup
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [as_str](as_str.md)
- [fmt](fmt.md)
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [for_kind](for_kind.md)
- [default](default.md)
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [for_kind](for_kind_2.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
