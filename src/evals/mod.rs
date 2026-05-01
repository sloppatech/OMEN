mod analysis;
mod artifacts;
mod catalog;
mod cognition;
mod compute;
mod history;
mod runner;
mod search;
mod suite;
mod types;

#[allow(unused_imports)]
pub use analysis::analyze_result;
#[allow(unused_imports)]
pub use artifacts::{
    append_audit_line, cognition_lessons_path, eval_index_path, evals_root_dir,
    load_analysis_from_pointer, load_cognition_lessons_sync, load_latest_pointer,
    load_result_from_pointer, make_run_id, repo_root_dir, run_dir, search_run_dir, suite_root_dir,
    suite_run_dir, suite_search_run_dir, try_git_revision, write_json,
};
#[allow(unused_imports)]
pub use catalog::{
    eval_definition, suite_definition, EvalDefinition, EvalExecutionMode, EvalId,
    EvalSuiteDefinition, EvalSuiteMemberDefinition, SuiteId,
};
pub use cognition::persist_raw_lessons;
pub use compute::compute_eval;
pub use runner::{analyze_eval_run, run_eval};
pub use search::{run_suite_search, run_variant_search};
pub use suite::run_eval_suite;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_ids_parse_case_insensitively() {
        assert_eq!(
            EvalId::parse("exp_001_menu_toggle"),
            Some(EvalId::Exp001MenuToggle)
        );
        assert_eq!(
            EvalId::parse("EVAL_102_DOCS_RETRIEVAL_RELEVANCE"),
            Some(EvalId::Eval102DocsRetrievalRelevance)
        );
    }

    #[test]
    fn suite_ids_parse_case_insensitively() {
        assert_eq!(
            SuiteId::parse("suite_101_general_closed_loop"),
            Some(SuiteId::Suite101GeneralClosedLoop)
        );
    }
}
