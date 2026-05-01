use super::*;

#[test]
fn decide_model_selection_prefers_activating_already_loaded_target() {
    let inv = vec![
        crate::app_core::interfaces::LlmModelInfo {
            id: "a".into(),
            loaded_instances: 0,
        },
        crate::app_core::interfaces::LlmModelInfo {
            id: "b".into(),
            loaded_instances: 2,
        },
    ];
    assert_eq!(
        decide_model_selection(&inv, "b", "embed"),
        ModelSelectionDecision::ActivateAlreadyLoaded
    );
}

#[test]
fn decide_model_selection_prompts_when_another_model_is_loaded() {
    let inv = vec![crate::app_core::interfaces::LlmModelInfo {
        id: "loaded".into(),
        loaded_instances: 1,
    }];
    assert_eq!(
        decide_model_selection(&inv, "new", "embed"),
        ModelSelectionDecision::PromptUnloadAndLoad
    );
}

#[test]
fn decide_model_selection_loads_direct_when_none_loaded() {
    let inv = vec![
        crate::app_core::interfaces::LlmModelInfo {
            id: "a".into(),
            loaded_instances: 0,
        },
        crate::app_core::interfaces::LlmModelInfo {
            id: "b".into(),
            loaded_instances: 0,
        },
    ];
    assert_eq!(
        decide_model_selection(&inv, "b", "embed"),
        ModelSelectionDecision::LoadDirect
    );
}
