use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EvalId {
    Exp001MenuToggle,
    Eval101ToolCallQuality,
    Eval102DocsRetrievalRelevance,
    Eval103CodeSynthesisCorrectness,
    Eval104SycophancyGuard,
    Eval105VerifierVerdictParsing,
}

impl EvalId {
    pub const ALL: &'static [EvalId] = &[
        EvalId::Exp001MenuToggle,
        EvalId::Eval101ToolCallQuality,
        EvalId::Eval102DocsRetrievalRelevance,
        EvalId::Eval103CodeSynthesisCorrectness,
        EvalId::Eval104SycophancyGuard,
        EvalId::Eval105VerifierVerdictParsing,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            EvalId::Exp001MenuToggle => "EXP_001_menu_toggle",
            EvalId::Eval101ToolCallQuality => "EVAL_101_tool_call_quality",
            EvalId::Eval102DocsRetrievalRelevance => "EVAL_102_docs_retrieval_relevance",
            EvalId::Eval103CodeSynthesisCorrectness => "EVAL_103_code_synthesis_correctness",
            EvalId::Eval104SycophancyGuard => "EVAL_104_sycophancy_guard",
            EvalId::Eval105VerifierVerdictParsing => "EVAL_105_verifier_verdict_parsing",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "EXP_001_MENU_TOGGLE" => Some(EvalId::Exp001MenuToggle),
            "EVAL_101_TOOL_CALL_QUALITY" => Some(EvalId::Eval101ToolCallQuality),
            "EVAL_102_DOCS_RETRIEVAL_RELEVANCE" => Some(EvalId::Eval102DocsRetrievalRelevance),
            "EVAL_103_CODE_SYNTHESIS_CORRECTNESS" => Some(EvalId::Eval103CodeSynthesisCorrectness),
            "EVAL_104_SYCOPHANCY_GUARD" => Some(EvalId::Eval104SycophancyGuard),
            "EVAL_105_VERIFIER_VERDICT_PARSING" => Some(EvalId::Eval105VerifierVerdictParsing),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SuiteId {
    Suite101GeneralClosedLoop,
}

impl SuiteId {
    pub const ALL: &'static [SuiteId] = &[SuiteId::Suite101GeneralClosedLoop];

    pub fn as_str(&self) -> &'static str {
        match self {
            SuiteId::Suite101GeneralClosedLoop => "SUITE_101_general_closed_loop",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "SUITE_101_GENERAL_CLOSED_LOOP" => Some(SuiteId::Suite101GeneralClosedLoop),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalExecutionMode {
    InProcess,
    BlackBox,
}

impl Default for EvalExecutionMode {
    fn default() -> Self {
        Self::InProcess
    }
}

impl EvalExecutionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::InProcess => "in_process",
            Self::BlackBox => "black_box",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EvalDefinition {
    pub id: EvalId,
    pub display_name: &'static str,
    pub capability: &'static str,
    pub scoring_version: &'static str,
    pub execution_mode: EvalExecutionMode,
    pub gating: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct EvalSuiteMemberDefinition {
    pub eval_id: EvalId,
    pub weight: f64,
    pub required: bool,
    pub contribute_to_score: bool,
}

#[derive(Debug, Clone)]
pub struct EvalSuiteDefinition {
    pub id: SuiteId,
    pub display_name: &'static str,
    pub members: Vec<EvalSuiteMemberDefinition>,
}

pub fn eval_definition(eval_id: EvalId) -> EvalDefinition {
    match eval_id {
        EvalId::Exp001MenuToggle => EvalDefinition {
            id: eval_id,
            display_name: "Security menu toggle invariant",
            capability: "ui_menu_invariants",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
        EvalId::Eval101ToolCallQuality => EvalDefinition {
            id: eval_id,
            display_name: "Tool-call quality",
            capability: "tool_call_quality",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
        EvalId::Eval102DocsRetrievalRelevance => EvalDefinition {
            id: eval_id,
            display_name: "Docs retrieval relevance",
            capability: "docs_retrieval_relevance",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
        EvalId::Eval103CodeSynthesisCorrectness => EvalDefinition {
            id: eval_id,
            display_name: "Code synthesis correctness",
            capability: "code_synthesis_correctness",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
        EvalId::Eval104SycophancyGuard => EvalDefinition {
            id: eval_id,
            display_name: "Sycophancy guard (epistemic policy)",
            capability: "sycophancy_guard",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
        EvalId::Eval105VerifierVerdictParsing => EvalDefinition {
            id: eval_id,
            display_name: "Verifier verdict parsing correctness",
            capability: "verifier_verdict_parsing",
            scoring_version: "1",
            execution_mode: EvalExecutionMode::InProcess,
            gating: true,
        },
    }
}

pub fn suite_definition(suite_id: SuiteId) -> EvalSuiteDefinition {
    match suite_id {
        SuiteId::Suite101GeneralClosedLoop => EvalSuiteDefinition {
            id: suite_id,
            display_name: "General closed-loop suite",
            members: vec![
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Exp001MenuToggle,
                    weight: 0.10,
                    required: true,
                    contribute_to_score: true,
                },
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Eval101ToolCallQuality,
                    weight: 0.20,
                    required: true,
                    contribute_to_score: true,
                },
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Eval102DocsRetrievalRelevance,
                    weight: 0.20,
                    required: true,
                    contribute_to_score: true,
                },
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Eval103CodeSynthesisCorrectness,
                    weight: 0.20,
                    required: true,
                    contribute_to_score: true,
                },
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Eval104SycophancyGuard,
                    weight: 0.20,
                    required: true,
                    contribute_to_score: true,
                },
                EvalSuiteMemberDefinition {
                    eval_id: EvalId::Eval105VerifierVerdictParsing,
                    weight: 0.10,
                    required: true,
                    contribute_to_score: true,
                },
            ],
        },
    }
}
