# Module: `src`

## Purpose
Implements the OMEN AI coding agent application featuring a TUI editor, LLM management, and evaluation tools. The module handles configuration persistence (SQLite/PostgreSQL), document ingestion into vector databases, and CLI commands for documentation or script execution. It integrates with external providers via MCP transports (`Stdio`, `Sse`) and manages state synchronization between the UI and internal logic using event buses.

## Architecture
Core functionality resides in `app.rs` (`App` struct) orchestrating UI components (`ratatui`) and system health. Editor logic is isolated in `editor_core.rs` (`EditorBuffer`, `Cursor`, edits). Configuration management spans `config.rs` (serialization, migration via `load_from`, `save_to`). Path resolution utilities are defined in `paths.rs` (`config_dir`, `plugins_dir`). CLI parsing occurs in `cli.rs` (`Cli`, `Command`) delegating to subcommands like `DocsCommand`. Async operations rely on `tokio::sync`, while persistence uses `storage` and vector DBs via `vectordb`.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`BufferAction`](editor_core/BufferAction.md) | `enum` | Represents actions performed on the editor buffer. Distinguishes between text modification events, navigation movements, and history operations. |
| [`BufferActionResult`](editor_core/BufferActionResult.md) | `enum` | Represents the outcome of an attempt to modify a text buffer. It indicates whether the editor's content state was modified by the operation or remained the same. |
| [`Command`](cli/Command.md) | `enum` | Represents the top-level CLI commands supported by the application, delegating to specific sub-commands for documentation or evaluation tasks. |
| [`DocsCommand`](cli/DocsCommand.md) | `enum` | Represents the subcommand for ingesting documentation directories or files into the OMEN docs database, with optional integration to Qdrant. It supports flexible configuration of scope, input format, and ingestion limits. |
| [`EditEvent`](editor_core/EditEvent.md) | `enum` | Represents distinct user actions and programmatic commands that modify the editor content. Each variant encapsulates a specific edit operation along with its associated data parameters. |
| [`EditKind`](editor_core/EditKind.md) | `enum` | Defines the type of edit operation performed on the document structure. It categorizes changes as insertions, deletions, or structural modifications. |
| [`EditOutcome`](editor_core/EditOutcome.md) | `enum` | An enumeration representing the result status of an edit operation performed by the editor core. |
| [`EvalCommand`](cli/EvalCommand.md) | `enum` | Represents the available commands for managing and executing evaluation scripts. It supports listing available IDs or running a specific evaluation with optional configuration flags. |
| [`LlmProviderType`](config/LlmProviderType.md) | `enum` | Defines the supported Large Language Model (LLM) backend providers and their API capabilities. This enumeration determines whether the system can manage model lifecycle (load/unload) or if it only supports standard OpenAI-compatible inference endpoints. |
| [`McpTransport`](config/McpTransport.md) | `enum` | Defines communication transport types for MCP (Multi-Channel Protocol) operations. `Stdio` handles standard I/O streams while `Sse` uses Server-Sent Events. |
| [`ModelSelectionDecision`](app/ModelSelectionDecision.md) | `enum` | Defines the possible actions the application takes when a model selection is required during runtime. |
| [`NavigationAction`](editor_core/NavigationAction.md) | `enum` | Represents a navigation command within the editor core, specifying both the direction of movement and whether the action should extend a text selection. |
| [`StorageBackend`](config/StorageBackend.md) | `enum` | Represents the available storage backends for data persistence configuration. This enumeration allows selecting between SQLite and PostgreSQL as the database backend. |
| [`config_dir`](paths/config_dir.md) | `fn` | Determines the application-specific configuration directory path for the `omen` tool. It prioritizes the `XDG_CONFIG_HOME` environment variable if defined, falling back to the standard `~/.config/omen` location derived from the `HOME` variable. |
| [`config_file`](paths/config_file.md) | `fn` | Returns the absolute path to the Omen configuration file (`omen.yaml`) within the user's default configuration directory. |
| [`decide_model_selection`](app/decide_model_selection.md) | `fn` | Determines the appropriate action to take when a specific chat model is requested for use. It checks if the target model is already loaded or if other active models require unloading before loading the new one. |
| [`default`](config/default.md) | `fn` | Creates a new instance of the configuration type with an empty list of servers. This function implements the `Default` trait initialization logic. |
| [`default`](config/default_2.md) | `fn` | Creates a new instance of the struct with predefined configuration defaults. This function is typically used to implement the `Default` trait for the type. |
| [`default`](config/default_3.md) | `fn` | Returns a new `Self` instance populated with the configuration system's default values. These defaults ensure safe operation, such as enabling auto-building while disabling optional injection features by default. |
| [`default`](config/default_4.md) | `fn` | Implements the `Default` trait for the configuration struct, returning a new instance with the `enabled` field set to true. |
| [`default`](config/default_5.md) | `fn` | Creates a new instance with the `enabled` field set to `true`. This is typically used for implementing the Default trait. |
| [`default`](config/default_6.md) | `fn` | Creates a new instance of the configuration struct with predefined default values for query and source limits. |
| [`default`](config/default_7.md) | `fn` | Implements the Default trait for this configuration type, returning a Sqlite-based instance as the default value. |
| [`default`](config/default_8.md) | `fn` | Creates a new instance of the configuration struct with default values, initializing `backend` to `StorageBackend::Sqlite` and delegating other fields to their respective `default()` implementations. |
| [`default`](config/default_9.md) | `fn` | Creates a new instance of the type with the `path` field initialized to `None`. This serves as the standard default value for configuration structs. |
| [`default`](config/default_10.md) | `fn` | Creates a new instance of the struct with default configuration values. Initializes `url` to `None`, sets `schema` to "omen", and sets `connect_timeout_ms` to 1500 milliseconds. |
| [`default`](config/default_11.md) | `fn` | Creates a new instance of the configuration struct with standard default values for Qdrant connection settings, embedding parameters, and timeout limits. |
| [`default`](config/default_12.md) | `fn` | Creates a new instance of the struct with standard configuration values and sensible defaults for search operations. |
| [`default`](config/default_13.md) | `fn` | Creates a new instance of the configuration struct with predefined default values for vector database settings and chunking parameters. |
| [`default`](config/default_14.md) | `fn` | Creates a new instance of the configuration struct with standard default values for all fields. |
| [`default`](config/default_15.md) | `fn` | Returns a new instance of the configuration struct populated with sensible defaults for all sub-configurations (LLM, UI, security, etc.). This function serves as the standard factory for initializing a fresh application state. |
| [`default_document_module_snippet`](main/default_document_module_snippet.md) | `fn` | Returns a standardized documentation template string that guides step-by-step module documentation using range reads and append_file operations while minimizing context usage. |
| [`default_system_prompt`](main/default_system_prompt.md) | `fn` | Returns a static string containing the core instructions and behavioral guidelines for the OMEN AI coding agent. This prompt defines principles for context efficiency, loop prevention, data integrity, and task completion. |
| [`delete_selected_session`](app/delete_selected_session.md) | `fn` | Initiates the deletion of sessions, either multiple marked ones or the currently active session. It removes the selected sessions from storage and refreshes the UI list to reflect the changes. If the deleted session was the current one, a new "New Session" is automatically created. |
| [`detect_wine`](config/detect_wine.md) | `fn` | Checks whether the `wine` executable is available in the system PATH by attempting to run it with the `--version` argument. Returns `true` if the command executes successfully, otherwise returns `false`. |
| [`discover_theme_source_dir`](paths/discover_theme_source_dir.md) | `fn` | Searches for a `themes` directory relative to the current working directory or the executable location. Returns the path if found, otherwise returns None. |
| [`dispatch_action`](app/dispatch_action.md) | `fn` | Processes a `MenuAction` by executing the corresponding application logic, such as toggling UI panes, managing model states, or spawning background tasks. This function concludes by closing the menu and resetting focus to the input pane if the menu was previously active. |
| [`dispatch_command`](app/dispatch_command.md) | `fn` | Asynchronously delegates the provided `AgentCommand` to the internal Archon dispatcher for execution. It wraps the underlying operation in a result type indicating success or failure. |
| [`docs_db_file`](paths/docs_db_file.md) | `fn` | Retrieves the full path for the documentation database file located within the application's configuration directory. |
| [`ensure_base_dirs`](paths/ensure_base_dirs.md) | `fn` | Creates the necessary base directories for the application, including those for configuration, themes, plugins, snippets, and health logs. It returns an error if any directory creation fails. |
| [`ensure_dir`](paths/ensure_dir.md) | `fn` | Creates the directory specified by `path` and all necessary parent directories if they do not already exist. This function ensures the entire path hierarchy is present without raising an error if it already exists. |
| [`execute_model_change`](app/execute_model_change.md) | `fn` | Changes the active chat LLM by unloading any currently loaded non-embedding models, updating configuration and registry settings, then initiating a load for the new target model. It also refreshes the available models list upon completion. |
| [`fmt`](config/fmt.md) | `fn` | Implements the formatting trait for the configuration struct, allowing instances to be written into a formatter buffer. This method is automatically invoked by format macros such as `format!()` and `{}`. |
| [`fnv1a64_hex`](paths/fnv1a64_hex.md) | `fn` | Computes the 64-bit FNV-1a hash of a string and returns its hexadecimal representation. The function initializes with the standard FNV offset basis and applies the prime multiplication step for each byte in the input. |
| [`format_elapsed`](app/format_elapsed.md) | `fn` | Converts a `std::time::Duration` into a formatted string representation of elapsed time. It displays durations under one second in milliseconds and longer durations in seconds with three decimal places. |
| [`handle_ctrl_k`](app/handle_ctrl_k.md) | `fn` | Dispatches keyboard shortcuts starting with Ctrl+K to manage UI visibility toggles and application state. It handles clearing history, toggling panes (Terminal, Artifacts, Debug, Tree, Health), controlling autoscroll behavior, and triggering actions like refreshing models or opening session/config views. |
| [`handle_host_input`](app/handle_host_input.md) | `fn` | Processes keyboard events within the host input mode to configure the LLM connection parameters. It accepts character inputs for buffer accumulation and interprets `Enter` key sequences in the format "host:port" to update configuration and refresh model lists. |
| [`handle_menu_input`](app/handle_menu_input.md) | `fn` | Processes keyboard events to control the application menu interface. It handles navigation between menus and items, as well as opening, closing, and activating menu actions based on user input. |
| [`health_logs_dir`](paths/health_logs_dir.md) | `fn` | Returns the path to the directory used for storing health log files, located within the application's configuration directory. |
| [`init_sqlite_storage`](main/init_sqlite_storage.md) | `fn` | Initializes and returns a new SQLite storage instance by resolving the database path from the provided configuration and constructing the storage object. |
| [`insert_char`](app/insert_char.md) | `fn` | Inserts a character at the specified logical index within a mutable string. It calculates the correct byte offset by iterating through character indices to ensure valid Unicode handling before performing the insertion. |
| [`is_generating`](app/is_generating.md) | `fn` | Returns the current status of the application's generation process. Indicates whether a generation operation is currently in progress by reading the `generating` flag from the UI state. |
| [`load_from`](config/load_from.md) | `fn` | Loads the configuration from a YAML file at the specified path, applying necessary migrations and validation. If the file does not exist, it returns the default configuration instead of an error. |
| [`load_session`](app/load_session.md) | `fn` | Initiates an asynchronous command to load a specific session identified by the provided ID and logs the successful loading event. |
| [`load_snippets`](app/load_snippets.md) | `fn` | Reads YAML files from the specified directory, parses them into `Snippet` objects based on their manifest, and returns a sorted list of valid snippets. It gracefully handles missing directories or unreadable files by skipping errors. |
| [`local_db_file`](paths/local_db_file.md) | `fn` | Returns the file path for the local database within the application's configuration directory. |
| [`logs_dir`](paths/logs_dir.md) | `fn` | Returns the path to the application's logs directory within the user configuration folder by joining "logs" to the base config path. |
| [`main`](main/main.md) | `fn` | Initializes the Archon architecture (event bus, LLM provider, storage, and tool registry) and launches a TUI event loop that processes user input and system events. It handles configuration seeding, connection retries, and terminal management before gracefully cleaning up on exit. |
| [`memory_db_file`](paths/memory_db_file.md) | `fn` | Returns the file path for the persistent memory database, locating it within the user's configuration directory. |
| [`migrate`](config/migrate.md) | `fn` | Performs configuration migration checks to ensure compatibility with the current version. Currently serves as a no-op placeholder that validates the `CURRENT_CONFIG_VERSION` constant, providing a hook for future version-specific transformations. |
| [`new`](app/new.md) | `fn` | Asynchronously constructs a new `App` instance by initializing core subsystems such as the theme manager, clipboard, vector database, and snippet loaders. It also establishes the initial session state, restores chat history from legacy storage if necessary, configures UI layouts, and loads documentation summaries before returning the fully initialized application object. |
| [`on_docs_ingest_completed`](app/on_docs_ingest_completed.md) | `fn` | Called when document ingestion completes. Updates the application state to mark ingestion as finished and stores the completion status for UI updates. |
| [`on_docs_ingest_failed`](app/on_docs_ingest_failed.md) | `fn` | Handles the failure of a documentation ingestion process by updating internal state flags and setting an error message. It stops the running flag, records the specific error details, and triggers a UI redraw to reflect the new status. |
| [`on_docs_ingest_progress`](app/on_docs_ingest_progress.md) | `fn` | Updates the internal state with the current progress of document ingestion and triggers a UI redraw. It records the number of completed files, total files expected, and the name of the file currently being processed. |
| [`on_message_chunk`](app/on_message_chunk.md) | `fn` | Processes an incoming message fragment by updating model counters, appending data to debug output, and managing scroll positions for chat history. |
| [`on_tool_call_completed`](app/on_tool_call_completed.md) | `fn` | Handles the completion of a tool execution by logging the output and refreshes the pane layout tree if the tool modifies files. It also populates artifacts from the call details for file-modifying operations. |
| [`on_tool_call_failed`](app/on_tool_call_failed.md) | `fn` | Logs a formatted message indicating that a tool call has failed, including the tool name, arguments, and the specific error encountered. |
| [`on_tool_call_started`](app/on_tool_call_started.md) | `fn` | Logs a debug message indicating that a tool call has begun, including the tool's name and arguments. This function is used to track tool invocation events within the application. |
| [`open_artifact_file`](app/open_artifact_file.md) | `fn` | Opens a file specified by `path_str` as an artifact in the UI, handling relative paths and setting appropriate language modes. If successful, it activates the artifact pane; if failed, it logs the error message. |
| [`open_sessions_list`](app/open_sessions_list.md) | `fn` | Initializes the session list UI by resetting internal state flags and cursor, makes the sessions pane visible, sets focus to it, and dispatches a command to load the list of existing sessions (excluding the current one). |
| [`plugins_dir`](paths/plugins_dir.md) | `fn` | Returns the path to the directory where plugins are stored by appending "plugins" to the application's configuration directory. The result is returned within a `Result` wrapper to handle potential file system errors. |
| [`populate_artifact_from_tool`](app/populate_artifact_from_tool.md) | `fn` | Extracts a file path from a `ToolCall` argument and loads the corresponding file content into the active artifact state. If successful, it updates the UI to display the newly loaded artifacts pane. |
| [`project_dir_for_cwd`](paths/project_dir_for_cwd.md) | `fn` | Calculates and returns the full directory path for the current working directory's associated project. It combines the base projects directory with the specific project ID derived from the current context. |
| [`project_docs_db_file_for_cwd`](paths/project_docs_db_file_for_cwd.md) | `fn` | Returns the full file path to the `docs.db` SQLite database located within the current working directory. The function constructs this path by appending "docs.db" to the result of `project_dir_for_cwd`. |
| [`project_id_for_cwd`](paths/project_id_for_cwd.md) | `fn` | Computes a unique hexadecimal identifier for the current working directory by hashing its canonicalized path. This function serves as the primary mechanism to generate stable project IDs based on the filesystem location. |
| [`project_memory_db_file_for_cwd`](paths/project_memory_db_file_for_cwd.md) | `fn` | Constructs and returns the full path to the project's memory database file based on the current working directory. |
| [`projects_dir`](paths/projects_dir.md) | `fn` | Returns the path to the projects directory located within the user's application configuration folder. |
| [`publish_event`](app/publish_event.md) | `fn` | Publishes the specified application event to the registry's event bus. This broadcasts the event to all registered subscribers within the application context. |
| [`refresh_models`](app/refresh_models.md) | `fn` | Dispatches the `RefreshModels` command to update agent models and updates the Qdrant health status based on configuration. This method acts as a dispatcher, ensuring model refresh is treated as a capability boundary command. |
| [`refresh_tool_pane_browse_list`](app/refresh_tool_pane_browse_list.md) | `fn` | Refreshes the internal tool pane state by retrieving all available tool schemas from the registry and populating the `tools` vector with parsed definitions. It extracts function names, descriptions, and full schemas to create UI-ready objects. |
| [`remove_char`](app/remove_char.md) | `fn` | Removes the character at the specified index from the given `String`. It handles Unicode grapheme clusters correctly by calculating byte indices based on character positions. If the index is out of bounds, no changes are made to the string. |
| [`run_cli_if_requested`](cli/run_cli_if_requested.md) | `fn` | Parses command-line arguments and executes the requested subcommand (Docs ingestion or Eval execution). Returns `true` if a valid command was identified and executed, or `false` if no command was provided. |
| [`save_artifact`](app/save_artifact.md) | `fn` | Attempts to persist the currently active artifact's content to its designated file path on disk. If no path is set, it logs a message instructing the user to open a file from the tree first. |
| [`save_config`](app/save_config.md) | `fn` | Persist the current application configuration to disk and triggers UI reset and state update events. If saving fails, it logs an error message without halting execution. |
| [`save_to`](config/save_to.md) | `fn` | Serializes the current configuration object to YAML format and writes it to the specified file path. Returns an error if serialization or file writing fails. |
| [`seed_config_if_missing`](main/seed_config_if_missing.md) | `fn` | Ensures a configuration file exists at the specified path by copying from local dev config or creating defaults if missing. |
| [`seed_snippets_if_missing`](main/seed_snippets_if_missing.md) | `fn` | Ensures the `document-module.yaml` snippet file exists within the specified directory. If the file is missing, it creates it using default content. |
| [`seed_system_prompt_if_missing`](main/seed_system_prompt_if_missing.md) | `fn` | Checks if the file at the specified path exists; if not, it creates the file and writes a default system prompt into it. Returns an error if file operations fail. |
| [`seed_themes_if_missing`](main/seed_themes_if_missing.md) | `fn` | Copies missing theme configuration files from the source directory into the specified themes directory if no files currently exist there. If the source directory cannot be discovered, the function completes successfully without copying anything. |
| [`set_focus`](app/set_focus.md) | `fn` | Publishes a UI event to update the application's active focus target. |
| [`set_mcp_manager`](app/set_mcp_manager.md) | `fn` | Assigns a new MCP client manager instance to the application context. |
| [`snippets_dir`](paths/snippets_dir.md) | `fn` | Returns the full path to the directory where user-defined snippets are stored, located within the application's configuration folder. |
| [`sqlite_storage_db_path`](paths/sqlite_storage_db_path.md) | `fn` | Resolves the absolute file system path for the SQLite database storage, supporting configuration overrides and migrating legacy `omen.db` files from the current directory if necessary. |
| [`suggest_ghidra_mcp`](config/suggest_ghidra_mcp.md) | `fn` | Detects if Wine is available and searches for the Ghidra MCP server executable at predefined Windows or Wine paths. Returns a configured `McpServerConfig` if found, otherwise returns a placeholder configuration with the expected command but disabled status. |
| [`supports_model_management`](config/supports_model_management.md) | `fn` | Returns `true` if the current instance is an LM Studio configuration, indicating support for model management features. Returns `false` otherwise. |
| [`sync_from_archon_state`](app/sync_from_archon_state.md) | `fn` | This asynchronous function synchronizes the application's local state with the `ArchonState` lock, acting as the single source of truth for session data, UI configuration, model loading status, and event logs. It updates internal fields, manages menu selections safely within bounds, and dispatches specific UI events when new conditions (such as a missing loaded model) are detected. |
| [`sync_ui_state`](app/sync_ui_state.md) | `fn` | Synchronizes the internal application state with `self.ui_state` for UI rendering, excluding domain logic handled elsewhere. It aggregates current artifact details, tool call logs, session lists, context usage metrics, and pane visibility flags into a unified snapshot. |
| [`sync_vectordb_from_config`](app/sync_vectordb_from_config.md) | `fn` | Initializes or resets the internal vector database instance based on the current configuration settings. It creates a new `VectorDb` client with configured parameters and an LLM studio client if enabled, otherwise clears it. |
| [`system_prompt_file`](paths/system_prompt_file.md) | `fn` | Retrieves the file path for the system prompt configuration by joining the application's config directory with the filename "system_prompt.md". |
| [`themes_dir`](paths/themes_dir.md) | `fn` | Returns the absolute path to the directory used for storing user themes, located within the application configuration folder. |
| [`ui_set_focus`](app/ui_set_focus.md) | `fn` | Queues an application event to update the current UI input focus target. |
| [`ui_set_help_scroll`](app/ui_set_help_scroll.md) | `fn` | Publishes a UI event to update the application's help interface scroll position. |
| [`ui_set_mcp_cursor`](app/ui_set_mcp_cursor.md) | `fn` | Sets the mouse cursor position for the MCP (Multi-Cursor Pointer) interface by publishing a `SetMcpCursor` event. This method triggers an immediate UI update via the application's event dispatching system. |
| [`ui_set_pane_visible`](app/ui_set_pane_visible.md) | `fn` | Publishes an event to toggle the visibility of a specific UI pane. This function delegates the state change request to the application's event loop via `AppEvent`. |
| [`ui_toggle_pane`](app/ui_toggle_pane.md) | `fn` | Toggles the visibility of a specific UI pane by publishing an `AppEvent` to handle state changes. This method delegates the toggle logic to the application's event system without directly modifying the UI state itself. |
| [`validate`](config/validate.md) | `fn` | Validates the configuration structure to ensure all required fields are present and values fall within acceptable ranges before use. It performs specific checks on LLM parameters, optional VectorDB and Web research settings, and ensures MCP server configurations match their transport requirements. |
| [`ActionContext`](editor_core/ActionContext.md) | `struct` | Holds layout metrics required by actions within the editor core, defining wrapping constraints and view dimensions. |
| [`App`](app/App.md) | `struct` | Represents the main application state and orchestrates UI components, tool execution, model management, and system health monitoring. It maintains persistent data such as configuration, session lists, and cached evaluation results across redraw cycles. |
| [`AuxHost`](config/AuxHost.md) | `struct` | Represents the configuration details for an auxiliary host connection. It defines the target address, network port, specific model identifier, and an optional human-readable label. |
| [`Cli`](cli/Cli.md) | `struct` | Represents the root command-line interface structure that holds an optional subcommand. It serves as the entry point for parsing arguments using the `clap` crate. |
| [`Config`](config/Config.md) | `struct` | Represents the top-level application configuration containing settings for LLMs, security, UI, and various optional subsystems like storage or plugins. Fields with `#[serde(default)]` are optional and default to their type's zero value if omitted in serialization. |
| [`ContextPipelineConfig`](config/ContextPipelineConfig.md) | `struct` | Defines the configuration parameters for the OMEN Context Pipeline, controlling how Structured Context Packages (SCPs) are built, persisted, and injected into system prompts. It governs file selection strategies, semantic supplements, impact analysis, and token budgeting constraints. |
| [`Cursor`](editor_core/Cursor.md) | `struct` | Represents the state of the cursor within the editor core. Tracks current coordinates (`x`, `y`), preferred column position (`desired_x`), and an optional anchor for text selection operations. |
| [`DocsConfig`](config/DocsConfig.md) | `struct` | Configuration struct defining parameters for document embedding and vector database storage. It controls chunking size, collection names, search depth, and filtering thresholds for item embedding into Qdrant. |
| [`EditRecord`](editor_core/EditRecord.md) | `struct` | Represents a single edit operation within the editor core, storing both forward and inverse text changes along with cursor state transitions. It captures the document's cursor positions before and after an edit to support undo/redo functionality accurately. |
| [`EditorBuffer`](editor_core/EditorBuffer.md) | `struct` | Represents the mutable state of an editor instance, managing text content, cursor positions, viewport scrolling, and history stacks for undo/redo operations. |
| [`LlmConfig`](config/LlmConfig.md) | `struct` | Represents the configuration settings for an LLM connection and its associated context management behavior. It includes network parameters, generation hyperparameters, and specific options for handling context length, summarization, and token retention during compaction. |
| [`McpConfig`](config/McpConfig.md) | `struct` | Represents the root configuration structure for MCP server connections, containing an optional list of server definitions. |
| [`McpServerConfig`](config/McpServerConfig.md) | `struct` | Represents the configuration settings for an MCP server instance, defining its execution parameters and transport protocol details. It handles both command-based execution and SSE transport scenarios. |
| [`MemoryConfig`](config/MemoryConfig.md) | `struct` | Defines the configuration parameters for memory management and vector database integration. It controls whether features are active, specifies target collections, and sets limits for context retention. |
| [`PendingEditGroup`](editor_core/PendingEditGroup.md) | `struct` | Represents a group of edits pending finalization, storing the editor's state prior to the operation. It captures text content, cursor positions, and metadata required for undo operations or transaction grouping. |
| [`PluginsConfig`](config/PluginsConfig.md) | `struct` | Configuration structure for managing plugin tool settings. The `enabled` flag determines whether the system loads plugins from the user's configuration directory (`~/.config/omen/plugins`). |
| [`Position`](editor_core/Position.md) | `struct` | Represents a coordinate pair within the editor grid, where `x` denotes the column and `y` denotes the row. Both components are stored as unsigned integers (`usize`). |
| [`PostgresStorageConfig`](config/PostgresStorageConfig.md) | `struct` | Configuration structure for connecting to a PostgreSQL storage backend. It defines the connection URL, target database schema, and network timeout parameters. |
| [`RedactedString`](config/RedactedString.md) | `struct` | A wrapper struct used to hold a string value that should be treated as sensitive or redacted data. It encapsulates a `String` while allowing for custom display logic to prevent accidental exposure of the underlying content. |
| [`ResearchConfig`](config/ResearchConfig.md) | `struct` | Configuration structure defining the execution limits for a research task. It controls the depth of query generation and the volume of source material processed during research operations. |
| [`SecurityConfig`](config/SecurityConfig.md) | `struct` | Represents the configuration settings for runtime security controls, including command restrictions, confirmation requirements, and step limits. It distinguishes between persistent configuration fields and transient session-specific overrides that are not serialized to disk. |
| [`SelfModConfig`](config/SelfModConfig.md) | `struct` | Configuration struct controlling behavior for repository-mutating operations and self-modification workflows. It determines whether mutations are gated through a planning phase and sets defaults for validation and application strategies. |
| [`Snippet`](app/Snippet.md) | `struct` | Represents a named code snippet containing an identifier and its associated content string. Used for storing reusable segments of source code or text within the application. |
| [`SnippetManifest`](app/SnippetManifest.md) | `struct` | Represents metadata for a code snippet, storing its identifier and content. |
| [`SnippetsConfig`](config/SnippetsConfig.md) | `struct` | Configuration structure enabling or disabling snippet expansion when typing `/name` in the input field. |
| [`SqliteStorageConfig`](config/SqliteStorageConfig.md) | `struct` | Configuration structure for SQLite storage settings. Holds optional database file path for persistent storage. |
| [`StorageConfig`](config/StorageConfig.md) | `struct` | Represents the configuration for various storage backends, including SQLite and PostgreSQL. Each field allows default values to be applied if not explicitly specified during deserialization. |
| [`TextDelta`](editor_core/TextDelta.md) | `struct` | Represents a delta of text changes relative to a specific position within the editor. It tracks the starting location and the content removed or added during an edit operation. |
| [`UiConfig`](config/UiConfig.md) | `struct` | Represents the configuration settings for the user interface and logging behavior of the application. It defines visibility toggles for various UI panels, the active visual theme, and the verbosity level for logs. |
| [`VectorDbConfig`](config/VectorDbConfig.md) | `struct` | Configuration struct for the vector database connection and search parameters. It defines connection details, model settings, and operational limits for embedding queries. |
| [`VisibleLine`](editor_core/VisibleLine.md) | `struct` | Represents a single visible line in the editor with optional cursor and selection information. Used to track the state of individual lines including text content and cursor positions. |
| [`VisualRow`](editor_core/VisualRow.md) | `struct` | Represents a single visible row within the editor buffer, mapping visual content to document line numbers and character ranges. |
| [`WebConfig`](config/WebConfig.md) | `struct` | Represents the configuration settings for the web search integration module. It defines operational parameters including connection targets, performance limits, caching behavior, and optional features like result limiting and specific readers. |

## Dependencies
- `agent`
- `anyhow`
- `app`
- `app_core`
- `arboard`
- `buffer`
- `clap`
- `config`
- `crate::agent`
- `crate::app_core`
- `crate::config`
- `crate::storage`
- `crate::ui`
- `crate::vectordb`
- `crossterm`
- `indexer`
- `llm`
- `ratatui`
- `self`
- `serde`
- `std`
- `std::fs`
- `std::path`
- `std::sync`
- `std::time`
- `storage`
- `tokio::sync`
- `unicode_segmentation`


## Entry Points
Execution initializes at `main (fn)` in `main.rs`, launching the TUI event loop or CLI handling. Application state construction occurs asynchronously via `new (fn)`. Configuration is validated through `validate` and loaded from disk using `load_from` or seeded with `seed_config_if_missing`. Filesystem paths are resolved using functions like `config_file`, `docs_db_file`, and `sqlite_storage_db_path`. CLI subcommands are dispatched by `run_cli_if_requested`, while UI interactions trigger state sync via `sync_ui_state` or event publishing through `publish_event`.
