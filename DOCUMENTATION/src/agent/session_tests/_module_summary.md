# Module: `src/agent/session_tests`

## Purpose
This module contains test functions verifying token estimation accuracy, session compaction logic for context boundaries, file activity deduplication, and summary formatting behavior within the agent session system. It ensures that `Session` methods like `estimate_message_tokens`, `keep_recent_cut_index`, and `strip_context_boundary` behave as expected under various conditions.

## Architecture
The module is organized into two source files: `compaction_boundary.rs` and `tokens.rs`. It relies on the local `super` module for access to underlying session types, configuration, tool registries, and client implementations (e.g., LmStudio). Test functions are self-contained and construct fresh environments using helper utilities like `make_session` to isolate test scenarios.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`estimate_message_tokens_counts_content`](tokens/estimate_message_tokens_counts_content.md) | `fn` | This test function verifies that the `Session::estimate_message_tokens` method correctly calculates a token count greater than 8 for a standard user message containing "hello world". It constructs a sample `Message` and asserts the estimation result. |
| [`estimate_tokens_is_reasonable`](tokens/estimate_tokens_is_reasonable.md) | `fn` | This test verifies that the token estimation logic returns reasonable values for short strings and long inputs, ensuring the count never drops below expected minimums. It asserts that a 4-character string yields at least 1 token, while a 400-character string yields at least 50 tokens. |
| [`keep_recent_cut_index_prefers_user_boundary`](compaction_boundary/keep_recent_cut_index_prefers_user_boundary.md) | `fn` | This test function verifies that `keep_recent_cut_index` correctly prioritizes the user's last turn boundary when calculating a cut index for session compaction. It ensures the resulting cut point aligns with the start of the most recent user message to preserve context integrity. |
| [`make_session`](compaction_boundary/make_session.md) | `fn` | Constructs and returns a new `Session` instance configured with default settings. It initializes the session using a standard configuration, a fresh tool registry, and an LmStudio client. |
| [`records_file_activity_deduped`](compaction_boundary/records_file_activity_deduped.md) | `fn` | Test function that verifies file activity tracking correctly deduplicates repeated read and modification events within a session. |
| [`strip_context_boundary_removes_block`](compaction_boundary/strip_context_boundary_removes_block.md) | `fn` | Verifies that the `strip_context_boundary` function correctly removes the "Context boundary" section from a session summary, leaving only the Goal and Progress sections. |

## Dependencies
- `super`


## Entry Points
- `estimate_message_tokens_content`: Validates token count estimation for standard user messages. - `estimate_tokens_is_reasonable`: Checks minimum token bounds for short and long inputs. - `keep_recent_cut_index_prefers_user_boundary`: Confirms boundary prioritization during session compaction. - `make_session`: Factory function initializing a new `Session` instance with default settings. - `records_file_activity_deduped`: Tests deduplication logic for file read and modification events. - `strip_context_boundary_removes_block`: Verifies removal of "Context boundary" sections in session summaries.
