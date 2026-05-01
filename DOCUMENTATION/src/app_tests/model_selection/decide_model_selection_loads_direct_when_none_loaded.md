## decide_model_selection_loads_direct_when_none_loaded

**Syntax:**
```rs
fn decide_model_selection_loads_direct_when_none_loaded()
```

**Description:**
Unit test that verifies `decide_model_selection` returns `LoadDirect` when no models are currently loaded and a model ID is requested.

**Parameters:**
- *None (test function)*

**Example:**
```rs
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
```

**Test Result:**
Verifies that `decide_model_selection(&inv, "b", "embed")` returns `ModelSelectionDecision::LoadDirect` when all models have zero loaded instances.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [decide_model_selection_prefers_activating_already_loaded_target](decide_model_selection_prefers_activating_already_loaded_target.md)
- [decide_model_selection_prompts_when_another_model_is_loaded](decide_model_selection_prompts_when_another_model_is_loaded.md)
<!-- OMEN:SEE_ALSO:END -->
