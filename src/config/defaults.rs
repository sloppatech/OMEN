// Central default helpers for `Config` serde defaults and `Config::default()`.
// Kept separate to keep `src/config.rs` focused on schema + validation.

pub(super) fn default_log_level() -> String {
    "info".to_string()
}

pub(super) fn default_max_steps() -> usize {
    50
}

pub(super) fn default_embed_context_length() -> usize {
    2048
}

pub(super) fn default_min_upsert_length() -> usize {
    20
}

pub(super) fn default_kv_cache_offload() -> bool {
    true
}

pub(super) fn default_context_length() -> usize {
    4096
}

pub(super) fn default_context_safety_margin() -> usize {
    512
}

pub(super) fn default_context_keep_last_messages() -> usize {
    16
}

pub(super) fn default_context_summarize() -> bool {
    true
}

pub(super) fn default_keep_recent_tokens() -> usize {
    0
}
