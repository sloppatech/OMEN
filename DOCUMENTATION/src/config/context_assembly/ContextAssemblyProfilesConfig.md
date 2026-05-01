## ContextAssemblyProfilesConfig

**Syntax:**
```rs
pub struct ContextAssemblyProfilesConfig {
    pub planning: ContextAssemblyProfileConfig,
    pub debugging: ContextAssemblyProfileConfig,
    pub patch_generation: ContextAssemblyProfileConfig,
    pub docs_or_summary: ContextAssemblyProfileConfig,
    pub eval_or_replay: ContextAssemblyProfileConfig,
}
```

**Description:**
This structure aggregates all necessary configuration profiles for different operational contexts within the assembly process. It ensures that dedicated settings can be loaded and managed separately for modes like planning, debugging, or patch generation.

**Example:**
```rs
let config = ContextAssemblyProfilesConfig {
    planning: load_profile("planning"),
    debugging: load_profile("debugging"),
    patch_generation: load_profile("patching"),
    docs_or_summary: load_profile("docs"),
    eval_or_replay: load_profile("replay"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [as_str](as_str.md)
- [fmt](fmt.md)
- [for_kind](for_kind.md)
- [default](default.md)
- [for_kind](for_kind_2.md)
- [default](default_2.md)
<!-- OMEN:SEE_ALSO:END -->
