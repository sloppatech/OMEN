## LlmConfig

**Syntax:**
```rs
pub struct LlmConfig {
    pub model: String,
    pub host: String,
    pub port: u16,
    pub temperature: f32,
    pub reasoning_mode: bool,
    pub context_length: usize,
    pub context_safety_margin: usize,
    pub context_keep_last_messages: usize,
    pub context_summarize: bool,
    pub keep_recent_tokens: usize,
    pub kv_cache_offload: bool,
    pub aux_hosts: Vec<AuxHost>,
}
```

**Description:**
Represents the configuration settings for an LLM connection and its associated context management behavior. It includes network parameters, generation hyperparameters, and specific options for handling context length, summarization, and token retention during compaction.

**Parameters:**
- `model` — The identifier of the language model to use.
- `host` — The hostname or IP address of the LLM service.
- `port` — The network port on which the service is listening.
- `temperature` — Controls randomness in token selection (higher values = more random).
- `reasoning_mode` — Enables specific optimization paths for reasoning tasks.
- `context_length` — Maximum number of tokens allowed in the context window.
- `context_safety_margin` — Buffer size reserved within the context to prevent overflow errors.
- `context_keep_last_messages` — Minimum number of recent messages to retain before summarization.
- `context_summarize` — Flag indicating whether to automatically summarize older conversation turns.
- `keep_recent_tokens` — Number of *recent* tokens to preserve intact during compaction cuts (0 = disabled).
- `kv_cache_offload` — Enables offloading Key-Value cache data to reduce memory pressure.
- `aux_hosts` — A vector of auxiliary host configurations for load balancing or failover.

**Returns:**
None (This is a struct definition).

**Example:**
```rs
let config = LlmConfig {
    model: "llama-3".to_string(),
    host: "localhost".to_string(),
    port: 8080,
    temperature: 0.7,
    reasoning_mode: true,
    context_length: 4096,
    context_safety_margin: 128,
    context_keep_last_messages: 3,
    context_summarize: false,
    keep_recent_tokens: 50,
    kv_cache_offload: false,
    aux_hosts: Vec::new(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [AuxHost](AuxHost.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [Config](Config.md)
<!-- OMEN:SEE_ALSO:END -->
