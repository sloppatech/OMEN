## llm_load_profile_resolves_matching_model_pattern

**Syntax:**
```rs
fn llm_load_profile_resolves_matching_model_pattern()
```

**Description:**
Verifies that the LLM configuration correctly resolves a load profile when the supplied model identifier matches a configured `model_patterns` glob, applying the corresponding parameter overrides.

**Example:**
```rs
let resolved = config.llm.resolve_load_profile("lmstudio-community/Qwen3-Coder-30B-A3B-GGUF");
assert_eq!(resolved.profile_name.as_deref(), Some("large-qwen"));
assert_eq!(resolved.context_length, 32768);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [default](default_2.md)
- [Config](Config.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
<!-- OMEN:SEE_ALSO:END -->
