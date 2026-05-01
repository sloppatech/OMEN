# Module: `src/app_core/state/input_pane_tests`

## Purpose
Contains tests verifying that assistant messages in the chat history view have their leading and trailing newlines removed from displayed content.

## Architecture
Located under `src/app_core/state`. Composed of `history.rs` with a dependency on the parent module via `super`.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`trims_assistant_leading_and_trailing_newlines_in_history_view`](history/trims_assistant_leading_and_trailing_newlines_in_history_view.md) | `fn` | Verifies that assistant messages in the chat history view have their leading and trailing newlines removed from displayed content. |

## Dependencies
- `super`


## Entry Points
- `trims_assistant_leading_and_trailing_newlines_in_history_view`: Verifies newline trimming behavior in history view.
