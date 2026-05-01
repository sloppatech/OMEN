# Module: `src/storage`

## Purpose
The `src/storage` module provides a unified asynchronous interface for managing user sessions and message history across two persistent backends: PostgreSQL and SQLite. It abstracts database interactions to ensure thread-safe access, handling session lifecycle operations (creation, renaming, deletion), message persistence, and summary management while converting storage errors into fatal domain errors.

## Architecture
The module implements the `Storage` trait via concrete types `PostgresStorage` and `SqliteStorage`. `PostgresStorage` utilizes `tokio_postgres` for asynchronous database connections with schema validation, while `SqliteStorage` wraps `rusqlite` connections in `Arc<Mutex>` to guarantee thread safety. Both backends offload blocking I/O operations (such as SQLite queries) to a background thread pool or async blocking tasks to prevent runtime starvation. The module relies on `chrono` for timestamp management, `parking_lot` for synchronization primitives, and `anyhow` for error handling, delegating domain-specific logic to `crate::app_core`.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`connect`](postgres/connect.md) | `fn` | Establishes an asynchronous connection to a PostgreSQL database with a specified schema and timeout. Validates the schema identifier before attempting to connect and spawns a background task to monitor the connection lifecycle. |
| [`create_session`](postgres/create_session.md) | `fn` | Creates a new session record in the database with a generated UUID and returns its unique identifier. |
| [`create_session`](postgres/create_session_2.md) | `fn` | Creates a new database session by delegating to the underlying `Storage` implementation. It wraps any storage errors into a fatal `DomainError`. |
| [`create_session`](sqlite/create_session.md) | `fn` | Creates a new session record in the SQLite database and returns its unique identifier. The operation generates a UUID, captures the current timestamp, and executes an asynchronous blocking task to ensure thread safety. |
| [`create_session`](sqlite/create_session_2.md) | `fn` | Creates a new session record in the SQLite database and returns its generated UUID. The operation is executed on a background thread pool to prevent blocking the async runtime. |
| [`delete_session`](postgres/delete_session.md) | `fn` | Asynchronously removes a specific user session by deleting its associated records from both the messages and sessions tables in the PostgreSQL database. This ensures data consistency by clearing related message history along with the session metadata. |
| [`delete_session`](postgres/delete_session_2.md) | `fn` | Deletes a specific user session from the storage layer. This method wraps the underlying `Storage::delete_session` call and converts any storage errors into fatal domain errors. |
| [`delete_session`](sqlite/delete_session.md) | `fn` | Removes all messages associated with a specific session and then deletes the session record itself from the SQLite database. This operation executes asynchronously on a blocking thread pool to prevent UI or server starvation. |
| [`delete_session`](sqlite/delete_session_2.md) | `fn` | Asynchronously deletes all messages and the corresponding entry for a specific session from the SQLite database. The operation is executed on a background thread pool to avoid blocking the async runtime. |
| [`init`](postgres/init.md) | `fn` | Initializes the PostgreSQL database schema by creating necessary tables and indexes for session management, message history, memory items, documentation storage, and SCP artifacts. |
| [`list_sessions`](postgres/list_sessions.md) | `fn` | Asynchronously retrieves a list of all stored sessions from the PostgreSQL database. The results are ordered by creation date in descending order and include session metadata such as ID, name, creation timestamp, and associated model. |
| [`list_sessions`](postgres/list_sessions_2.md) | `fn` | Retrieves a vector of all active sessions from the storage layer. It aggregates session identifiers, user IDs, creation timestamps, and optional metadata into tuples wrapped in a `Result`. Errors encountered during retrieval are mapped to `DomainError::Fatal` with descriptive messages. |
| [`list_sessions`](sqlite/list_sessions.md) | `fn` | Retrieves a list of all stored sessions from the SQLite database in reverse chronological order. The function executes synchronously on a background thread pool to avoid blocking the async runtime and handles various timestamp formats for robustness. |
| [`list_sessions`](sqlite/list_sessions_2.md) | `fn` | Retrieves a complete list of all stored sessions from the SQLite database and returns them ordered by creation time descending. |
| [`load_session_history`](postgres/load_session_history.md) | `fn` | Retrieves the complete message history for a specific session from the PostgreSQL database and reconstructs it into a vector of `Message` objects. It handles deserialization of JSON-encoded tool calls stored in the database. |
| [`load_session_history`](postgres/load_session_history_2.md) | `fn` | Retrieves the complete history of messages associated with a specific session ID from the Postgres storage layer. It wraps lower-level storage errors into fatal domain errors for consistent error handling. |
| [`load_session_history`](sqlite/load_session_history.md) | `fn` | Retrieves the complete message history for a specific chat session from the SQLite database. The function executes the query within a blocking task to prevent UI thread starvation and deserializes any JSON-encoded tool calls into their struct representations. |
| [`load_session_history`](sqlite/load_session_history_2.md) | `fn` | Retrieves the complete message history for a specified session from the SQLite database. The function executes an asynchronous blocking task to query and deserialize stored messages ordered by timestamp. |
| [`load_session_summary`](postgres/load_session_summary.md) | `fn` | Asynchronously retrieves the summary text for a specific session from the database. Returns `None` if no matching session is found or an error occurs during retrieval. |
| [`load_session_summary`](postgres/load_session_summary_2.md) | `fn` | Retrieves the summary string for a specific session identified by `session_id`. It wraps the underlying storage operation and converts any storage errors into fatal domain errors. |
| [`load_session_summary`](sqlite/load_session_summary.md) | `fn` | Asynchronously retrieves the stored summary for a specific session from the SQLite database. The query is executed on a blocking thread pool to prevent UI freezing, returning `None` if no matching session exists. |
| [`load_session_summary`](sqlite/load_session_summary_2.md) | `fn` | Asynchronously retrieves the summary text for a specific session from the SQLite database. The operation executes on a blocking thread to prevent UI freezing and returns an optional string wrapped in a result type to handle potential I/O errors. |
| [`messages_table`](postgres/messages_table.md) | `fn` | Returns the fully qualified name of the PostgreSQL table used for storing messages. The result combines the configured schema name with the literal table suffix "messages". |
| [`new`](sqlite/new.md) | `fn` | Initializes a new SQLite database connection at the specified path. It automatically creates and migrates required tables (`sessions`, `messages`, `scp_artifacts`, `session_last_scp`) to ensure schema compatibility, including adding legacy columns if they are missing. |
| [`rename_session`](postgres/rename_session.md) | `fn` | Asynchronously updates the name of an existing session in the database. It executes a SQL UPDATE statement targeting the specific sessions table associated with the storage instance. |
| [`rename_session`](postgres/rename_session_2.md) | `fn` | Asynchronously renames an existing session to a new identifier within the storage backend. It wraps the underlying `Storage::rename_session` call and converts any resulting errors into a fatal `DomainError`. |
| [`rename_session`](sqlite/rename_session.md) | `fn` | Asynchronously renames an existing session in the SQLite database by updating its `name` field. This operation executes the update logic on a background thread to avoid blocking the async runtime. |
| [`rename_session`](sqlite/rename_session_2.md) | `fn` | Asynchronously renames an existing session in the SQLite database by executing a blocking update operation. It returns an error if the specified session ID is not found or if the database transaction fails. |
| [`save_message`](postgres/save_message.md) | `fn` | Stores a message within the PostgreSQL `messages` table for a specific session. It serializes tool call data to JSON before persisting the record with a UTC timestamp. |
| [`save_message`](postgres/save_message_2.md) | `fn` | Asynchronously saves a message to the PostgreSQL storage backend for the specified session. It wraps any underlying storage errors into a fatal `DomainError`. |
| [`save_message`](sqlite/save_message.md) | `fn` | Asynchronously persists a message to the SQLite database within a background blocking task. It serializes optional tool call data and records the current UTC timestamp before inserting the record. |
| [`save_message`](sqlite/save_message_2.md) | `fn` | Asynchronously persists a chat message to the SQLite database within a specific session. The function clones required data and executes an insert operation on a blocking thread pool to ensure non-blocking I/O performance. |
| [`save_session_summary`](postgres/save_session_summary.md) | `fn` | Updates the `summary` and `summary_updated_at` fields for a specific session record in the PostgreSQL database. The method executes an asynchronous update operation within the configured table. |
| [`save_session_summary`](postgres/save_session_summary_2.md) | `fn` | Saves a textual summary for a specific user session by delegating to the underlying storage implementation and converting errors to fatal domain errors. |
| [`save_session_summary`](sqlite/save_session_summary.md) | `fn` | Updates the summary text and timestamp for a specific session in the SQLite database. This operation executes on a blocking thread to prevent UI freezing during I/O. |
| [`save_session_summary`](sqlite/save_session_summary_2.md) | `fn` | Updates the summary text and timestamp for a specific session in the SQLite database. The operation executes within a blocking task to prevent UI freezing during I/O operations. |
| [`sessions_table`](postgres/sessions_table.md) | `fn` | Returns the fully qualified name of the PostgreSQL sessions table based on the configured schema. |
| [`validate_ident`](postgres/validate_ident.md) | `fn` | Validates that a database schema identifier is non-empty and contains only ASCII alphanumeric characters or underscores. Returns an error if the input fails these validation rules. |
| [`PostgresStorage`](postgres/PostgresStorage.md) | `struct` | Represents a storage backend implementation for PostgreSQL, encapsulating the database connection and schema configuration. It provides thread-safe access to the specified schema within the target database. |
| [`SqliteStorage`](sqlite/SqliteStorage.md) | `struct` | A storage implementation for SQLite databases that manages database connections. It wraps the connection in an `Arc` and `Mutex` to ensure thread-safe access across multiple threads. |
| [`Storage`](mod/Storage.md) | `trait` | Defines the asynchronous interface for persistent storage operations related to user sessions and messages. It ensures thread-safe access (`Send + Sync`) for managing session lifecycle, message history, and summaries. |

## Dependencies
- `anyhow`
- `async_trait`
- `chrono`
- `crate::app_core`
- `crate::llm`
- `crate::storage`
- `parking_lot`
- `rusqlite`
- `sqlite`
- `std::path`
- `std::sync`
- `tokio::task`
- `tokio_postgres`


## Entry Points
- **Connection & Initialization**: `connect` (Postgres), `new` (SQLite), `init` (Postgres schema). - **Session Management**: `create_session`, `delete_session`, `rename_session`, `list_sessions`. - **Data Retrieval**: `load_session_history`, `load_session_summary`. - **Persistence**: `save_message`, `save_session_summary`. - **Utilities**: `validate_ident` (schema validation), `sessions_table`, `messages_table` (table name generation).
