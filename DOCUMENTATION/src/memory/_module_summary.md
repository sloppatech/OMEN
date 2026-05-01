# Module: `src/memory`

## Purpose
The `src/memory` module provides a durable memory storage subsystem built on SQLite. It defines scopes (`MemoryScope`) and tiers (`MemoryTier`) to classify data by context and permanence. Core capabilities include initializing the database schema, creating indexed items with unique identifiers, performing full-text search queries, and programmatically promoting items between storage tiers.

## Architecture
The module relies on `rusqlite` for SQLite interaction and `anyhow` for error handling. Data models are defined via the `MemoryItem` struct, while configuration is handled through the `MemoryScope` and `MemoryTier` enums. The persistence layer is managed by `open_sqlite` and `open_db`, which initialize a thread-safe connection and enforce schema requirements (including an FTS5 virtual table) via `ensure_schema`. Operational logic includes `add_item` for ingestion, `search_text` for retrieval, and `promote_tier` for lifecycle transitions. String conversion helpers (`as_str`, `parse`) facilitate serialization between enums and string representations.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`MemoryScope`](mod/MemoryScope.md) | `enum` | Represents the available scopes for memory management contexts. |
| [`MemoryTier`](mod/MemoryTier.md) | `enum` | Defines the three distinct categories of memory storage types available in the system. These tiers categorize data based on its temporal relevance and permanence. |
| [`add_item`](mod/add_item.md) | `fn` | Creates a new memory item in the database with a unique UUID and timestamp. Performs best-effort indexing for full-text search functionality. |
| [`as_str`](mod/as_str.md) | `fn` | Converts a `MemoryTier` enum instance into its corresponding string representation. This method consumes the value and returns a static string slice indicating the tier type. |
| [`as_str`](mod/as_str_2.md) | `fn` | Converts the `MemoryScope` instance into its corresponding string representation. Returns `"global"` for global scope or `"project"` for project scope. |
| [`ensure_schema`](mod/ensure_schema.md) | `fn` | Ensures the existence of the database schema required for memory storage. It creates the `memory_items` table and a supporting index, then attempts to create an FTS5 virtual table for full-text search without failing if it already exists. |
| [`open_db`](mod/open_db.md) | `fn` | Opens an SQLite database connection at the specified path and ensures the schema is initialized. Returns a `Result` containing the active `Connection` or an error if opening or initialization fails. |
| [`open_sqlite`](mod/open_sqlite.md) | `fn` | Opens an SQLite database connection at the specified path in read-write mode. Automatically creates the database file if it does not exist and enables full mutex functionality for thread safety. |
| [`parse`](mod/parse.md) | `fn` | Parses a string to create an instance of `MemoryTier`. Returns the corresponding variant if the input matches a known tier, otherwise returns `None`. |
| [`promote_tier`](mod/promote_tier.md) | `fn` | Promotes memory items from a source tier to a destination tier by updating the `tier` column in the database. Returns the number of rows that were updated. |
| [`search_text`](mod/search_text.md) | `fn` | Searches the `memory_items` table for entries matching a text query within their content or tags, filtered by specific memory tiers. It ensures the database schema is up to date and returns results ordered by creation time. |
| [`MemoryItem`](mod/MemoryItem.md) | `struct` | Represents a single entry within the memory storage system, encapsulating an identifier, classification tier, and associated textual data. |

## Dependencies
- `anyhow`
- `rusqlite`
- `std::path`


## Entry Points
- **Database Initialization**: `open_db(path)` opens a connection with schema enforcement; `ensure_schema()` creates the `memory_items` table and FTS5 index. - **Item Management**: `add_item()` inserts new entries with UUIDs and timestamps. - **Retrieval**: `search_text(query, tiers)` executes full-text searches filtered by tier. - **Lifecycle Operations**: `promote_tier(source, destination)` updates item classifications. - **Utilities**: `parse(str)` instantiates `MemoryTier` from strings; `as_str()` converts enum variants to static string slices.
