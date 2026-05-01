# Module: `src/app_tests`

## Purpose
This module contains unit tests and integration harnesses verifying the correctness of model selection logic (`decide_model_selection`) and UI invariant behavior (menu toggling, security labels). It ensures that state transitions between loading, activating, and prompting for unloading occur as expected without blocking execution during standard evaluation.

## Architecture
The module leverages a `super` dependency to access application internals. Test functions are organized into two primary logical groups: 1. **Model Selection Logic**: Tests in `model_selection.rs` validate the decision engine's output (`LoadDirect`, `ActivateAlreadyLoaded`, `PromptUnloadAndLoad`) based on current system state (loaded instances, requested IDs). 2. **UI and Invariant Testing**: Tests in `menu_toggle_invariant.rs` evaluate non-blocking behavior for menu toggles and label synchronization with security configurations.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`decide_model_selection_loads_direct_when_none_loaded`](model_selection/decide_model_selection_loads_direct_when_none_loaded.md) | `fn` | Unit test that verifies `decide_model_selection` returns `LoadDirect` when no models are currently loaded and a model ID is requested. |
| [`decide_model_selection_prefers_activating_already_loaded_target`](model_selection/decide_model_selection_prefers_activating_already_loaded_target.md) | `fn` | Verifies that the model selection logic prioritizes activating an already loaded instance over loading a new one when multiple models are available. It asserts that selecting model "b" (which has 2 loaded instances) returns `ActivateAlreadyLoaded` rather than loading it again or choosing another model. |
| [`decide_model_selection_prompts_when_another_model_is_loaded`](model_selection/decide_model_selection_prompts_when_another_model_is_loaded.md) | `fn` | This test function verifies that the system correctly selects a "PromptUnloadAndLoad" strategy when a new model is requested while another instance of the same type is currently loaded. It simulates an environment where one LLM instance exists and asserts the decision logic handles the transition appropriately. |
| [`exp001_menu_toggle_eval_nonblocking`](menu_toggle_invariant/exp001_menu_toggle_eval_nonblocking.md) | `fn` | Runs the non-blocking evaluation harness for the `Exp001MenuToggle` invariant, printing failures to stderr without halting execution by default. It enforces a build failure via panic only when the environment variable `OMEN_STRICT_EVALS` is set to `"1"`. |
| [`security_menu_labels_reflect_security_config_on_update_menu_state`](menu_toggle_invariant/security_menu_labels_reflect_security_config_on_update_menu_state.md) | `fn` | Verifies that the "Security" menu labels correctly reflect the current configuration settings for `require_confirmation` and `restrict_to_cwd`. This test is currently ignored to prevent blocking development on product-surface string invariants. |

## Dependencies
- `super`


## Entry Points
- `decide_model_selection_loads_direct_when_none_loaded`: Unit test verifying `LoadDirect` return value when no models are loaded. - `decide_model_selection_prefers_activating_already_loaded_target`: Test asserting priority of activating existing instances over loading new ones. - `decide_model_selection_prompts_when_another_model_is_loaded`: Test confirming `PromptUnloadAndLoad` strategy during state transitions with concurrent LLM instances. - `exp001_menu_toggle_eval_nonblocking`: Non-blocking evaluation harness for the `Exp001MenuToggle` invariant; panics only if `OMEN_STRICT_EVALS="1"`. - `security_menu_labels_reflect_security_config_on_update_menu_state`: Test verifying label accuracy for security settings (currently ignored).
