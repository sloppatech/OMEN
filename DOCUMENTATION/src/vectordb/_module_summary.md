# Module: `src/vectordb`

## Purpose
The `src/vectordb` module provides asynchronous vector database operations for managing chat history and context retrieval via Qdrant. It handles embedding generation, point indexing (upserting), and semantic search capabilities while ensuring configuration constraints and model initialization states are respected before execution.

## Architecture
The core `VectorDb` struct acts as the central handler, maintaining configuration, HTTP client state, and thread-safe flags for embedding status. It relies on `std::sync` primitives for concurrency safety and interacts with external services via `anyhow` error handling. The module delegates text-to-vector conversion to the `llm` crate (accessing specific models like LM Studio) and uses `serde` for serializing search responses (`SearchResponse`, `SearchResult`, etc.). Data integrity is maintained through deterministic ID generation using `uuid` (version 5) for upserts.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`collection_url`](mod/collection_url.md) | `fn` | Generates the full URL path for accessing a specific Qdrant collection by combining the base server URL with the collection identifier. |
| [`embed_model_id`](mod/embed_model_id.md) | `fn` | Returns the identifier string for the currently resolved embedding model. If a specific model has been dynamically resolved, it returns that; otherwise, it falls back to the default model defined in the configuration. |
| [`ensure_collection`](mod/ensure_collection.md) | `fn` | Ensures that a collection with the specified dimension exists on the Qdrant server. It attempts to retrieve the collection first and creates it if missing or returns success immediately if it already exists. |
| [`ensure_embed_model_loaded`](mod/ensure_embed_model_loaded.md) | `fn` | Ensures that the configured embedding model is loaded in LM Studio, checking for an existing instance first to avoid redundant loading. It synchronizes the resolved model ID and sets a flag indicating successful initialization. |
| [`health_check`](mod/health_check.md) | `fn` | Performs an asynchronous health check by sending a GET request to the `/healthz` endpoint of the configured Qdrant URL. Returns `true` if the service responds with a successful status code, otherwise returns `false`. |
| [`new`](mod/new.md) | `fn` | Constructs and initializes a new `VectorDb` instance with the provided configuration and language model client. It also sets up an HTTP client and internal synchronization primitives for embedding management. |
| [`point_id_falls_back_to_text_when_id_missing`](mod/point_id_falls_back_to_text_when_id_missing.md) | `fn` | Verifies that the `VectorDb::point_id_for_payload` function generates consistent UUIDs for identical payloads and distinct IDs for different namespace prefixes. It also confirms that the generated identifiers are valid UUID strings when the input payload lacks an explicit ID field, falling back to a text-based derivation. |
| [`point_id_for_payload`](mod/point_id_for_payload.md) | `fn` | Determines the unique identifier string for a Qdrant point by checking if a stable `id` exists in the provided JSON payload. If an empty or non-string `id` is found in the payload, it generates a default ID based on the input text. |
| [`point_id_uses_payload_id_when_present`](mod/point_id_uses_payload_id_when_present.md) | `fn` | Verifies that VectorDb generates consistent point IDs when a payload contains an ID field, regardless of text content differences. Ensures the generated ID is a valid UUID format. |
| [`qdrant_point_id`](mod/qdrant_point_id.md) | `fn` | Generates a deterministic Qdrant point ID from a string key using UUID version 5. This ensures idempotent upserts by mapping the same input keys to identical IDs. |
| [`render_context_snippets`](mod/render_context_snippets.md) | `fn` | Formats a list of vector search results into a human-readable string containing relevant past context. It truncates long text snippets and includes metadata such as session ID, role, and similarity score for each hit. |
| [`search`](mod/search.md) | `fn` | Performs a semantic vector search against the Qdrant collection using the provided query string. It returns a list of `MemoryHit` objects containing matching text snippets and metadata, or an empty list if embedding is disabled or no matches are found. |
| [`search_generic`](mod/search_generic.md) | `fn` | Performs a vector similarity search against the configured Qdrant collection using an LLM-generated embedding for the provided query. Returns up to `limit` matching items filtered by optional JSON criteria, or an empty list if the search is disabled or the query is empty. |
| [`upsert_payload`](mod/upsert_payload.md) | `fn` | Asynchronously inserts or updates a vector point in the Qdrant database by generating embeddings for the provided text and attaching the given JSON payload. The operation skips execution if the feature is disabled, the text is too short, or empty. |
| [`upsert_text`](mod/upsert_text.md) | `fn` | Asynchronously indexes a chat message into the vector database (Qdrant) after generating its embedding, provided configuration constraints are met. If the feature is disabled or the text is too short/empty, the function returns immediately without error. |
| [`GenericHit`](mod/GenericHit.md) | `struct` | Represents a vector database search result containing similarity score, matched text content, and optional metadata. |
| [`MemoryHit`](mod/MemoryHit.md) | `struct` | Represents a single result returned from a vector database search operation. Includes relevance metrics and optional context metadata for filtering or attribution. |
| [`Payload`](mod/Payload.md) | `struct` | Represents a payload structure containing optional metadata for vector database entries, including message content, user role, and session context. All fields default to `None` if not provided. |
| [`SearchResponse`](mod/SearchResponse.md) | `struct` | Represents the response payload returned from a vector search operation. It encapsulates the list of matching results and handles missing fields gracefully via Serde defaults to prevent deserialization errors. |
| [`SearchResponseGeneric`](mod/SearchResponseGeneric.md) | `struct` | Represents a generic search response from the VectorDB containing an array of search results. The `result` field uses serde's default attribute to handle missing data gracefully during serialization/deserialization. |
| [`SearchResult`](mod/SearchResult.md) | `struct` | Encapsulates search results with an optional relevance score and associated payload data. Both fields default to `None` during deserialization if omitted due to serde attributes. |
| [`SearchResultGeneric`](mod/SearchResultGeneric.md) | `struct` | Represents a generic vector search result containing an optional similarity score and optional JSON-serializable metadata. |
| [`VectorDb`](mod/VectorDb.md) | `struct` | Represents the core database handler responsible for managing vector operations via an LLM client and HTTP interface. It maintains configuration, connection states, and thread-safe flags to track embedding model initialization status. |

## Dependencies
- `anyhow`
- `crate::config`
- `crate::llm`
- `serde`
- `std::sync`
- `super`
- `uuid`


## Entry Points
- **Initialization**: `new` constructs the `VectorDb` instance, setting up HTTP clients and synchronization primitives. - **Indexing**: `upsert_text` indexes chat messages, while `upsert_payload` handles general vector updates with JSON metadata. Both check feature flags and text length before proceeding. - **Search**: `search` performs semantic searches returning `MemoryHit` objects; `search_generic` offers a generic variant for filtered queries up to a specified limit. - **Utilities & Health**: `health_check` verifies Qdrant connectivity, while helper functions like `ensure_collection`, `embed_model_id`, and `qdrant_point_id` manage infrastructure state and ID generation. - **Testing**: The module includes specific verification functions (`point_id_falls_back_to_text_when_id_missing`, `point_id_uses_payload_id_when_present`) to validate ID consistency logic.
