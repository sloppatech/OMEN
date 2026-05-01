## LlmLoadProfile

**Syntax:**
```rs
pub struct LlmLoadProfile {
    pub name: String,
    pub model_patterns: Vec<String>,
    pub context_length: Option<usize>,
    pub kv_cache_offload: Option<bool>,
    pub eval_batch_size: Option<usize>,
    pub flash_attention: Option<bool>,
    pub num_experts: Option<usize>,
}
```

**Description:**
Defines a configuration profile for loading Large Language Models, specifying matching criteria and hardware acceleration parameters. Used to map model identifiers to optimized inference settings.

**Parameters:**
- `name` — Human-readable profile identifier; also used as a fallback model match pattern if `model_patterns` is empty.
- `model_patterns` — List of model IDs or wildcard patterns (case-insensitive) this profile applies to.
- `context_length` — Maximum number of tokens the model should process in a single context window.
- `kv_cache_offload` — Enables offloading the key-value cache to the GPU for LM Studio compatibility.
- `eval_batch_size` — Number of tokens to process simultaneously during evaluation.
- `flash_attention` — Enables Flash Attention optimization for faster inference.
- `num_experts` — Specifies the number of experts for MoE (Mixture of Experts) model routing.

**Example:**
```rs
let profile = LlmLoadProfile {
    name: String::from("fast_profile"),
    model_patterns: vec!["llama-*".to_string()],
    context_length: Some(4096),
    kv_cache_offload: Some(true),
    eval_batch_size: None,
    flash_attention: Some(false),
    num_experts: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [VerifierEndpoint](VerifierEndpoint.md)
- [EpistemicPolicyConfig](EpistemicPolicyConfig.md)
<!-- OMEN:SEE_ALSO:END -->
