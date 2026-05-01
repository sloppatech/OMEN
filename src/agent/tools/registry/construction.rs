use super::super::{ReadTracker, Tool};
use crate::agent::plan::SharedPlan;
use std::path::PathBuf;
use std::sync::atomic::AtomicUsize;
use std::sync::Arc;

pub fn build_tools(
    tracker: Arc<parking_lot::Mutex<ReadTracker>>,
    context_tokens: Arc<AtomicUsize>,
    seen_artifact_count: Arc<AtomicUsize>,
    plugins_dir: Option<PathBuf>,
    plan: SharedPlan,
    event_bus: Option<Arc<crate::app_core::bus::EventBus>>,
) -> Vec<Box<dyn Tool>> {
    let mut tools: Vec<Box<dyn Tool>> = vec![
        Box::new(super::super::FileReadTool {
            tracker: tracker.clone(),
        }),
        Box::new(super::super::FileWriteTool {
            tracker: tracker.clone(),
        }),
        Box::new(super::super::FileAppendTool),
        Box::new(super::super::SearchReplaceTool {
            tracker: tracker.clone(),
        }),
        Box::new(super::super::LsTool),
        Box::new(super::super::ShellTool),
        Box::new(super::super::WebSearchTool),
        Box::new(super::super::ReadUrlTool),
        Box::new(super::super::DocsSearchTool),
        Box::new(super::super::DocsSemanticSearchTool),
        Box::new(super::super::DocsListIngestedTool),
        Box::new(super::super::DocsIngestRustdocJsonTool),
        Box::new(super::super::DocsIngestDirectoryTool {
            event_bus: event_bus.clone(),
        }),
        Box::new(super::super::MemoryAddTool),
        Box::new(super::super::MemorySearchTool),
        Box::new(super::super::CodebaseIndexTool {
            event_bus: event_bus.clone(),
        }),
        Box::new(super::super::IndexStatusTool),
        Box::new(super::super::RepoMapTool),
        Box::new(super::super::RepoMapLiteTool),
        Box::new(super::super::RepoMapFocusTool),
        Box::new(super::super::GraphIndexTool),
        Box::new(super::super::ScpBuildTool),
        Box::new(super::super::ScpLoadTool),
        Box::new(super::super::ScpListTool),
        Box::new(super::super::ScpPlanTool),
        Box::new(super::super::ContextExplainTool),
        Box::new(super::super::AstNitSerializeTool),
        Box::new(super::super::AstNistSerializeTool),
        Box::new(super::super::ImpactAnalyzeTool),
        Box::new(super::super::GrepFilesTool),
        Box::new(super::super::CodebaseSearchTool),
        Box::new(super::super::CodebaseSearchSymbolTool),
        Box::new(super::super::FileDiffTool),
        Box::new(super::super::GitStatusTool),
        Box::new(super::super::GitDiffTool),
        Box::new(super::super::GitLogTool),
        Box::new(super::super::MemoryDeleteTool),
        Box::new(super::super::MemoryUpdateTool),
        Box::new(super::super::ContextStatusTool {
            tokens_used: context_tokens,
            seen_artifact_count,
        }),
        Box::new(super::super::DeepResearchTool),
        Box::new(super::super::CreatePlanTool { plan: plan.clone() }),
        Box::new(super::super::AdvancePlanTool { plan }),
        Box::new(super::super::DocumentCodebaseTool {
            event_bus: event_bus.clone(),
        }),
        Box::new(super::super::SelfModPlanTool),
        Box::new(super::super::SelfModApplyTool),
        Box::new(super::super::SelfModCleanupTool),
    ];

    if let Some(dir) = plugins_dir {
        tools.extend(super::super::load_script_tools(&dir));
    }

    tools
}

pub fn cached_descriptions(tools: &[Box<dyn Tool>]) -> String {
    tools
        .iter()
        .map(|t| {
            format!(
                "- {}: {} (params: {})",
                t.name(),
                t.description(),
                serde_json::to_string(&t.schema()).unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
