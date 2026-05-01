use crate::config::LlmConfig;
use crate::llm::openai_compat::OpenAiCompatClient;

fn cfg(host: &str, port: u16) -> LlmConfig {
    LlmConfig {
        model: "test".to_string(),
        host: host.to_string(),
        port,
        provider: crate::config::LlmProviderType::LmStudio,
        api_key: None,
        temperature: 0.7,
        stop_sequences: Vec::new(),
        reasoning_mode: false,
        context_length: 4096,
        context_safety_margin: 512,
        context_keep_last_messages: 16,
        context_summarize: true,
        keep_recent_tokens: 0,
        kv_cache_offload: true,
        load_profiles: Vec::new(),
        aux_hosts: Vec::new(),
    }
}

#[test]
fn base_url_adds_scheme_and_port_for_bare_host() {
    let client = OpenAiCompatClient::new(cfg("localhost", 1234));
    assert_eq!(client.base_url(), "http://localhost:1234");
}

#[test]
fn base_url_preserves_full_url() {
    let client = OpenAiCompatClient::new(cfg("http://127.0.0.1:1234", 9999));
    assert_eq!(client.base_url(), "http://127.0.0.1:1234");
}

#[test]
fn base_url_preserves_host_port_without_scheme() {
    let client = OpenAiCompatClient::new(cfg("127.0.0.1:1234", 9999));
    assert_eq!(client.base_url(), "http://127.0.0.1:1234");
}

#[test]
fn base_url_preserves_bracketed_ipv6_with_port_without_scheme() {
    let client = OpenAiCompatClient::new(cfg("[::1]:1234", 9999));
    assert_eq!(client.base_url(), "http://[::1]:1234");
}
