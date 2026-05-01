## LlmResolvedLoadConfig

**Syntax:**
```rs
pub struct LlmResolvedLoadConfig {
    pub profile_name: Option<String>,
    pub context_length: usize,
    pub kv_cache_offload: bool,
    pub eval_batch_size: Option<usize>,
    pub flash_attention: Option<bool>,
    pub num_experts: Option<usize>,
}
```

**Description:**
Represents the finalized configuration parameters used when loading a language model, combining user overrides with default or profile-specific values.

**Parameters:**
- `profile_name` — Optional name of the configuration profile to apply during model loading.
- `context_length` — Maximum number of tokens to retain in the model's context window.
- `kv_cache_offload` — Enables offloading key-value cache to disk or system memory when GPU VRAM is constrained.
- `eval_batch_size` — Optional batch size used during inference or evaluation passes.
- `flash_attention` — Optional flag to enable Flash Attention for optimized memory-efficient attention computation.
- `num_experts` — Optional count of experts for mixture-of-experts (MoE) routing architecture.

**Example:**
```rs
let config = LlmResolvedLoadConfig {
    profile_name: Some("fast".into()),
    context_length: 4096,
    kv_cache_offload: false,
    eval_batch_size: None,
    flash_attention: Some(true),
    num_experts: Some(8),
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
