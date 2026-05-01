use crate::config::LlmResolvedLoadConfig;

#[test]
fn model_load_body_includes_profile_load_parameters() {
    let body = super::super::model_load_body(
        "qwen/qwen3-coder",
        &LlmResolvedLoadConfig {
            profile_name: Some("coder".to_string()),
            context_length: 32768,
            kv_cache_offload: false,
            eval_batch_size: Some(1024),
            flash_attention: Some(true),
            num_experts: Some(8),
        },
    );

    assert_eq!(body["model"], "qwen/qwen3-coder");
    assert_eq!(body["context_length"], 32768);
    assert_eq!(body["offload_kv_cache_to_gpu"], false);
    assert_eq!(body["eval_batch_size"], 1024);
    assert_eq!(body["flash_attention"], true);
    assert_eq!(body["num_experts"], 8);
}
