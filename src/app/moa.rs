use crate::app_core::multi_agent::moa_selfmod::MoaSelectionReport;

pub fn format_moa_selection(r: &MoaSelectionReport) -> String {
    format!(
        "selected {}/{} (temp={}; size_est={}; discarded: no_toolcall={}, invalid_tool_count={}, wrong_tool={}, schema_invalid={})",
        r.selected_index + 1,
        r.candidate_count,
        r.selected_temperature
            .map(|t| format!("{:.2}", t))
            .unwrap_or_else(|| "n/a".to_string()),
        r.selected_size_est,
        r.discarded_no_toolcall,
        r.discarded_invalid_tool_count,
        r.discarded_wrong_tool,
        r.discarded_schema_invalid
    )
}
