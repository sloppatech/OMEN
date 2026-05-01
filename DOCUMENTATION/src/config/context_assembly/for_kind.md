## for_kind

**Syntax:**
```rs
fn for_kind(kind: ContextAssemblyProfileKind) -> Self
```

**Description:**
Creates a new assembly profile configuration struct based on the provided `ContextAssemblyProfileKind`, setting appropriate weights and preferences for different operational modes.

**Parameters:**
- `kind` — The type of context assembly profile desired (e.g., Planning, Debugging).

**Returns:**
A fully configured instance of the assembly profile structure (`Self`) tailored to the specific usage kind.

**Example:**
```rs
// Get the configuration for planning mode
let planning_config = ContextAssemblyProfile::for_kind(ContextAssemblyProfileKind::Planning);
println!("Budget percentage: {}", planning_config.budget_pct);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [for_kind](for_kind_2.md)
- [as_str](as_str.md)
- [fmt](fmt.md)
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [default](default.md)
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
