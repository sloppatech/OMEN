## applying_load_profile_updates_runtime_context_fields

**Syntax:**
```rs
fn applying_load_profile_updates_runtime_context_fields();
```

**Description:**
Verifies that applying a named load profile to an LLM configuration correctly propagates and updates runtime context fields such as `context_length` and `kv_cache_offload`.

**Example:**
```rs
let mut llm = Config::default().llm;
llm.load_profiles = vec![LlmLoadProfile {
    name: "coder".into(),
    model_patterns: vec!["coder".into()],
    context_length: Some(16384),
    kv_cache_offload: Some(false),
    ..Default::default()
}];
let resolved = llm.apply_load_profile_for_model("qwen-coder");
assert_eq!(resolved.context_length, 16384);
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
