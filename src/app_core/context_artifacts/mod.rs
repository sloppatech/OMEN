use sha2::{Digest, Sha256};

pub mod assembly;
pub mod seen_set;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ArtifactKind {
    ToolRouter,
    EpistemicPolicy,
    ActivePlan,
    Scp,
    RepoMap,
    RepoMapFocus,
    Docs,
    Memory,
    Retrieval,
    FileMap,
    FileFocus,
    FileDelta,
    ShellSummary,
    DiagnosticSummary,
    RawFile,
    RawCommand,
}

impl std::fmt::Display for ArtifactKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::ToolRouter => "tool_router",
            Self::EpistemicPolicy => "epistemic_policy",
            Self::ActivePlan => "active_plan",
            Self::Scp => "scp",
            Self::RepoMap => "repo_map",
            Self::RepoMapFocus => "repo_map_focus",
            Self::Docs => "docs",
            Self::Memory => "memory",
            Self::Retrieval => "retrieval",
            Self::FileMap => "file_map",
            Self::FileFocus => "file_focus",
            Self::FileDelta => "file_delta",
            Self::ShellSummary => "shell_summary",
            Self::DiagnosticSummary => "diagnostic_summary",
            Self::RawFile => "raw_file",
            Self::RawCommand => "raw_command",
        };
        f.write_str(s)
    }
}

/// How a context artifact was produced from its source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompressionMode {
    /// Full source text, unchanged.
    Raw,
    /// Compact structural summary: exports, imports, notable symbols, line count.
    Map,
    /// Only lines/sections relevant to a symbol, error span, or query result.
    Focus,
    /// Only changes since a known basis hash or last-seen version.
    Delta,
    /// Structural map plus small exact snippets at referenced loci.
    Hybrid,
}

impl std::fmt::Display for CompressionMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Raw => "raw",
            Self::Map => "map",
            Self::Focus => "focus",
            Self::Delta => "delta",
            Self::Hybrid => "hybrid",
        };
        f.write_str(s)
    }
}

/// Determines packing order and budget eviction priority.
/// Lower numeric value = higher priority (packed first, evicted last).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArtifactPriority {
    /// Never evicted regardless of budget (system prompt, tool router, active plan).
    Critical = 0,
    High = 1,
    Medium = 2,
    Low = 3,
}

/// A normalized, agent-visible context item with provenance and token accounting.
#[derive(Debug, Clone)]
pub struct ContextArtifact {
    pub kind: ArtifactKind,
    /// Stable identifier for the source (file path, tool name, query string, etc.).
    pub source: String,
    pub content: String,
    /// SHA-256 hex of `content` — stable across runs for dedup and delta tracking.
    pub content_hash: String,
    /// Hash of the version this artifact was diffed against, if `compression_mode == Delta`.
    pub basis_hash: Option<String>,
    /// Human-readable label for the delta basis (e.g. a commit SHA or prior content_hash).
    pub delta_from: Option<String>,
    pub token_estimate: usize,
    pub compression_mode: CompressionMode,
    pub priority: ArtifactPriority,
    /// Free-form provenance string for audit (e.g. "scp_build v2 / session abc123").
    pub provenance: String,
}

impl ContextArtifact {
    pub fn new(
        kind: ArtifactKind,
        source: impl Into<String>,
        content: impl Into<String>,
        compression_mode: CompressionMode,
        priority: ArtifactPriority,
    ) -> Self {
        let content = content.into();
        let content_hash = hash_content(&content);
        let token_estimate = estimate_tokens(content.len());
        Self {
            kind,
            source: source.into(),
            content,
            content_hash,
            basis_hash: None,
            delta_from: None,
            token_estimate,
            compression_mode,
            priority,
            provenance: String::new(),
        }
    }

    pub fn with_basis(mut self, basis_hash: impl Into<String>) -> Self {
        self.basis_hash = Some(basis_hash.into());
        self
    }

    pub fn with_delta_from(mut self, delta_from: impl Into<String>) -> Self {
        self.delta_from = Some(delta_from.into());
        self
    }

    pub fn with_provenance(mut self, provenance: impl Into<String>) -> Self {
        self.provenance = provenance.into();
        self
    }
}

/// Stable SHA-256 hex hash suitable for delta tracking and cross-session dedup.
pub fn hash_content(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    format!("{:x}", hasher.finalize())
}

/// 4 chars ≈ 1 token heuristic, consistent with the rest of the codebase.
pub fn estimate_tokens(char_count: usize) -> usize {
    (char_count / 4).max(1)
}
