# Module: `src/agent/tools/memory`

## Purpose
This module provides four distinct tools (`memory_add`, `memory_delete`, `memory_search`, `memory_update`) for managing an agent's long-term memory. It supports storing new entries, retrieving historical records via text or semantic search (with Qdrant integration), updating existing items by ID, and deleting specific records from a PostgreSQL or SQLite backend.

## Architecture
The module follows a struct-based handler pattern where each operation is encapsulated in a dedicated unit struct: `MemoryAddTool`, `MemoryDeleteTool`, `MemorySearchTool`, and `MemoryUpdateTool`. These structs act as markers or containers implementing traits for tool execution logic. Each tool exposes three primary entry points via associated functions: - `name()`: Returns the unique string identifier (e.g., `"memory_add"`). - `description()`: Provides a human-readable explanation of capabilities, including scope filtering and embedding options. - `schema()`: Defines the JSON schema for input validation, specifying required fields like "tier" or "content". - `execute()`: Performs the actual operation (store, delete, search, update) on the configured storage backend.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](memory_add/description.md) | `fn` | Returns a string summarizing the tool's ability to add memory items (working, episodic, or factual) and optionally embed them into Qdrant for semantic retrieval. |
| [`description`](memory_delete/description.md) | `fn` | Returns the human-readable explanation of this tool's purpose and recommended usage sequence for memory management operations. |
| [`description`](memory_search/description.md) | `fn` | Returns a text string describing the memory search tool's capabilities, including support for text/semantic search and scope filtering (global or project). |
| [`description`](memory_update/description.md) | `fn` | Returns a string describing the purpose of this tool, which is to update the content and/or tags of an existing memory item by ID. Users should use `memory_search` first to find the required ID. |
| [`execute`](memory_add/execute.md) | `fn` | Stores a new memory item into the configured storage backend (PostgreSQL or SQLite) based on provided parameters. If enabled in configuration, it also embeds and stores the content in the vector database for semantic search. |
| [`execute`](memory_delete/execute.md) | `fn` | Deletes specified memory items from the configured storage backend (PostgreSQL or SQLite). It validates that memory is enabled and ensures the provided list of IDs contains valid UUIDs before performing the deletion. |
| [`execute`](memory_search/execute.md) | `fn` | Executes a search across the configured memory system (Postgres or SQLite) and optional vector database to retrieve relevant historical records. It supports filtering by scope, memory tier, and mode (text vs. semantic/hybrid), returning formatted snippets of matching items. |
| [`execute`](memory_update/execute.md) | `fn` | Updates an existing memory item identified by its unique ID, allowing modification of its content and/or tags. The operation validates configuration flags and selects the appropriate storage backend (Postgres or SQLite) based on the `config` settings. |
| [`name`](memory_add/name.md) | `fn` | Returns the constant string identifier for this tool, which is `"memory_add"`. This method allows external systems to query the specific name of the memory addition functionality. |
| [`name`](memory_delete/name.md) | `fn` | Returns the identifier string for the memory deletion tool, used to register and identify the operation. |
| [`name`](memory_search/name.md) | `fn` | Returns the constant string identifier `"memory_search"` for this tool instance. |
| [`name`](memory_update/name.md) | `fn` | Returns the identifier string for this tool, which is `"memory_update"`. This method is used to uniquely identify the tool within the agent's registry. |
| [`schema`](memory_add/schema.md) | `fn` | Returns a JSON schema object defining the expected parameters for adding memory, including tier, scope, content, tags, and embedding options. It specifies required fields ("tier", "content") and optional configuration for vector database integration. |
| [`schema`](memory_delete/schema.md) | `fn` | Returns a JSON Schema object that defines the required input parameters for the memory deletion tool. It specifies the structure of the `ids` array and the optional `scope` string. |
| [`schema`](memory_search/schema.md) | `fn` | Returns a JSON schema object defining the expected parameters and validation rules for memory search operations. The schema specifies required fields, optional filters, and default values for the search interface. |
| [`schema`](memory_update/schema.md) | `fn` | Returns a JSON Schema object that defines the structure for updating memory items, including constraints on ID, content, tags, and scope. |
| [`MemoryAddTool`](memory_add/MemoryAddTool.md) | `struct` | Represents the tool handler responsible for adding memory entries within an agent system context. |
| [`MemoryDeleteTool`](memory_delete/MemoryDeleteTool.md) | `struct` | An empty marker type representing the tool responsible for deleting data from memory within the agent's execution environment. It serves as a placeholder for future implementation logic or trait binding. |
| [`MemorySearchTool`](memory_search/MemorySearchTool.md) | `struct` | Defines the core tool interface for performing memory searches within an agent context. This unit struct acts as a container or marker type intended to implement specific search capabilities via associated traits or methods. |
| [`MemoryUpdateTool`](memory_update/MemoryUpdateTool.md) | `struct` | A marker struct representing the tool responsible for performing memory updates within the agent's execution context. It serves as a container to identify and invoke specific memory modification operations. |

## Dependencies
- None extracted.


## Entry Points
The module exposes four distinct tool interfaces: 1. **`src/agent/tools/memory/memory_add.rs`**: Exports `MemoryAddTool`, handling insertion of working, episodic, or factual memory with optional vector embedding. 2. **`src/agent/tools/memory/memory_delete.rs`**: Exports `MemoryDeleteTool`, responsible for removing items by a list of valid UUIDs. 3. **`src/agent/tools/memory/memory_search.rs`**: Exports `MemorySearchTool`, enabling text, semantic, or hybrid search with scope and tier filtering. 4. **`src/agent/tools/memory/memory_update.rs`**: Exports `MemoryUpdateTool`, allowing modification of content and tags for a specific memory ID.
