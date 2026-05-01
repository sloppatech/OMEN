# Module: `src/agent/tools/fs`

## Purpose
This module provides filesystem interaction tools for an agent, enabling safe and controlled file operations including appending, reading (with chunking), writing, searching/replacing content, and listing directories. Each tool enforces strict security constraints, self-modification gating, atomicity guarantees, and staleness checks to prevent data loss or unsafe edits.

## Architecture
- **Tool Wrappers**: Five distinct structs (`FileAppendTool`, `FileReadTool`, `FileWriteTool`, `LsTool`, `SearchReplaceTool`) encapsulate tool-specific logic and thread-safe state (e.g., mutex-guarded counters, read trackers). - **Operation Handlers**: Each tool exposes three core functions: `name` (identifier), `description` (human-readable purpose), and `execute` (async operation implementation). Additionally, each provides a `schema` function returning JSON definitions for input validation. - **Safety & Concurrency**: All operations perform path validation, security checks, and optional rate-limiting/caching (`FileReadTool`, `FileWriteTool`). Search/replace ensures atomicity via temporary files; write/appends prevent unsafe self-modification without planning. - **Dependencies**: Relies solely on `std::io` for low-level I/O operations.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](append_file/description.md) | `fn` | Returns a localized string describing the purpose of this tool: appending content to the end of a file. It highlights that the operation creates files if they do not exist and is optimized for incremental document building without holding full context. |
| [`description`](ls/description.md) | `fn` | Returns a textual description of the tool's purpose, which is to list files and subdirectories in a specified path. This method provides metadata used to explain the tool's functionality within an agent context. |
| [`description`](read_file/description.md) | `fn` | Returns a descriptive string explaining that this tool reads file content from the filesystem, with optional support for line ranges. It explicitly advises using chunked reading (100-200 lines) for files exceeding 500 lines to prevent context window overflow. |
| [`description`](search_replace/description.md) | `fn` | Returns a string explaining that this tool applies an Aider-style SEARCH/REPLACE edit to a file. It highlights the method's ability to use multiple normalization strategies and handle files with minor deviations from the search block. |
| [`description`](write_file/description.md) | `fn` | Returns a human-readable string describing the file writing operation. The text indicates that this tool is used to create or update source code, configuration, and documentation files. |
| [`execute`](append_file/execute.md) | `fn` | Asynchronously appends text content to a specified file on the filesystem. It enforces strict self-modification gating rules when invoked by the agent to prevent unsafe direct edits without a plan. |
| [`execute`](ls/execute.md) | `fn` | Asynchronously lists the contents of a directory specified in `args`. It validates the path against security constraints and returns a formatted string listing files and subdirectories. |
| [`execute`](read_file/execute.md) | `fn` | Reads a file from the filesystem with optional line-range constraints, applying path validation and security checks before returning content. It supports caching and rate-limiting to prevent repeated reading of unchanged files. |
| [`execute`](search_replace/execute.md) | `fn` | Performs a search and replace operation on a file's contents with optional fuzzy matching and safety checks. It validates the target path, ensures the file hasn't been modified externally (staleness check), applies the transformation atomically to prevent data loss, and returns a status message indicating success or failure. |
| [`execute`](write_file/execute.md) | `fn` | Performs an atomic write operation to a file system path after validating input and checking for self-modification constraints. It ensures data integrity using temporary files and provides warnings if the target file has changed since its last read. |
| [`name`](append_file/name.md) | `fn` | Returns the identifier string used to reference this file system tool operation. |
| [`name`](ls/name.md) | `fn` | Returns the canonical identifier string for this agent tool. It is used to recognize the command within the system registry. |
| [`name`](read_file/name.md) | `fn` | Returns the unique identifier string for this file system tool instance. |
| [`name`](search_replace/name.md) | `fn` | Retrieves the constant identifier string representing this tool. |
| [`name`](write_file/name.md) | `fn` | Returns the unique identifier string for this file system tool instance. This method is typically used to match or dispatch operations based on their names. |
| [`schema`](append_file/schema.md) | `fn` | Returns a JSON schema definition describing the arguments required for the append file tool, including path and content fields. |
| [`schema`](ls/schema.md) | `fn` | Returns a JSON object representing the input interface for this tool, defining available parameters and their types. |
| [`schema`](read_file/schema.md) | `fn` | Returns a JSON Schema object describing the parameters required for reading file contents via the `read_file` tool. It defines the structure, types, and optional constraints for the path and line range arguments. |
| [`schema`](search_replace/schema.md) | `fn` | Returns a JSON object defining the input parameters required for the file search and replace operation tool. It specifies the expected types, descriptions, and requirement status for each argument. |
| [`schema`](write_file/schema.md) | `fn` | Returns the JSON schema definition for the file write operation, specifying required parameters and their types. This schema is used to validate input arguments before executing the file write action. |
| [`FileAppendTool`](append_file/FileAppendTool.md) | `struct` | Represents a filesystem tool identifier used for appending content to files within the agent environment. |
| [`FileReadTool`](read_file/FileReadTool.md) | `struct` | Represents the file reading tool instance containing a thread-safe reference to the read operation tracker. It encapsulates state management for concurrent file access operations. |
| [`FileWriteTool`](write_file/FileWriteTool.md) | `struct` | A tool wrapper for file write operations that maintains thread-safe access to a read tracker for monitoring file system activity. |
| [`LsTool`](ls/LsTool.md) | `struct` | A marker type representing the file listing tool within the agent's file system module, typically used to invoke directory traversal operations. |
| [`SearchReplaceTool`](search_replace/SearchReplaceTool.md) | `struct` | Represents a thread-safe agent tool for performing file system search and replace operations. It encapsulates state tracking via an internal mutex-guarded reference counter. |

## Dependencies
- `std::io`


## Entry Points
- `src/agent/tools/fs/append_file.rs`: Exports `FileAppendTool`, its `execute`, `description`, `name`, and `schema`. - `src/agent/tools/fs/ls.rs`: Exports `LsTool`, with corresponding tool metadata functions. - `src/agent/tools/fs/read_file.rs`: Exports `FileReadTool` (includes read tracker), plus execution and schema logic. - `src/agent/tools/fs/search_replace.rs`: Exports `SearchReplaceTool` (with mutex state), search/replace executor, and safety-aware metadata. - `src/agent/tools/fs/write_file.rs`: Exports `FileWriteTool` (read tracker integration), atomic write handler, and validation schema.
