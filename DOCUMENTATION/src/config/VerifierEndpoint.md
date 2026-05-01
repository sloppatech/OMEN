## VerifierEndpoint

**Syntax:**
```rs
pub struct VerifierEndpoint {
    host: String,
    port: u16,
    model: String,
    provider: LlmProviderType,
    spawn_cmd: Option<Vec<String>>,
}
```

**Description:**
Defines the configuration parameters required to connect to and utilize a specific language model endpoint. This structure holds network details, model identifiers, backend type, and optional command-line arguments for launching a sidecar process.

**Parameters:**
- `host` — The hostname or IP address of the verifier service.
- `port` — The port number used by the verifier service.
- `model` — The specific name or identifier of the language model to be loaded and used.
- `provider` — Specifies the type of backend provider (e.g., hosted vs local) for the LLM endpoint connection.
- `spawn_cmd` — An optional list of command-line arguments to launch a sidecar process automatically at startup.

**Example:**
```rs
let config = VerifierEndpoint {
    host: "localhost".to_string(),
    port: 8081,
    model: "gemma-2b".to_string(),
    provider: LlmProviderType::Hosted,
    spawn_cmd: Some(vec![
        "/path/to/llama-server".to_string(),
        "-m".to_string(),
        "/models/gemma.gguf".to_string(),
        // ... other args
    ]),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmProviderType](LlmProviderType.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [EpistemicPolicyConfig](EpistemicPolicyConfig.md)
<!-- OMEN:SEE_ALSO:END -->
