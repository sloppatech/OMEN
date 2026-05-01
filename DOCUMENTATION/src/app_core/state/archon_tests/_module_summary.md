# Module: `src/app_core/state/archon_tests`

## Purpose
This module contains unit tests validating the sovereignty and state transitions of specific `ArchonState` components within the Archon application core. It verifies that health overlays, menu navigation, model prompts, structured context injection, tool prompts, and system sync events behave correctly without side effects or data loss.

## Architecture
The module consists of six source files, each isolating a specific state interaction scenario: - `health_overlay.rs`: Tests tab switching and scroll position resets. - `menu.rs`: Validates the UI menu state machine logic. - `model_prompt.rs`: Checks model prompt interactions and pending change tracking. - `state_synced_noop.rs`: Confirms that system sync events act as no-ops on state. - `structured_context.rs`: Verifies the injection and retrieval of structured context data. - `tool_prompt.rs`: Ensures proper handling of tool prompt presentations and decisions. These tests rely on the parent `archon_tests` module (`super`) and the broader application core (`crate::app_core`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`health_overlay_tab_and_scroll_are_sovereign`](health_overlay/health_overlay_tab_and_scroll_are_sovereign.md) | `fn` | Verifies that switching the health tab resets the scroll position to zero and confirms that loading an audit tail correctly populates state without errors. |
| [`menu_state_is_sovereign`](menu/menu_state_is_sovereign.md) | `fn` | Verifies the correctness of the UI menu state machine by asserting that opening, navigating, and closing menus updates `ArchonState` properties as expected. |
| [`model_prompt_is_sovereign`](model_prompt/model_prompt_is_sovereign.md) | `fn` | Verifies the state transitions of `ArchonState` when a model prompt is presented, an alternative index is selected, and subsequently declined. It ensures pending changes are correctly tracked and cleared upon user rejection. |
| [`state_synced_event_is_a_reducer_noop`](state_synced_noop/state_synced_event_is_a_reducer_noop.md) | `fn` | Unit test verifying that applying `AppEvent::System(StateSynced)` results in no modifications to the application state. |
| [`structured_context_injected_is_recorded`](structured_context/structured_context_injected_is_recorded.md) | `fn` | Verifies that a `StructuredContextInjected` system event correctly populates the `ArchonState` and is retrievable via `last_structured_context`. The test confirms all context fields (hash, file count, representation, supplement blocks) are preserved after state application. |
| [`tool_prompt_is_sovereign`](tool_prompt/tool_prompt_is_sovereign.md) | `fn` | Unit test verifying state transitions during tool prompt interactions. Ensures `ArchonState` correctly handles presentation, index updates via UI events, and cleanup upon decision confirmation or denial. |

## Dependencies
- `crate::app_core`
- `super`


## Entry Points
- `health_overlay_tab_and_scroll_are_sovereign` (fn) - `menu_state_is_sovereign` (fn) - `model_prompt_is_sovereign` (fn) - `state_synced_event_is_a_reducer_noop` (fn) - `structured_context_injected_is_recorded` (fn) - `tool_prompt_is_sovereign` (fn)
