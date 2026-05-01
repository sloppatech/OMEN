use super::seen_set::SeenSet;
use super::{ArtifactKind, ArtifactPriority, ContextArtifact};
use std::collections::{HashMap, HashSet};

/// Why an artifact was excluded from a PromptAssemblyPlan.
#[derive(Debug, Clone)]
pub enum DropReason {
    /// Identical source+content was already included this session.
    Deduplicated,
    /// Including this artifact would exceed the token budget.
    BudgetExceeded,
    /// A higher-priority artifact occupied the available budget.
    LowerPriority,
    /// A delta artifact for the same source superseded this full copy.
    SupersededByDelta,
    /// Raw text was required but unavailable; artifact skipped rather than using compressed form.
    ForcedRawMissing,
}

impl std::fmt::Display for DropReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Self::Deduplicated => "deduped",
            Self::BudgetExceeded => "budget",
            Self::LowerPriority => "lower_priority",
            Self::SupersededByDelta => "superseded_by_delta",
            Self::ForcedRawMissing => "forced_raw_missing",
        };
        f.write_str(s)
    }
}

#[derive(Debug, Clone)]
pub struct DroppedArtifact {
    pub artifact: ContextArtifact,
    pub reason: DropReason,
}

/// The output of a single prompt-assembly pass: what was included, what was
/// dropped and why, and a per-kind token breakdown for audit/debug.
#[derive(Debug, Default)]
pub struct PromptAssemblyPlan {
    pub included: Vec<ContextArtifact>,
    pub dropped: Vec<DroppedArtifact>,
    /// Token totals per artifact kind across all included artifacts.
    pub token_totals: HashMap<ArtifactKind, usize>,
}

impl PromptAssemblyPlan {
    pub fn total_tokens(&self) -> usize {
        self.included.iter().map(|a| a.token_estimate).sum()
    }

    /// Short audit summary suitable for a log line or debug pane.
    pub fn summary(&self) -> String {
        let kinds: Vec<String> = self
            .token_totals
            .iter()
            .map(|(k, t)| format!("{}={}", k, t))
            .collect();
        format!(
            "included={} dropped={} total_tokens={} [{}]",
            self.included.len(),
            self.dropped.len(),
            self.total_tokens(),
            kinds.join(", ")
        )
    }
}

/// Gathers candidate artifacts, deduplicates against `seen`, and packs them
/// into a `PromptAssemblyPlan` within `token_budget`.
///
/// Ordering contract (per ADR 0018 §2):
///   1. Critical priority artifacts always pass budget checks.
///   2. Remaining artifacts are sorted High → Low and packed greedily.
///   3. Artifacts with identical source+content_hash are deduplicated.
pub struct ContextAssembler {
    pub token_budget: usize,
    pub dedup_enabled: bool,
    pub forced_raw_kinds: HashSet<ArtifactKind>,
}

impl ContextAssembler {
    pub fn new(token_budget: usize) -> Self {
        Self {
            token_budget,
            dedup_enabled: true,
            forced_raw_kinds: HashSet::new(),
        }
    }

    pub fn with_dedup(mut self, dedup_enabled: bool) -> Self {
        self.dedup_enabled = dedup_enabled;
        self
    }

    pub fn with_forced_raw_kinds(mut self, kinds: HashSet<ArtifactKind>) -> Self {
        self.forced_raw_kinds = kinds;
        self
    }

    pub fn assemble(
        &self,
        mut candidates: Vec<ContextArtifact>,
        seen: &mut SeenSet,
    ) -> PromptAssemblyPlan {
        let mut plan = PromptAssemblyPlan::default();
        let mut tokens_used: usize = 0;

        // Stable sort: Critical first, then High, Medium, Low.
        // Preserve original order within the same priority tier.
        candidates.sort_by(|a, b| a.priority.cmp(&b.priority));

        for artifact in candidates {
            if self.forced_raw_kinds.contains(&artifact.kind)
                && artifact.compression_mode != super::CompressionMode::Raw
            {
                plan.dropped.push(DroppedArtifact {
                    artifact,
                    reason: DropReason::ForcedRawMissing,
                });
                continue;
            }

            // --- Deduplication ---
            if self.dedup_enabled
                && artifact.priority != ArtifactPriority::Critical
                && seen.is_duplicate(&artifact.source, &artifact.content_hash)
            {
                plan.dropped.push(DroppedArtifact {
                    artifact,
                    reason: DropReason::Deduplicated,
                });
                continue;
            }

            // --- Budget gate (Critical artifacts bypass) ---
            if artifact.priority != ArtifactPriority::Critical
                && tokens_used + artifact.token_estimate > self.token_budget
            {
                plan.dropped.push(DroppedArtifact {
                    artifact,
                    reason: DropReason::BudgetExceeded,
                });
                continue;
            }

            tokens_used += artifact.token_estimate;
            *plan.token_totals.entry(artifact.kind.clone()).or_insert(0) += artifact.token_estimate;

            seen.record(
                &artifact.source,
                &artifact.compression_mode,
                artifact.basis_hash.clone(),
                &artifact.content_hash,
            );

            plan.included.push(artifact);
        }

        plan
    }
}
