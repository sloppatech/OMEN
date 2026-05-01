# Module: `src/agent`

## Purpose
The `src/agent` module orchestrates the runtime state and execution flow of an AI agent. It manages conversation history, enforces tool safety constraints, executes search-and-replace operations on files, maintains Architectural Decision Records (ADRs), and coordinates with external LLMs via MCP tools. Key responsibilities include validating file modifications, preventing prompt injection attacks, limiting context usage, and ensuring safe concurrent access to the tool registry.

## Architecture
- **State Management**: The `Session` struct acts as the central hub for conversation history, tool interactions, and execution limits. It utilizes `parking_lot` for thread-safe state management and manages a `ReadTracker` for monitoring file changes via SHA-256 hashing (`sha2`). - **Execution Flow**: Plans are managed by the `Plan` struct, which tracks step lifecycles via `PlanStepStatus`. The system processes steps sequentially, validating status transitions (e.g., preventing re-entry into Completed states). - **Tool Registry**: Thread-safe access to tools is provided by `McpToolCatalog`, which uses atomic counters for versioning. Tools are validated against allowlists and schema constraints before execution. - **Safety & Sanitization**: The module employs regex-based pattern detection (`get_injection_patterns`) to scan for prompt injections. Input sanitization removes invalid Unicode surrogates, and tool results undergo guard analysis to prevent infinite loops or excessive error states. - **Search/Replace Logic**: File editing relies on `Preproc` configurations and strategies like `exact_search_and_replace`, `flexible_search_replace`, and `fuzzy_block_replace`. These utilize sliding-window scoring (`score_window`) and relative indentation handling via `RelativeIndenter` to ensure robust code modification. - **External Integration**: PostgreSQL connections are established asynchronously via `tokio_postgres` for persistent state or logging if required, while LLM interactions use dynamic configuration (`worker_llm_config`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`CodeRepresentation`](tools/CodeRepresentation.md) | `enum` | Defines the available formats for representing code within the agent tools module. |
| [`PlanStepStatus`](plan/PlanStepStatus.md) | `enum` | Defines the lifecycle states for a step within an agent's execution plan. |
| [`ReadResult`](tools/ReadResult.md) | `enum` | Represents the outcome of a read operation within an agent tool, indicating whether data was fetched directly, retrieved from cache, or blocked. |
| [`abort_generation`](session/abort_generation.md) | `fn` | Initiates the termination of the current generation process by delegating to `cancel_generation`. This method is used when the agent session needs to stop an ongoing operation immediately. |
| [`adopt_mcp_from`](session/adopt_mcp_from.md) | `fn` | Clones the `mcp` field from a source `ToolRegistry` into the current instance's tools if the internal tool store is not shared (i.e., has no other references). This operation attempts to mutate the existing registry in-place rather than replacing it. |
| [`advance`](plan/advance.md) | `fn` | Updates the status of a specific plan step and transitions the next pending step to InProgress. It validates that the target step is not already Completed, Skipped, or Failed before applying changes. |
| [`append_error_log`](tools/append_error_log.md) | `fn` | Appends a timestamped error message to the `error.log` file. If the log file does not exist, it creates one automatically before writing. |
| [`apply_tool_result_guards`](session/apply_tool_result_guards.md) | `fn` | Analyzes the outcome of a tool execution to enforce safety constraints and prevent infinite loops. It updates internal state tracking for recent calls, error counts, and step limits, injecting system warnings into the history when specific risky patterns are detected. |
| [`begin_continue_turn`](session/begin_continue_turn.md) | `fn` | Creates and returns a `Message` instructing the agent to resume exactly where it left off without repeating previous content. It also appends this message to the session history and triggers a history capacity check. |
| [`begin_user_turn`](session/begin_user_turn.md) | `fn` | Initializes a new turn for the user by resetting internal loop mitigation states and history trackers. It creates a `Message` object containing the provided input and appends it to the conversation history. |
| [`build_section`](cognition_base/build_section.md) | `fn` | Constructs a formatted documentation string combining the current ADR index and registered tool signatures. It wraps the generated content in a header containing a computed hash for version tracking. |
| [`cancel_generation`](session/cancel_generation.md) | `fn` | Stops any currently active generation task by aborting its associated handle. This method clears the internal reference to ensure no further operations are attempted on the aborted task. |
| [`cap_history`](session/cap_history.md) | `fn` | Limits the session message history to a maximum of 50 messages while preserving the system prompt at index 0. If the history exceeds this limit, excess messages are removed from the tail. |
| [`check_read`](tools/check_read.md) | `fn` | Validates a file read operation by detecting content changes and applying a rate-limiting policy to prevent excessive processing of unmodified files. It updates internal tracking counters and hashes for the specified path before returning the appropriate result state. |
| [`check_stale`](tools/check_stale.md) | `fn` | Checks if a file was modified externally since it was last read by comparing hash values. Returns a warning message if the content has changed, otherwise returns None. |
| [`compute_hash`](tools/compute_hash.md) | `fn` | Calculates the SHA-256 cryptographic hash of the provided string content and returns it as a hexadecimal formatted `String`. |
| [`context_usage`](session/context_usage.md) | `fn` | Returns the current token usage statistics for the active session. It provides a tuple containing the number of tokens currently used, the configured maximum context length, and the safety margin. |
| [`current_version`](tool_mcp_catalog/current_version.md) | `fn` | Retrieves the current version number stored in the atomic variable using sequential consistency ordering. |
| [`descriptions`](tool_mcp_catalog/descriptions.md) | `fn` | Returns a formatted string containing the names and descriptions of all registered tools, each on a separate line prefixed with "-". This method is used to display available tool information in a human-readable format. |
| [`detect_completion_signals`](session/detect_completion_signals.md) | `fn` | Determines if the provided text contains any predefined phrases indicating that a task has been completed. It performs a case-insensitive search for specific completion keywords within the input string. |
| [`ensure_trailing_newline`](search_replace/ensure_trailing_newline.md) | `fn` | Ensures that the provided string ends with a newline character. If the input already terminates with `\n`, it returns the string unchanged (converted to an owned `String`); otherwise, it appends a newline. |
| [`exact_search_and_replace`](search_replace/exact_search_and_replace.md) | `fn` | Performs an exact string replacement of all occurrences of `search` within `original`. Returns the modified string only if at least one match is found and uniqueness constraints are met; otherwise returns `None`. |
| [`flexible_search_replace`](search_replace/flexible_search_replace.md) | `fn` | Attempts to locate and replace a specific string within an original text by iterating through multiple preprocessing strategies (such as stripping blank lines or normalizing indentation) combined with exact and fuzzy matching algorithms. It returns the modified string upon the first successful match found across all strategy combinations, or `None` if no valid replacement is possible. |
| [`format_checklist`](plan/format_checklist.md) | `fn` | Generates a formatted markdown string representing the current state of a plan, including its title and all steps with their respective status markers. |
| [`format_for_system_prompt`](plan/format_for_system_prompt.md) | `fn` | Constructs a formatted system message string representing the current state of the execution plan. It includes a checklist of steps and instructions specific to the active step or completion status. |
| [`fuzzy_block_replace`](search_replace/fuzzy_block_replace.md) | `fn` | Attempts to locate a block of lines in `original` matching the pattern defined by `search` and returns a new string with that block replaced by `replace`. It supports strict exact matching first, followed by a sliding-window similarity check using an anchor line for fuzzy detection. |
| [`get_injection_patterns`](tool_safety/get_injection_patterns.md) | `fn` | Retrieves a cached vector of named regex patterns used to detect common prompt injection and data exfiltration attempts. The function uses lazy initialization to ensure the pattern definitions are constructed only once at runtime. |
| [`hash_args`](session/hash_args.md) | `fn` | Computes a 64-bit hash value for a tool execution by combining the tool's name and its arguments. It serializes the JSON argument value to a canonical string representation before hashing. |
| [`inject_if_missing`](cognition_base/inject_if_missing.md) | `fn` | Conditionally appends a generated tool usage section to the system message content if it is not already present and contains valid tool definitions. |
| [`last_user_query`](session/last_user_query.md) | `fn` | Retrieves the content of the most recent message sent by a user from the session history. If no user messages exist in the history, it returns `None`. |
| [`make_absolute`](search_replace/make_absolute.md) | `fn` | Reconstructs absolute indentation from relative instructions encoded in paired lines using a specific marker character. Returns an error if the input has an odd line count or contains unresolved markers after processing. |
| [`make_relative`](search_replace/make_relative.md) | `fn` | Validates that input does not contain the outdent marker and normalizes indentation relative to the previous line. Reduced indentation levels are replaced with marker characters instead of whitespace. |
| [`messages_for_llm`](session/messages_for_llm.md) | `fn` | Constructs the final sequence of prompt messages for the LLM by injecting dynamic context, including tool descriptions, MCP capabilities, active plans, and reasoning mode hints. It ensures system constraints are applied exactly once or updated only when relevant state flags change. |
| [`new`](plan/new.md) | `fn` | Creates a new `Plan` instance with the specified title and steps. It initializes each step from the provided descriptions, setting the first step to `InProgress` and all subsequent steps to `Pending`. |
| [`new`](search_replace/new.md) | `fn` | Constructs a new instance by determining an available character to serve as the internal outdent marker, ensuring it does not conflict with existing text content. |
| [`new`](session/new.md) | `fn` | Constructs a new `Session` instance with the provided configuration and initializes its internal state for managing conversation history, tool interactions, and execution limits. |
| [`new`](tool_mcp_catalog/new.md) | `fn` | Creates a new instance of the agent tool catalog by initializing it to its default state. |
| [`new`](tools/new.md) | `fn` | Creates a new instance of the agent tool by returning a default-initialized value. This is a convenience constructor that delegates to the `Default` trait implementation. |
| [`parse_representation`](tools/parse_representation.md) | `fn` | Parses the "representation" field from a JSON argument object to determine the desired code output format. It normalizes the input string and maps it to a corresponding `CodeRepresentation` variant, defaulting to `Code` if the value is missing or unrecognized. |
| [`pg_connect`](tools/pg_connect.md) | `fn` | Establishes an asynchronous connection to a PostgreSQL database using the provided configuration, returning both a client handle and the target schema name. It enforces a strict timeout on the connection attempt and spawns a background task to monitor the connection lifecycle. |
| [`record_assistant_message`](session/record_assistant_message.md) | `fn` | Creates a new message with the role "assistant" and stores it in the session history. The method automatically manages history capacity after insertion and returns the created message instance. |
| [`record_tool_result_exchange`](session/record_tool_result_exchange.md) | `fn` | Records an LLM tool invocation and its execution result into the session history as paired assistant and tool messages. It wraps the tool output in XML tags and applies any configured guards before returning the generated messages. |
| [`record_tool_results_batch`](session/record_tool_results_batch.md) | `fn` | Records a batch of tool execution results into the session history and returns the generated messages. This function creates an assistant message containing the original tool calls followed by individual "tool" role messages for each result. |
| [`record_write`](tools/record_write.md) | `fn` | Updates the internal state to reflect that a file has been modified by storing its new content hash and clearing any existing read counts for that file. |
| [`reset_turn`](tools/reset_turn.md) | `fn` | Clears accumulated read counts for the current turn while preserving last read hashes to maintain staleness detection across turns. |
| [`sanitize_surrogates`](tool_safety/sanitize_surrogates.md) | `fn` | Replaces all Unicode surrogate code points (values between 0xD800 and 0xDFFF) within the input string with the replacement character (\u{FFFD}). This ensures the resulting string contains only valid, non-surrogate Unicode characters. |
| [`scan_for_injection`](tool_safety/scan_for_injection.md) | `fn` | Scans the provided text against known injection patterns to detect potential prompt injection attacks. Returns a warning message if a match is found, or `None` otherwise. |
| [`score_window`](search_replace/score_window.md) | `fn` | Calculates a normalized match score (0.0 to 1.0) representing the proportion of non-empty `search_lines` found as a subsequence within a sliding window of `original_lines`. The function uses a greedy matching approach and ignores empty lines during comparison. |
| [`set_context_summary`](session/set_context_summary.md) | `fn` | Updates the session's context summary and marks the summary as clean. |
| [`set_structured_context_prompt`](session/set_structured_context_prompt.md) | `fn` | Replaces the existing structured context injection message in the session history with a new one. It ensures that the new context is inserted immediately after any Tool Router guidance while removing previous injections marked with `[SCP]`. |
| [`set_tool_router_prompt`](session/set_tool_router_prompt.md) | `fn` | Updates the tool router configuration by storing an optional prompt and injecting a corresponding system message into the session history. It ensures any previous router injection messages are removed before inserting the new one immediately after the main system prompt. |
| [`set_tool_schema_allowlist`](session/set_tool_schema_allowlist.md) | `fn` | Sets or clears the tool schema allowlist for the session. Controls which tools are accessible by specifying their names in an optional HashSet. |
| [`set_tools`](tool_mcp_catalog/set_tools.md) | `fn` | Replaces the current list of available tools with a new collection and increments the internal version counter to signal an update. |
| [`short_hash`](cognition_base/short_hash.md) | `fn` | Computes the SHA-256 hash of a given string and returns the first 12 characters of the resulting hexadecimal digest. This function provides a compact, unique identifier for input strings. |
| [`snapshot`](tool_mcp_catalog/snapshot.md) | `fn` | Returns an immutable snapshot of all currently registered tools within the catalog. |
| [`split_lines`](search_replace/split_lines.md) | `fn` | Splits a string into a vector of line segments, preserving the newline characters (`\n`) within each segment. This behavior mimics Python's `splitlines(keepends=True)` logic but returns slices referencing the original string rather than owned strings. |
| [`strip_blank_lines`](search_replace/strip_blank_lines.md) | `fn` | Strips all leading and trailing newline characters from the input string, then appends a single newline character to ensure exactly one line terminator at the end. This mimics the behavior of Aider for consistent text formatting. |
| [`summarize_adrs`](cognition_base/summarize_adrs.md) | `fn` | Scans the `adr` subdirectory for Markdown files to generate a summary of Architectural Decision Records. It extracts the filename, status, and title from each file, returning up to 12 results sorted alphabetically. |
| [`take_context_summary_if_dirty`](session/take_context_summary_if_dirty.md) | `fn` | Returns the current context summary as a string if it has been marked as dirty, and clears the dirty flag. Returns `None` if the summary is not dirty or is empty. |
| [`tool_schemas_for_llm`](session/tool_schemas_for_llm.md) | `fn` | Returns a filtered list of JSON schemas for available tools, excluding all tools if `force_text_only` is enabled. If an allowlist (`tool_schema_allowlist`) exists, the method filters the result to include only tools whose names are present in that list; otherwise, it returns all registered tool schemas. |
| [`tool_signatures`](cognition_base/tool_signatures.md) | `fn` | Generates a sorted, human-readable list of available tool signatures from the registry. It formats each tool with its name, required parameters, and property list, truncating the output to 40 entries for brevity. |
| [`try_strategy`](search_replace/try_strategy.md) | `fn` | Applies preprocessing steps (blank line stripping/indent adjustment) before executing a search-replace strategy. Handles conditional transformations based on `Preproc` settings and delegates matching logic to the provided strategy function. |
| [`validate_path`](tools/validate_path.md) | `fn` | Resolves a path string to its canonical absolute form and enforces security restrictions based on configuration settings. |
| [`worker_llm_config`](tools/worker_llm_config.md) | `fn` | Returns a modified `LlmConfig` instance that uses the first available auxiliary host from the configuration, or the primary LLM configuration if no auxiliary hosts exist. This allows the worker to dynamically switch its target host and model parameters based on availability. |
| [`McpToolCatalog`](tool_mcp_catalog/McpToolCatalog.md) | `struct` | Represents a thread-safe registry of available MCP (Model Context Protocol) tools. It provides concurrent read access to the tool list and tracks changes via an atomic version counter. |
| [`Plan`](plan/Plan.md) | `struct` | Represents an executable plan containing a descriptive title and a vector of sequential execution steps. |
| [`PlanStep`](plan/PlanStep.md) | `struct` | Represents a single step within an agent's execution plan, identified by a unique ID and current state. |
| [`Preproc`](search_replace/Preproc.md) | `struct` | Configuration structure defining text preprocessing rules used during search and replace operations. Controls line handling and indentation adjustment behavior. |
| [`ReadTracker`](tools/ReadTracker.md) | `struct` | Tracks read operations for monitored resources and maintains a history of their associated content hashes. |
| [`RelativeIndenter`](search_replace/RelativeIndenter.md) | `struct` | A data structure used to store a specific character marker for managing relative indentation levels during search and replace operations. |
| [`Session`](session/Session.md) | `struct` | Represents the active runtime state of an AI agent interaction, managing communication with the LLM client, tool execution history, and context compaction logic. |
| [`ToolCall`](tools/ToolCall.md) | `struct` | Represents a request to invoke an external tool with a specific identifier and parameters. It aggregates the tool's name, its input data in JSON format, and a unique execution ID. |
| [`WebSearchState`](tools/WebSearchState.md) | `struct` | Represents the internal state for a web search agent, managing request timing, rate limiting cooldowns, and result caching. It ensures that requests adhere to configured backoff policies while storing recent results with timestamps. |
| [`Tool`](tools/Tool.md) | `trait` | Defines the interface for all available tools in the agent system. It ensures thread safety via `Send + Sync` bounds and requires implementations to provide metadata and execution logic. |

## Dependencies
- `anyhow`
- `async_trait`
- `crate::agent`
- `crate::config`
- `crate::llm`
- `parking_lot`
- `regex`
- `registry`
- `serde`
- `sha2`
- `std::collections`
- `std::fs`
- `std::hash`
- `std::io`
- `std::path`
- `std::process`
- `std::sync`
- `std::time`
- `tokio_postgres`


## Entry Points
- `Session::new`: Initializes the agent session with configuration and history management. - `Plan::new`: Creates a new executable plan structure with title and steps. - `McpToolCatalog::snapshot`: Provides an immutable view of available tools for external consumption. - `abort_generation` / `cancel_generation`: Immediate termination hooks for active generation tasks. - `begin_user_turn` / `begin_continue_turn`: Entry points for starting or resuming user interaction loops. - `format_for_system_prompt` / `messages_for_llm`: Constructs the final prompt context sent to the LLM, including tool descriptions and plan status.
