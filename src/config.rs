use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
mod context_assembly;
mod defaults;
mod selfmod_moa;
pub use context_assembly::{
    ContextAssemblyConfig, ContextAssemblyProfileConfig, ContextAssemblyProfileKind,
};
const CURRENT_CONFIG_VERSION: u32 = 1;
/// MCP server transport type
#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq)]
pub enum McpTransport {
    #[default]
    Stdio,
    Sse,
}

/// Configuration for a single MCP server
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpServerConfig {
    pub name: String,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub transport: McpTransport,
    /// Base URL for SSE transport (e.g. "http://192.168.1.10:8081")
    #[serde(default)]
    pub url: Option<String>,
    /// Override the Host header for SSE requests. Set this when the remote server
    /// uses TrustedHostMiddleware and only trusts its local address
    /// (e.g. "127.0.0.1:8081" when the bridge runs on another machine).
    #[serde(default)]
    pub host_header: Option<String>,
    #[serde(default)]
    pub enabled: bool,
}

/// MCP configuration section
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct McpConfig {
    #[serde(default)]
    pub servers: Vec<McpServerConfig>,
}

impl Default for McpConfig {
    fn default() -> Self {
        Self {
            servers: Vec::new(),
        }
    }
}

impl McpConfig {
    /// Check if Wine is available on the system
    pub fn detect_wine() -> bool {
        std::process::Command::new("wine")
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// Suggest a GhidraMCP server config if Wine is detected
    pub fn suggest_ghidra_mcp() -> Option<McpServerConfig> {
        if !Self::detect_wine() {
            return None;
        }

        let candidates = [
            (
                "C:\\GhidraMCP\\ghidra-mcp-server.exe",
                "/home/omen/.wine/drive_c/GhidraMCP/ghidra-mcp-server.exe",
            ),
            (
                "C:\\Users\\omen\\GhidraMCP\\ghidra-mcp-server.exe",
                "/home/omen/.wine/drive_c/Users/omen/GhidraMCP/ghidra-mcp-server.exe",
            ),
        ];

        for (wine_path, unix_path) in &candidates {
            if std::path::Path::new(unix_path).exists() {
                return Some(McpServerConfig {
                    name: "ghidra".to_string(),
                    command: "wine".to_string(),
                    args: vec![wine_path.to_string()],
                    transport: McpTransport::Stdio,
                    url: None,
                    host_header: None,
                    enabled: false,
                });
            }
        }

        // Wine is available but GhidraMCP not found — return a placeholder
        Some(McpServerConfig {
            name: "ghidra".to_string(),
            command: "wine".to_string(),
            args: vec!["C:\\GhidraMCP\\ghidra-mcp-server.exe".to_string()],
            transport: McpTransport::Stdio,
            url: None,
            host_header: None,
            enabled: false,
        })
    }
}

/// Separate endpoint for the ADR-0021 verifier sidecar (e.g. llama-server on the VM-local RTX3060).
/// When absent the verifier falls back to the main LLM endpoint.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VerifierEndpoint {
    pub host: String,
    pub port: u16,
    pub model: String,
    /// Backend type; should be `hosted` for llama-server / any plain OpenAI-compat endpoint.
    #[serde(default)]
    pub provider: LlmProviderType,
    /// Optional command to launch the sidecar process automatically at OMEN startup.
    /// OMEN spawns this as a background task, polls /health until ready, and kills it on exit.
    /// Example: ["/home/user/llama.cpp/build/bin/llama-server", "-m", "/models/gemma.gguf",
    ///           "--host", "127.0.0.1", "--port", "8081", "-c", "4096", "-ngl", "99"]
    #[serde(default)]
    pub spawn_cmd: Option<Vec<String>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct EpistemicPolicyConfig {
    pub enabled: bool,
    /// "off" | "calibrated" | "aggressive"
    pub challenge_mode: String,
    pub high_risk_verifier: bool,
    pub require_external_verification_for_high_risk: bool,
    pub log_policy_events: bool,
    pub allow_operator_override: bool,
    /// Turns the de-escalation directive stays active after a Deescalate decision.
    pub deescalation_window_turns: usize,
    /// Optional separate endpoint for the Phase-3 verifier sidecar (ADR-0021).
    /// When set, OMEN will create a dedicated client for this host/port rather than
    /// reusing the main LLM connection.
    pub verifier_endpoint: Option<VerifierEndpoint>,
    /// VADER compound score threshold above which an assistant response during an
    /// OperatorWorkCritique turn is flagged as sycophantic (default 0.55).
    pub sycophancy_compound_threshold: f32,
    /// If true, log compound sentiment score and top terms when OWC drift is detected.
    pub log_sentiment_scores: bool,
}

impl Default for EpistemicPolicyConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            challenge_mode: "calibrated".to_string(),
            high_risk_verifier: true,
            require_external_verification_for_high_risk: true,
            log_policy_events: true,
            allow_operator_override: true,
            deescalation_window_turns: 3,
            verifier_endpoint: None,
            sycophancy_compound_threshold: 0.55,
            log_sentiment_scores: true,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub llm: LlmConfig,
    pub security: SecurityConfig,
    pub ui: UiConfig,
    #[serde(default)]
    pub selfmod: SelfModConfig,
    #[serde(default)]
    pub vectordb: VectorDbConfig,
    #[serde(default)]
    pub storage: StorageConfig,
    #[serde(default)]
    pub context_pipeline: ContextPipelineConfig,
    #[serde(default)]
    pub context_assembly: ContextAssemblyConfig,
    #[serde(default)]
    pub web: WebConfig,
    #[serde(default)]
    pub docs: DocsConfig,
    #[serde(default)]
    pub memory: MemoryConfig,
    #[serde(default)]
    pub plugins: PluginsConfig,
    #[serde(default)]
    pub snippets: SnippetsConfig,
    #[serde(default)]
    pub research: ResearchConfig,
    #[serde(default)]
    pub mcp: McpConfig,
    #[serde(default)]
    pub epistemic_policy: EpistemicPolicyConfig,
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct SelfModConfig {
    /// If true, repo-mutating primitives (`write_file`, `search_replace`, `append_file`)
    /// are gated and must go through `selfmod_plan` + `selfmod_apply`.
    pub enabled: bool,
    /// targeted_then_full | full_only
    pub default_validation: String,
    /// inplace | git_worktree
    pub apply_strategy_default: String,
    pub candidate_count: usize,
    pub candidate_temperature_step: f32,
    pub candidate_selection: String,
    /// Maximum number of files allowed in a single selfmod_plan call.
    /// Keeping this low (default 2) prevents token-budget exhaustion and
    /// generation-quality degradation in long multi-file JSON outputs.
    /// Set to 0 to disable the limit.
    #[serde(default = "SelfModConfig::default_max_files_per_plan")]
    pub max_files_per_plan: usize,
}
impl SelfModConfig {
    fn default_max_files_per_plan() -> usize { 2 }
}
impl Default for SelfModConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            default_validation: "targeted_then_full".to_string(),
            apply_strategy_default: "inplace".to_string(),
            candidate_count: 1,
            candidate_temperature_step: 0.15,
            candidate_selection: "first_passing".to_string(),
            max_files_per_plan: 2,
        }
    }
}
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct ContextPipelineConfig {
    /// If true, OMEN will attempt to build a Structured Context Package (SCP) automatically
    /// for each new user turn by querying GraphStore and assembling a bounded context bundle.
    pub enabled: bool,
    /// If true, automatically persist an SCP under `output_dir` and inject its rendered
    /// prompt into the system context for the turn.
    pub auto_build: bool,
    /// If true, OMEN will attempt to re-inject the last persisted SCP when a session
    /// is loaded/resumed (even if `enabled=false`).
    pub inject_on_resume: bool,
    /// Maximum files to include in the SCP plan/build.
    pub max_files: usize,
    /// code | ast_nit | hybrid. (AST(NIT) only applies to Rust files.)
    pub representation: String,
    /// Directory where SCP JSON artifacts are saved.
    pub output_dir: String,
    /// If true, include a short, deterministic "why included" plan summary before the SCP payload.
    pub inject_explain: bool,
    /// If true, include a repo map supplement (lite by default) in the SCP payload.
    pub include_repo_map: bool,
    /// Repo map mode: "lite" (fast) or "focus" (detailed; Postgres only).
    pub repo_map_mode: String,
    /// If true, include semantic memory hits as a supplement (requires vectordb + memory embedding).
    pub include_memory_semantic: bool,
    /// If true, include semantic docs hits as a supplement (requires vectordb + docs embedding).
    pub include_docs_semantic: bool,
    /// Max results for semantic supplements (default 6).
    pub semantic_max_results: usize,
    /// Hard cap (chars) per supplement block to keep prompts bounded (default 12k).
    pub supplement_max_chars: usize,
    /// Estimated max total tokens to spend on SCP file bodies (default 8000).
    /// This is a heuristic budget used to compute a per-file `max_file_chars` for `scp_build`.
    pub max_total_tokens_est: usize,
    /// Maximum chars allowed per file when building SCPs (default 20000).
    pub max_file_chars: usize,
    /// If true (default), compute `scp_build.max_file_chars` from `max_total_tokens_est` and the
    /// number of planned files, bounded by `max_file_chars`.
    pub auto_tune_max_file_chars: bool,
    /// If true, the pipeline will attempt to build and pass per-file line ranges into `scp_build`
    /// instead of relying on whole-file truncation. Defaults to true.
    pub use_line_ranges: bool,
    /// Context lines included around each requested range (default 2).
    pub range_context_lines: usize,
    /// Merge adjacent ranges whose gap is <= this many lines (default 3).
    pub range_merge_gap_lines: usize,
    /// Max ranges per file passed to scp_build (default 12).
    pub max_ranges_per_file: usize,
    /// If >0, always include [1..=N] as a header range per file when using line ranges (default 40).
    pub include_file_header_lines: usize,
    /// If true, include a deterministic impact analysis supplement for edit/patch-like queries.
    pub include_impact_analysis: bool,
    /// Impact analysis BFS depth (default 2).
    pub impact_max_depth: usize,
    /// Impact analysis node cap (default 160).
    pub impact_max_nodes: usize,
    /// If true, use Postgres BM25 chunk search (`codebase_search` mode=text) to add file candidates.
    /// No-op on SQLite backend.
    pub include_codebase_bm25: bool,
    /// Max BM25 results to consider (default 10).
    pub bm25_max_results: usize,
}

impl Default for ContextPipelineConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            auto_build: true,
            inject_on_resume: false,
            max_files: 12,
            representation: "code".to_string(),
            output_dir: "./SCP".to_string(),
            inject_explain: true,
            include_repo_map: true,
            repo_map_mode: "lite".to_string(),
            include_memory_semantic: false,
            include_docs_semantic: false,
            semantic_max_results: 6,
            supplement_max_chars: 12_000,
            max_total_tokens_est: 8_000,
            max_file_chars: 20_000,
            auto_tune_max_file_chars: true,
            use_line_ranges: true,
            range_context_lines: 2,
            range_merge_gap_lines: 3,
            max_ranges_per_file: 12,
            include_file_header_lines: 40,
            include_impact_analysis: true,
            impact_max_depth: 2,
            impact_max_nodes: 160,
            include_codebase_bm25: true,
            bm25_max_results: 10,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct PluginsConfig {
    /// Enable loading of plugin tools from ~/.config/omen/plugins/*.yaml
    pub enabled: bool,
}

impl Default for PluginsConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct SnippetsConfig {
    /// Enable snippet expansion: typing /name in the input expands to the snippet text.
    pub enabled: bool,
}

impl Default for SnippetsConfig {
    fn default() -> Self {
        Self { enabled: true }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct ResearchConfig {
    /// Maximum number of sub-queries to generate per research task.
    pub max_sub_queries: usize,
    /// Maximum number of unique URLs to read and summarize.
    pub max_sources: usize,
    /// Maximum characters to read from each source before truncating.
    pub max_source_chars: usize,
}

impl Default for ResearchConfig {
    fn default() -> Self {
        Self {
            max_sub_queries: 4,
            max_sources: 8,
            max_source_chars: 4000,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AuxHost {
    pub host: String,
    pub port: u16,
    pub model: String,
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default, PartialEq, Eq)]
#[serde(default)]
pub struct LlmLoadProfile {
    /// Human-readable profile name. If `model_patterns` is empty, this is also
    /// treated as a model match pattern.
    pub name: String,
    /// Model IDs or simple patterns this profile applies to. Matching is
    /// case-insensitive and supports `*` wildcards.
    #[serde(alias = "models", alias = "model_ids", alias = "matches")]
    pub model_patterns: Vec<String>,
    pub context_length: Option<usize>,
    /// Config-friendly name for LM Studio's `offload_kv_cache_to_gpu`.
    #[serde(alias = "offload_kv_cache_to_gpu")]
    pub kv_cache_offload: Option<bool>,
    pub eval_batch_size: Option<usize>,
    pub flash_attention: Option<bool>,
    pub num_experts: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LlmResolvedLoadConfig {
    pub profile_name: Option<String>,
    pub context_length: usize,
    pub kv_cache_offload: bool,
    pub eval_batch_size: Option<usize>,
    pub flash_attention: Option<bool>,
    pub num_experts: Option<usize>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(transparent)]
pub struct RedactedString(pub String);

impl std::fmt::Debug for RedactedString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "<redacted>")
    }
}

/// Which kind of OpenAI-compatible backend OMEN is talking to.
///
/// This drives model-management behaviour without relying on runtime probe heuristics.
/// Default is `lmstudio` for backward-compatibility with existing configs.
#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum LlmProviderType {
    /// LM Studio — exposes the model management API (/api/v1/models/load, etc.).
    #[default]
    LmStudio,
    /// vLLM — standard OpenAI-compat API only (/v1/chat/completions, /v1/models).
    /// All models listed by /v1/models are actively served; load/unload not supported.
    Vllm,
    /// Any other hosted OpenAI-compat API (RunPod serverless, etc.).
    /// Same behaviour as `vllm`: no model management, listed models are ready.
    Hosted,
}

impl LlmProviderType {
    /// Returns true only for backends that support LM Studio's model-management API.
    pub fn supports_model_management(&self) -> bool {
        matches!(self, Self::LmStudio)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LlmConfig {
    pub model: String,
    pub host: String,
    pub port: u16,
    /// Backend type. Controls whether OMEN attempts model load/unload via the LM Studio API.
    /// Defaults to `lmstudio`; set to `vllm` or `hosted` for remote/cloud endpoints.
    #[serde(default)]
    pub provider: LlmProviderType,
    #[serde(default)]
    pub api_key: Option<RedactedString>,
    pub temperature: f32,
    /// Optional generation stop sequences sent to OpenAI-compatible chat completion endpoints.
    ///
    /// Useful for model-family control tokens that can leak into assistant output, such as
    /// Gemma channel markers, without hard-coding provider-specific behaviour.
    #[serde(default)]
    pub stop_sequences: Vec<String>,
    pub reasoning_mode: bool,
    #[serde(default = "defaults::default_context_length")]
    pub context_length: usize,
    #[serde(default = "defaults::default_context_safety_margin")]
    pub context_safety_margin: usize,
    #[serde(default = "defaults::default_context_keep_last_messages")]
    pub context_keep_last_messages: usize,
    #[serde(default = "defaults::default_context_summarize")]
    pub context_summarize: bool,
    /// If >0, prefer to keep approximately this many *recent* tokens intact (not summarized)
    /// when selecting a compaction cut-point. Default 0 = disabled.
    #[serde(default = "defaults::default_keep_recent_tokens")]
    pub keep_recent_tokens: usize,
    #[serde(default = "defaults::default_kv_cache_offload")]
    pub kv_cache_offload: bool,
    /// Optional per-model LM Studio load profiles. The first matching profile
    /// overrides load-time defaults for the selected model.
    #[serde(default)]
    pub load_profiles: Vec<LlmLoadProfile>,
    #[serde(default)]
    pub aux_hosts: Vec<AuxHost>,
}

impl LlmConfig {
    pub fn resolve_load_profile(&self, model_id: &str) -> LlmResolvedLoadConfig {
        let mut resolved = LlmResolvedLoadConfig {
            profile_name: None,
            context_length: self.context_length,
            kv_cache_offload: self.kv_cache_offload,
            eval_batch_size: None,
            flash_attention: None,
            num_experts: None,
        };

        if let Some(profile) = self
            .load_profiles
            .iter()
            .find(|profile| profile.matches_model(model_id))
        {
            if !profile.name.trim().is_empty() {
                resolved.profile_name = Some(profile.name.clone());
            }
            if let Some(context_length) = profile.context_length {
                resolved.context_length = context_length;
            }
            if let Some(kv_cache_offload) = profile.kv_cache_offload {
                resolved.kv_cache_offload = kv_cache_offload;
            }
            resolved.eval_batch_size = profile.eval_batch_size;
            resolved.flash_attention = profile.flash_attention;
            resolved.num_experts = profile.num_experts;
        }

        resolved
    }

    pub fn apply_load_profile_for_model(&mut self, model_id: &str) -> LlmResolvedLoadConfig {
        let resolved = self.resolve_load_profile(model_id);
        self.context_length = resolved.context_length;
        self.kv_cache_offload = resolved.kv_cache_offload;
        resolved
    }
}

impl LlmLoadProfile {
    pub fn matches_model(&self, model_id: &str) -> bool {
        let mut patterns: Vec<&str> = self
            .model_patterns
            .iter()
            .map(|pattern| pattern.trim())
            .filter(|pattern| !pattern.is_empty())
            .collect();

        if patterns.is_empty() && !self.name.trim().is_empty() {
            patterns.push(self.name.trim());
        }

        patterns
            .into_iter()
            .any(|pattern| model_pattern_matches(pattern, model_id))
    }
}

fn model_pattern_matches(pattern: &str, model_id: &str) -> bool {
    let pattern = pattern.trim().to_ascii_lowercase();
    let model = model_id.trim().to_ascii_lowercase();
    if pattern.is_empty() || model.is_empty() {
        return false;
    }
    if pattern == "*" || pattern == model {
        return true;
    }
    if wildcard_match(&pattern, &model) {
        return true;
    }

    normalize_model_id(&pattern) == normalize_model_id(&model) || model.contains(&pattern)
}

fn wildcard_match(pattern: &str, value: &str) -> bool {
    if !pattern.contains('*') {
        return false;
    }

    let starts_with_wildcard = pattern.starts_with('*');
    let ends_with_wildcard = pattern.ends_with('*');
    let parts: Vec<&str> = pattern.split('*').filter(|part| !part.is_empty()).collect();
    if parts.is_empty() {
        return true;
    }

    let mut offset = 0;
    for (idx, part) in parts.iter().enumerate() {
        let Some(found) = value[offset..].find(part) else {
            return false;
        };
        if idx == 0 && !starts_with_wildcard && found != 0 {
            return false;
        }
        offset += found + part.len();
    }

    ends_with_wildcard || value.ends_with(parts.last().copied().unwrap_or_default())
}

fn normalize_model_id(value: &str) -> String {
    value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect()
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UiConfig {
    pub show_tree: bool,
    pub show_artifacts: bool,
    pub show_terminal: bool,
    pub show_debug: bool,
    pub show_host: bool,
    pub theme: String,
    #[serde(default = "defaults::default_log_level")]
    pub log_level: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SecurityConfig {
    pub allowed_commands: Vec<String>,
    pub require_confirmation: bool,
    pub restrict_to_cwd: bool,
    #[serde(skip)]
    pub session_allowed_commands: Vec<String>,
    #[serde(skip)]
    pub session_allowed_tools: Vec<String>,
    /// Session-scoped escape hatch: if true, allow direct repo-mutation primitives even when
    /// selfmod gating is enabled. Not persisted to config.
    #[serde(skip)]
    pub session_allow_unsafe_selfmod: bool,
    #[serde(default = "defaults::default_max_steps")]
    pub max_steps: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VectorDbConfig {
    pub enabled: bool,
    pub qdrant_url: String,
    pub collection: String,
    pub embedding_model: String,
    /// Context length passed to LM Studio when loading the embedding model.
    /// Embedding models need far less context than chat models (512–2048 is typical).
    /// Defaults to 2048.
    #[serde(default = "defaults::default_embed_context_length")]
    pub embedding_context_length: usize,
    pub top_k: usize,
    pub query_timeout_ms: u64,
    #[serde(default = "defaults::default_min_upsert_length")]
    pub min_upsert_length: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct WebConfig {
    pub enabled: bool,
    pub searxng_url: String,
    pub timeout_ms: u64,
    pub min_interval_ms: u64,
    pub cache_ttl_ms: u64,
    pub max_results: usize,
    pub language: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct DocsConfig {
    pub embed_to_vectordb: bool,
    pub vectordb_collection: String,
    pub vectordb_top_k: usize,
    pub chunk_chars: usize,
    /// Minimum total text length (sig + path + docs) required to embed an item into Qdrant.
    /// Items below this threshold are stored in SQLite but skipped for vector embedding.
    pub min_embed_length: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct MemoryConfig {
    pub enabled: bool,
    pub embed_to_vectordb: bool,
    pub vectordb_collection: String,
    pub vectordb_top_k: usize,
    pub max_context_items: usize,
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StorageBackend {
    Sqlite,
    Postgres,
}

impl Default for StorageBackend {
    fn default() -> Self {
        Self::Sqlite
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct StorageConfig {
    #[serde(default)]
    pub backend: StorageBackend,
    #[serde(default)]
    pub sqlite: SqliteStorageConfig,
    #[serde(default)]
    pub postgres: PostgresStorageConfig,
}

impl Default for StorageConfig {
    fn default() -> Self {
        Self {
            backend: StorageBackend::Sqlite,
            sqlite: SqliteStorageConfig::default(),
            postgres: PostgresStorageConfig::default(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct SqliteStorageConfig {
    #[serde(default)]
    pub path: Option<String>,
}

impl Default for SqliteStorageConfig {
    fn default() -> Self {
        Self { path: None }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
pub struct PostgresStorageConfig {
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub schema: String,
    #[serde(default)]
    pub connect_timeout_ms: u64,
}

impl Default for PostgresStorageConfig {
    fn default() -> Self {
        Self {
            url: None,
            schema: "omen".to_string(),
            connect_timeout_ms: 1500,
        }
    }
}

impl Default for VectorDbConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            qdrant_url: "http://localhost:6333".to_string(),
            collection: "omen_memory".to_string(),
            embedding_model: "nomic-embed-text-v1.5".to_string(),
            embedding_context_length: defaults::default_embed_context_length(),
            top_k: 6,
            query_timeout_ms: 450,
            min_upsert_length: defaults::default_min_upsert_length(),
        }
    }
}

impl Default for WebConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            searxng_url: "http://searxng.example.com/searxng".to_string(),
            timeout_ms: 9000,
            min_interval_ms: 1200,
            cache_ttl_ms: 60_000,
            max_results: 8,
            language: None,
        }
    }
}

impl Default for DocsConfig {
    fn default() -> Self {
        Self {
            embed_to_vectordb: false,
            vectordb_collection: "omen_docs".to_string(),
            vectordb_top_k: 8,
            chunk_chars: 1200,
            min_embed_length: 200,
        }
    }
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            embed_to_vectordb: false,
            vectordb_collection: "omen_memory_items".to_string(),
            vectordb_top_k: 8,
            max_context_items: 4,
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            llm: LlmConfig {
                model: "qwen2.5-7b-instruct".to_string(),
                host: "localhost".to_string(),
                port: 1234,
                provider: LlmProviderType::default(),
                api_key: None,
                temperature: 0.7,
                stop_sequences: Vec::new(),
                reasoning_mode: false,
                context_length: defaults::default_context_length(),
                context_safety_margin: defaults::default_context_safety_margin(),
                context_keep_last_messages: defaults::default_context_keep_last_messages(),
                context_summarize: defaults::default_context_summarize(),
                keep_recent_tokens: defaults::default_keep_recent_tokens(),
                kv_cache_offload: true,
                load_profiles: Vec::new(),
                aux_hosts: Vec::new(),
            },
            ui: UiConfig {
                show_tree: true,
                show_artifacts: true,
                show_terminal: false,
                show_debug: true,
                show_host: true,
                theme: "CorporateAmber".to_string(),
                log_level: defaults::default_log_level(),
            },
            security: SecurityConfig {
                allowed_commands: vec![
                    "ls".into(),
                    "cargo build".into(),
                    "cargo test".into(),
                    "python3".into(),
                ],
                require_confirmation: true,
                restrict_to_cwd: true,
                session_allowed_commands: Vec::new(),
                session_allowed_tools: Vec::new(),
                session_allow_unsafe_selfmod: false,
                max_steps: defaults::default_max_steps(),
            },
            selfmod: SelfModConfig::default(),
            vectordb: VectorDbConfig::default(),
            storage: StorageConfig::default(),
            context_pipeline: ContextPipelineConfig::default(),
            context_assembly: ContextAssemblyConfig::default(),
            web: WebConfig::default(),
            docs: DocsConfig::default(),
            memory: MemoryConfig::default(),
            plugins: PluginsConfig::default(),
            snippets: SnippetsConfig::default(),
            research: ResearchConfig::default(),
            mcp: McpConfig::default(),
            epistemic_policy: EpistemicPolicyConfig::default(),
        }
    }
}

impl Config {
    pub fn load_from(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Config::default());
        }
        let yaml = fs::read_to_string(path)?;
        let mut config: Config = serde_yaml::from_str(&yaml).map_err(|e| {
            anyhow::anyhow!(
                "Failed to parse omen.yaml: {}. Please check your syntax.",
                e
            )
        })?;

        // Run migrations if needed
        config.migrate();

        // Validate the configuration
        config.validate()?;

        Ok(config)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        let yaml = serde_yaml::to_string(self)?;
        fs::write(path, yaml)?;
        Ok(())
    }

    pub fn validate(&self) -> Result<()> {
        // LLM Validation
        if self.llm.host.is_empty() {
            return Err(anyhow::anyhow!("Config error: llm.host cannot be empty"));
        }
        if self.llm.port == 0 {
            return Err(anyhow::anyhow!("Config error: llm.port cannot be 0"));
        }
        if self.llm.context_length < 512 {
            return Err(anyhow::anyhow!(
                "Config error: llm.context_length must be at least 512"
            ));
        }
        if self.llm.temperature < 0.0 || self.llm.temperature > 2.0 {
            return Err(anyhow::anyhow!(
                "Config error: llm.temperature must be between 0.0 and 2.0"
            ));
        }
        for profile in &self.llm.load_profiles {
            if profile.name.trim().is_empty() && profile.model_patterns.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: llm.load_profiles entries need a name or model_patterns"
                ));
            }
            if let Some(context_length) = profile.context_length {
                if context_length < 512 {
                    let profile_name = if profile.name.trim().is_empty() {
                        "(unnamed)"
                    } else {
                        profile.name.as_str()
                    };
                    return Err(anyhow::anyhow!(
                        "Config error: llm.load_profiles.{} context_length must be at least 512",
                        profile_name
                    ));
                }
            }
            if matches!(profile.eval_batch_size, Some(0)) {
                return Err(anyhow::anyhow!(
                    "Config error: llm.load_profiles eval_batch_size must be greater than 0"
                ));
            }
            if matches!(profile.num_experts, Some(0)) {
                return Err(anyhow::anyhow!(
                    "Config error: llm.load_profiles num_experts must be greater than 0"
                ));
            }
        }

        selfmod_moa::validate(&self.selfmod)?;

        // VectorDB Validation
        if self.vectordb.enabled {
            if self.vectordb.qdrant_url.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: vectordb is enabled but qdrant_url is empty"
                ));
            }
            if self.vectordb.collection.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: vectordb is enabled but collection name is empty"
                ));
            }
        }

        // Web Validation
        if self.web.enabled {
            if self.web.searxng_url.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: web research is enabled but searxng_url is empty"
                ));
            }
        }

        // MCP Validation
        for server in &self.mcp.servers {
            if server.name.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: MCP server name cannot be empty"
                ));
            }
            if server.transport == McpTransport::Stdio && server.command.is_empty() {
                return Err(anyhow::anyhow!(
                    "Config error: MCP server '{}' uses stdio but command is empty",
                    server.name
                ));
            }
            if server.transport == McpTransport::Sse && server.url.is_none() {
                return Err(anyhow::anyhow!(
                    "Config error: MCP server '{}' uses sse but url is missing",
                    server.name
                ));
            }
        }

        Ok(())
    }

    /// Run config migrations to ensure all fields have sensible defaults.
    fn migrate(&mut self) {
        // Future migrations would check a version field and apply transformations.
        // For now, ensure all sections have their defaults via #[serde(default)].
        // This is a no-op but provides a hook for future version migrations.
        let _ = CURRENT_CONFIG_VERSION;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llm_load_profile_resolves_matching_model_pattern() {
        let mut llm = Config::default().llm;
        llm.context_length = 4096;
        llm.kv_cache_offload = true;
        llm.load_profiles = vec![LlmLoadProfile {
            name: "large-qwen".to_string(),
            model_patterns: vec!["*qwen3-coder*".to_string()],
            context_length: Some(32768),
            kv_cache_offload: Some(false),
            eval_batch_size: Some(1024),
            flash_attention: Some(true),
            num_experts: Some(8),
        }];

        let resolved = llm.resolve_load_profile("lmstudio-community/Qwen3-Coder-30B-A3B-GGUF");

        assert_eq!(resolved.profile_name.as_deref(), Some("large-qwen"));
        assert_eq!(resolved.context_length, 32768);
        assert!(!resolved.kv_cache_offload);
        assert_eq!(resolved.eval_batch_size, Some(1024));
        assert_eq!(resolved.flash_attention, Some(true));
        assert_eq!(resolved.num_experts, Some(8));
    }

    #[test]
    fn llm_load_profile_falls_back_to_base_llm_config() {
        let mut llm = Config::default().llm;
        llm.context_length = 8192;
        llm.kv_cache_offload = false;
        llm.load_profiles = vec![LlmLoadProfile {
            name: "tiny".to_string(),
            model_patterns: vec!["tiny-model".to_string()],
            context_length: Some(1024),
            kv_cache_offload: Some(true),
            eval_batch_size: None,
            flash_attention: None,
            num_experts: None,
        }];

        let resolved = llm.resolve_load_profile("other-model");

        assert_eq!(resolved.profile_name, None);
        assert_eq!(resolved.context_length, 8192);
        assert!(!resolved.kv_cache_offload);
        assert_eq!(resolved.eval_batch_size, None);
    }

    #[test]
    fn applying_load_profile_updates_runtime_context_fields() {
        let mut llm = Config::default().llm;
        llm.load_profiles = vec![LlmLoadProfile {
            name: "coder".to_string(),
            model_patterns: vec!["coder".to_string()],
            context_length: Some(16384),
            kv_cache_offload: Some(false),
            eval_batch_size: None,
            flash_attention: None,
            num_experts: None,
        }];

        let resolved = llm.apply_load_profile_for_model("qwen-coder");

        assert_eq!(resolved.context_length, 16384);
        assert_eq!(llm.context_length, 16384);
        assert!(!llm.kv_cache_offload);
    }

    #[test]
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
}
