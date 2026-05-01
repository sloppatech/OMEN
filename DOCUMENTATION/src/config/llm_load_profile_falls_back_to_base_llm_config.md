## llm_load_profile_falls_back_to_base_llm_config

**Syntax:**
```rs
fn llm_load_profile_falls_back_to_base_llm_config()
```

**Description:**
This test verifies that when a requested model name does not match any patterns in `load_profiles`, the resolution logic correctly falls back to the base LLM configuration values instead of applying profile-specific overrides.

**Example:**
```rs
let mut llm = Config::default().llm;
llm.context_length = 8192;
llm.kv_cache_offload = false;
llm.load_profiles = vec![LlmLoadProfile {
    name: "tiny".to_string(),
    model_patterns: vec!["tiny-model".to_string()],
    context_length: Some(1024),
    kv_cache_offload: Some(true),
    eval_batch_size: None,
    flash_attention: None,
    num_experts: None,
}];

let resolved = llm.resolve_load_profile("other-model");

assert_eq!(resolved.profile_name, None);
assert_eq!(resolved.context_length, 8192);
assert!(!resolved.kv_cache_offload);
assert_eq!(resolved.eval_batch_size, None);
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
