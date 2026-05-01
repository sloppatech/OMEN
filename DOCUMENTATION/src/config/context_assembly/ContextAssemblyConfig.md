## ContextAssemblyConfig

**Syntax:**
```rs
pub struct ContextAssemblyConfig {
    // Fields listed below
}
```

**Description:**
A container holding various settings that govern how artifacts and context are assembled, compressed, and packaged for model consumption. These configurations refine the process of preparing input context from multiple sources.

**Parameters:**
- `enabled` — If set to `false`, disables all artifact assembly and processing.
- `prefer_compressed` — When `true`, favors using compressed representations (like map, focus, or delta) over raw data for artifacts.
- `dedup_enabled` — If `true`, ensures that the context only includes unique artifacts by comparing their stable content hashes before packing.
- `shell_compression_enabled` — Determines whether standard shell command output should be compressed before being presented to the model.
- `max_seen_artifacts` — The maximum number of distinct, seen-content entries that will be tracked and maintained throughout a single session.
- `raw_fallback_policy` — Defines how the system should behave when compression fails or delta basis is missing (e.g., "safe" falls back to raw; "strict" drops the artifact).
- `max_assembly_tokens` — The total token budget allocated for assembling non-conversation artifacts within a prompt context.
- `profiles` — A nested configuration object containing various pre-defined packing profiles that allow fine-tuning of budgets and preferences per use case.

**Example:**
```rs
let config = ContextAssemblyConfig {
    enabled: true,
    prefer_compressed: true,
    dedup_enabled: true,
    shell_compression_enabled: false,
    max_seen_artifacts: 100,
    raw_fallback_policy: "safe".to_string(),
    max_assembly_tokens: 4096,
    profiles: ContextAssemblyProfilesConfig::default(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextAssemblyProfilesConfig](ContextAssemblyProfilesConfig.md)
- [ContextAssemblyProfileKind](ContextAssemblyProfileKind.md)
- [as_str](as_str.md)
- [fmt](fmt.md)
- [ContextAssemblyProfileConfig](ContextAssemblyProfileConfig.md)
- [for_kind](for_kind.md)
- [default](default.md)
- [for_kind](for_kind_2.md)
<!-- OMEN:SEE_ALSO:END -->
