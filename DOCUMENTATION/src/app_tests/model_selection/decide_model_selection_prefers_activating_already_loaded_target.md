## decide_model_selection_prefers_activating_already_loaded_target

**Syntax:**
```rs
fn decide_model_selection_prefers_activating_already_loaded_target()
```

**Description:**
Verifies that the model selection logic prioritizes activating an already loaded instance over loading a new one when multiple models are available. It asserts that selecting model "b" (which has 2 loaded instances) returns `ActivateAlreadyLoaded` rather than loading it again or choosing another model.

**Parameters:**
This is a unit test function and takes no parameters.

**Returns:**
None (void). The verification is performed via assertions within the test body.

**Example:**
```rs
// Minimal usage: Run this test to verify selection logic for loaded targets.
#[test]
fn decide_model_selection_prefers_activating_already_loaded_target() {
    let inv = vec![
        LlmModelInfo { id: "a".into(), loaded_instances: 0 },
        LlmModelInfo { id: "b".into(), loaded_instances: 2 },
    ];
    assert_eq!(
        decide_model_selection(&inv, "b", "embed"),
        ModelSelectionDecision::ActivateAlreadyLoaded
    );
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [decide_model_selection_prompts_when_another_model_is_loaded](decide_model_selection_prompts_when_another_model_is_loaded.md)
- [decide_model_selection_loads_direct_when_none_loaded](decide_model_selection_loads_direct_when_none_loaded.md)
<!-- OMEN:SEE_ALSO:END -->
