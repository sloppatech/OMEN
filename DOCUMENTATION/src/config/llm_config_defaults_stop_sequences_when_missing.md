## llm_config_defaults_stop_sequences_when_missing

**Syntax:**
```rs
fn llm_config_defaults_stop_sequences_when_missing()
```

**Description:**
Verifies that the `stop_sequences` field in `LlmConfig` defaults to an empty collection when the key is absent from the configuration source.

**Example:**
```rs
// Verifies default behavior during deserialization
fn llm_config_defaults_stop_sequences_when_missing() {
    let llm: LlmConfig = serde_yaml::from_str(
        r#"
model: test-model
host: localhost
port: 1234
provider: lmstudio
temperature: 0.7
reasoning_mode: false
"#,
    )
    .expect("deserialize llm config without stop_sequences");

    assert!(llm.stop_sequences.is_empty());
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [LlmConfig](LlmConfig.md)
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [VerifierEndpoint](VerifierEndpoint.md)
<!-- OMEN:SEE_ALSO:END -->
