# Module: `src/agent/session`

## Purpose
Manages session context limits through token estimation and conversation history compaction. Tracks file read and modified activity to generate boundary reports when snapshots are taken.

## Architecture
Implemented in `src/agent/session/compaction.rs`. Depends on `anyhow` for error handling, `crate::llm` for LLM-specific operations, and `std::sync` for concurrency safety. Logic centers on calculating context fill percentages and applying eviction strategies to maintain token budgets.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`build_paged_messages`](compaction/build_paged_messages.md) | `fn` | Constructs a condensed list of messages from the session history that fits within the configured context token limit. It employs an eviction strategy to remove older messages, optionally summarizes the discarded content, and ensures the system prompt remains intact. |
| [`clamp_message_content`](compaction/clamp_message_content.md) | `fn` | Ensures a message's content does not exceed the context window limits by truncating it if necessary. It replaces excessive text with a truncated prefix and an explicit warning label. |
| [`estimate_message_tokens`](compaction/estimate_message_tokens.md) | `fn` | Calculates an estimated token count for a given message by summing the overhead, content tokens, and optional metadata fields (name, tool calls, and tool call ID). This function is used to approximate the size of a message in terms of LLM input tokens. |
| [`estimate_tokens`](compaction/estimate_tokens.md) | `fn` | Calculates a heuristic token count for English-style text by dividing the character length by four. This fast estimation ensures requests stay within an approximate context budget without performing complex parsing. |
| [`estimated_context_fill_pct`](compaction/estimated_context_fill_pct.md) | `fn` | Calculates the percentage of the configured context budget currently consumed by historical messages and optional conversation summaries. This metric is used to determine how much remaining space exists for new input tokens before hitting the limit. |
| [`keep_recent_cut_index`](compaction/keep_recent_cut_index.md) | `fn` | Calculates the starting index for compacting chat history by determining how far back to retain messages while respecting token limits and user message constraints. Returns a minimum of 1 after clamping to valid range bounds. |
| [`pressure_compact_history`](compaction/pressure_compact_history.md) | `fn` | Performs compaction on the conversation history to ensure token usage stays within a calculated budget derived from `target_pct`. It evicts older messages and updates the context summary when necessary to free up space. |
| [`record_file_modified`](compaction/record_file_modified.md) | `fn` | Records a file path if it has been modified since the last compaction. The method ensures that empty paths are ignored and prevents duplicate entries in the tracking list. |
| [`record_file_read`](compaction/record_file_read.md) | `fn` | Records a file path to the internal list of files read since the last compaction, provided the path is valid and not already tracked. |
| [`render_context_boundary_block`](compaction/render_context_boundary_block.md) | `fn` | Generates a formatted string displaying the context boundary heading along with lists of read and modified items. If either list is empty, it displays "(none)" for that section. |
| [`snapshot_and_reset_file_activity`](compaction/snapshot_and_reset_file_activity.md) | `fn` | Captures the current state of files tracked since the last compaction and clears these internal counters. The method returns two lists: one containing unique file paths read, and another for modified file paths, both sorted alphabetically. |
| [`strip_context_boundary`](compaction/strip_context_boundary.md) | `fn` | Strips the trailing "Context boundary" marker and any subsequent content from a summary string. If the summary begins with this marker, it returns an empty string. |
| [`update_context_summary`](compaction/update_context_summary.md) | `fn` | Generates a compact, structured summary of the conversation by integrating recently evicted messages and updates the session's context state. It prompts an AI model to output a specific four-section format (Goal, Progress, Decisions, Next Steps) and applies persistent formatting boundaries before saving. |

## Dependencies
- `anyhow`
- `crate::llm`
- `std::sync`
- `super`


## Entry Points
- **build_paged_messages**: Constructs condensed message lists fitting within configured token limits using an eviction strategy. - **clamp_message_content**: Truncates message content exceeding window limits with a warning label. - **estimate_message_tokens**: Calculates estimated tokens for messages including overhead, content, and metadata. - **estimate_tokens**: Estimates English-style text tokens by dividing character length by four. - **estimated_context_fill_pct**: Calculates percentage of context budget consumed by history and summaries. - **keep_recent_cut_index**: Determines the starting index for compaction while respecting token limits. - **pressure_compact_history**: Evicts older messages to stay within a calculated token budget derived from `target_pct`. - **record_file_modified**: Records file paths modified since the last compaction. - **record_file_read**: Records valid, unique file paths read since the last compaction. - **render_context_boundary_block**: Generates formatted strings displaying context boundary headings and tracked items. - **snapshot_and_reset_file_activity**: Captures current file activity lists and clears internal counters. - **strip_context_boundary**: Removes trailing "Context boundary" markers from summary strings. - **update_context_summary**: Integrates evicted messages into a structured AI prompt format (Goal, Progress, Decisions, Next Steps).
