## cfg

**Syntax:**
```rs
fn cfg(host: &str, port: u16) -> LlmConfig
```

**Description:**
Creates and returns a pre-configured `LlmConfig` instance tailored for local testing scenarios. It sets default values such as the "test" model name, temperature of 0.7, and enables context summarization with KV cache offloading.

**Parameters:**
- `host` — The network address (e.g., "127.0.0.1") to connect to for the LM Studio server.
- `port` — The TCP port number on which the LM Studio server is listening.

**Returns:**
A fully initialized `LlmConfig` struct populated with default testing parameters and the provided host/port connection details.

**Example:**
```rs
let config = cfg("localhost", 1234);
// config now contains a setup ready for local integration tests
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [base_url_adds_scheme_and_port_for_bare_host](base_url_adds_scheme_and_port_for_bare_host.md)
- [base_url_preserves_full_url](base_url_preserves_full_url.md)
- [base_url_preserves_host_port_without_scheme](base_url_preserves_host_port_without_scheme.md)
- [base_url_preserves_bracketed_ipv6_with_port_without_scheme](base_url_preserves_bracketed_ipv6_with_port_without_scheme.md)
<!-- OMEN:SEE_ALSO:END -->
