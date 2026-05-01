## decide_model_selection_prompts_when_another_model_is_loaded

**Syntax:**
```rs
fn decide_model_selection_prompts_when_another_model_is_loaded()
```

**Description:**
This test function verifies that the system correctly selects a "PromptUnloadAndLoad" strategy when a new model is requested while another instance of the same type is currently loaded. It simulates an environment where one LLM instance exists and asserts the decision logic handles the transition appropriately.

**Parameters:**
None.

**Example:**
```rs
// Minimal usage example within the test suite context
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
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [decide_model_selection_prefers_activating_already_loaded_target](decide_model_selection_prefers_activating_already_loaded_target.md)
- [decide_model_selection_loads_direct_when_none_loaded](decide_model_selection_loads_direct_when_none_loaded.md)
<!-- OMEN:SEE_ALSO:END -->
