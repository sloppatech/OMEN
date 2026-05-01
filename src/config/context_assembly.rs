use serde::{Deserialize, Serialize};

/// Profile selected for a single prompt-assembly pass.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ContextAssemblyProfileKind {
    Planning,
    Debugging,
    PatchGeneration,
    DocsOrSummary,
    EvalOrReplay,
}

impl ContextAssemblyProfileKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planning => "planning",
            Self::Debugging => "debugging",
            Self::PatchGeneration => "patch_generation",
            Self::DocsOrSummary => "docs_or_summary",
            Self::EvalOrReplay => "eval_or_replay",
        }
    }
}

impl std::fmt::Display for ContextAssemblyProfileKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct ContextAssemblyProfileConfig {
    /// Percentage of `ContextAssemblyConfig.max_assembly_tokens` allocated to this profile.
    pub budget_pct: usize,
    /// Prefer compressed artifact forms for this profile.
    pub prefer_compressed: bool,
    /// Artifact kind labels to bump one priority tier for this profile.
    pub boost_kinds: Vec<String>,
    /// Artifact kind labels that must be raw; compressed forms are dropped if no raw form exists.
    pub force_raw_kinds: Vec<String>,
}

impl ContextAssemblyProfileConfig {
    pub fn for_kind(kind: ContextAssemblyProfileKind) -> Self {
        match kind {
            ContextAssemblyProfileKind::Planning => Self {
                budget_pct: 100,
                prefer_compressed: true,
                boost_kinds: vec![
                    "scp".to_string(),
                    "repo_map".to_string(),
                    "repo_map_focus".to_string(),
                    "docs".to_string(),
                    "memory".to_string(),
                    "retrieval".to_string(),
                ],
                force_raw_kinds: Vec::new(),
            },
            ContextAssemblyProfileKind::Debugging => Self {
                budget_pct: 100,
                prefer_compressed: true,
                boost_kinds: vec![
                    "shell_summary".to_string(),
                    "diagnostic_summary".to_string(),
                    "file_focus".to_string(),
                    "file_delta".to_string(),
                ],
                force_raw_kinds: Vec::new(),
            },
            ContextAssemblyProfileKind::PatchGeneration => Self {
                budget_pct: 90,
                prefer_compressed: false,
                boost_kinds: vec![
                    "raw_file".to_string(),
                    "file_focus".to_string(),
                    "file_delta".to_string(),
                    "scp".to_string(),
                ],
                force_raw_kinds: vec!["raw_file".to_string()],
            },
            ContextAssemblyProfileKind::DocsOrSummary => Self {
                budget_pct: 80,
                prefer_compressed: true,
                boost_kinds: vec![
                    "docs".to_string(),
                    "repo_map".to_string(),
                    "repo_map_focus".to_string(),
                    "scp".to_string(),
                ],
                force_raw_kinds: Vec::new(),
            },
            ContextAssemblyProfileKind::EvalOrReplay => Self {
                budget_pct: 100,
                prefer_compressed: true,
                boost_kinds: vec![
                    "shell_summary".to_string(),
                    "raw_command".to_string(),
                    "diagnostic_summary".to_string(),
                    "retrieval".to_string(),
                    "scp".to_string(),
                ],
                force_raw_kinds: Vec::new(),
            },
        }
    }
}

impl Default for ContextAssemblyProfileConfig {
    fn default() -> Self {
        Self::for_kind(ContextAssemblyProfileKind::Planning)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct ContextAssemblyProfilesConfig {
    pub planning: ContextAssemblyProfileConfig,
    pub debugging: ContextAssemblyProfileConfig,
    pub patch_generation: ContextAssemblyProfileConfig,
    pub docs_or_summary: ContextAssemblyProfileConfig,
    pub eval_or_replay: ContextAssemblyProfileConfig,
}

impl ContextAssemblyProfilesConfig {
    pub fn for_kind(&self, kind: ContextAssemblyProfileKind) -> &ContextAssemblyProfileConfig {
        match kind {
            ContextAssemblyProfileKind::Planning => &self.planning,
            ContextAssemblyProfileKind::Debugging => &self.debugging,
            ContextAssemblyProfileKind::PatchGeneration => &self.patch_generation,
            ContextAssemblyProfileKind::DocsOrSummary => &self.docs_or_summary,
            ContextAssemblyProfileKind::EvalOrReplay => &self.eval_or_replay,
        }
    }
}

impl Default for ContextAssemblyProfilesConfig {
    fn default() -> Self {
        Self {
            planning: ContextAssemblyProfileConfig::for_kind(ContextAssemblyProfileKind::Planning),
            debugging: ContextAssemblyProfileConfig::for_kind(
                ContextAssemblyProfileKind::Debugging,
            ),
            patch_generation: ContextAssemblyProfileConfig::for_kind(
                ContextAssemblyProfileKind::PatchGeneration,
            ),
            docs_or_summary: ContextAssemblyProfileConfig::for_kind(
                ContextAssemblyProfileKind::DocsOrSummary,
            ),
            eval_or_replay: ContextAssemblyProfileConfig::for_kind(
                ContextAssemblyProfileKind::EvalOrReplay,
            ),
        }
    }
}

/// Policy for the secondary context I/O efficiency layer (ADR 0018).
///
/// This governs budgeted prompt assembly, deduplication, and shell/diagnostic
/// compression. It is separate from `context_pipeline`, which remains the
/// SCP-specific builder.
#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct ContextAssemblyConfig {
    pub enabled: bool,
    /// Prefer compressed artifact representations (map/focus/delta/hybrid) over raw by default.
    pub prefer_compressed: bool,
    /// Deduplicate artifacts by stable content hash before packing.
    pub dedup_enabled: bool,
    /// Compress shell/command output before exposing to the model.
    pub shell_compression_enabled: bool,
    /// Maximum number of seen-content entries tracked per session.
    pub max_seen_artifacts: usize,
    /// How to handle low-confidence compression or missing delta basis.
    /// "safe" = fall back to raw; "strict" = drop artifact and warn.
    pub raw_fallback_policy: String,
    /// Token budget for prompt assembly across all non-conversation artifacts.
    /// Conversation history is paged separately by compaction.
    pub max_assembly_tokens: usize,
    /// Per-use-case packing profiles that refine budgets and artifact preferences.
    pub profiles: ContextAssemblyProfilesConfig,
}

impl Default for ContextAssemblyConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            prefer_compressed: true,
            dedup_enabled: true,
            shell_compression_enabled: true,
            max_seen_artifacts: 200,
            raw_fallback_policy: "safe".to_string(),
            max_assembly_tokens: 12_000,
            profiles: ContextAssemblyProfilesConfig::default(),
        }
    }
}
