# Module: `src/llm`

## Purpose
This module implements an OpenAI-compatible client (`OpenAiCompatClient`) for interacting with local LM Studio servers. It provides asynchronous interfaces for chat completions, streaming responses, embeddings, and model management operations such as loading and unloading instances. Concurrency is regulated via internal semaphores to enforce rate limiting, while error handling standardizes failures into `DomainError` variants (`Retryable`, `Fatal`) for consistent application domain integration.

## Architecture
Implementation resides entirely in `src/llm/openai_compat.rs`. The `OpenAiCompatClient` struct encapsulates the HTTP client, configuration state protected by mutexes (e.g., accessed via `get_config`, `set_host_port`), and a concurrency semaphore controlled through `acquire_gate`. Communication relies on serialized JSON payloads (`serde`, `serde_json`) for requests like `Message` and `ApiFunction`. The architecture distinguishes between gated operations (e.g., `chat_complete_with_gate`, `load_model`) that acquire permits via `tokio::sync` primitives, and non-gated variants. Status checks for model management support utilize specific status code detection (`is_model_management_unsupported_status`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`acquire_gate`](openai_compat/acquire_gate.md) | `fn` | Acquires a permit from the internal semaphore, returning an `OwnedSemaphorePermit` that must be dropped to release the gate. Panics if the semaphore has been closed and no permits are available. |
| [`base_url`](openai_compat/base_url.md) | `fn` | Constructs a valid base URL by normalizing the configured host and port, automatically adding the HTTP scheme where required or preserving it if already present. |
| [`chat_complete`](openai_compat/chat_complete.md) | `fn` | Initiates an asynchronous AI chat completion request using the provided message history and optional function call tools. This method acts as a public wrapper that internally invokes `chat_complete_with_gate` with gating enabled. |
| [`chat_complete`](openai_compat/chat_complete_2.md) | `fn` | Initiates an asynchronous LLM completion request using the provided conversation history and optional function calling tools. It wraps internal errors into a `DomainError::Retryable` variant for consistent error handling within the application domain. |
| [`chat_complete_no_gate`](openai_compat/chat_complete_no_gate.md) | `fn` | Performs a chat completion request to the LMStudio LLM without applying any content safety filtering or gating mechanisms. This function serves as a wrapper that delegates to `chat_complete_with_gate` with the gate flag explicitly disabled. |
| [`chat_complete_stream`](openai_compat/chat_complete_stream.md) | `fn` | Consumes a streaming LLM response from LM Studio, parses Server-Sent Events (SSE), and forwards content chunks or tool call updates to the application via an async channel. It handles surrogate pair sanitization and aggregates incremental function arguments until the completion of a tool call sequence or final message. |
| [`chat_complete_with_gate`](openai_compat/chat_complete_with_gate.md) | `fn` | Sends a non-streaming chat completion request to LM Studio while optionally acquiring a concurrency gate. It handles URL construction, configuration retrieval, and error reporting for failed HTTP responses. |
| [`chat_complete_with_sampling`](openai_compat/chat_complete_with_sampling.md) | `fn` | Asynchronously performs a chat completion task with sampling enabled and an optional temperature parameter. It delegates the core logic to `chat_complete_with_gate` while converting fatal errors into `DomainError`. |
| [`chat_stream`](openai_compat/chat_stream.md) | `fn` | Initiates an asynchronous streaming chat request to the LM Studio API endpoint and returns the raw HTTP response. It handles configuration retrieval (model, temperature) and validates that the server response indicates success before returning. |
| [`chat_stream_locked`](openai_compat/chat_stream_locked.md) | `fn` | Acquires a semaphore permit and initiates an asynchronous streaming chat session using the provided messages and tools. It returns the resulting HTTP response along with the acquired permit to ensure exclusive access during the stream lifecycle. |
| [`embeddings`](openai_compat/embeddings.md) | `fn` | Sends a text string to the configured LM Studio endpoint to generate vector embeddings for the specified model. The function handles HTTP communication and returns the embedding vector of the first item in the response. |
| [`embeddings`](openai_compat/embeddings_2.md) | `fn` | Generates a vector embedding for the provided text input using the specified LLM model. This wrapper handles error conversion by mapping internal errors to fatal domain errors. |
| [`get_config`](openai_compat/get_config.md) | `fn` | Returns a mutable lock guard to the internal `LlmConfig` instance, allowing safe concurrent access. This method locks the configuration mutex and returns a handle that must be dropped to release the lock. |
| [`get_model`](openai_compat/get_model.md) | `fn` | Retrieves the currently configured model identifier from the internal configuration lock. |
| [`host_has_explicit_port`](openai_compat/host_has_explicit_port.md) | `fn` | Determines whether a network address string explicitly contains a port number, validating both standard and bracketed IPv6 formats. |
| [`is_model_management_unsupported_status`](openai_compat/is_model_management_unsupported_status.md) | `fn` | Determines whether a given HTTP status code indicates that model management operations are unsupported by the server. It specifically checks for 404 Not Found or 405 Method Not Allowed responses. |
| [`list_model_inventory`](openai_compat/list_model_inventory.md) | `fn` | Retrieves the inventory of available models from the LM Studio client and transforms them into a simplified list of `LlmModelInfo` objects containing only the model ID and instance count. |
| [`list_models`](openai_compat/list_models.md) | `fn` | Retrieves a list of model identifiers from the LM Studio server by fetching full model metadata and extracting unique IDs. |
| [`list_models`](openai_compat/list_models_2.md) | `fn` | Asynchronously retrieves a list of available language models from the LM Studio server. Converts any retrieval errors into fatal `DomainError` instances, ensuring the caller handles failures consistently. |
| [`list_models_full`](openai_compat/list_models_full.md) | `fn` | Asynchronously retrieves a comprehensive list of available models by querying the LM Studio API. It attempts both `/api/v1/models` and `/v1/models` endpoints, prioritizing the first successful response or returning an error if both fail. |
| [`load_model`](openai_compat/load_model.md) | `fn` | Initiates an asynchronous request to the LM Studio API to load a specified language model. It enforces concurrency limits via a gate, sends the model ID and context length in the request body, and returns an error if the server response is not successful. |
| [`load_model`](openai_compat/load_model_2.md) | `fn` | Loads an LLM model specified by `model_id`, optionally configuring the maximum context length. If a context length is provided, it delegates to the specific overload; otherwise, it loads the default configuration. |
| [`load_model_with_context`](openai_compat/load_model_with_context.md) | `fn` | Asynchronously initiates the loading of a specified LLM model with a defined context length via the LM Studio API. This function manages concurrency by acquiring an internal gate permit before sending the request and returns an error if the remote server responds with a non-success status code. |
| [`mark_model_management_unsupported`](openai_compat/mark_model_management_unsupported.md) | `fn` | Marks model management as unsupported by setting an internal atomic flag with relaxed ordering, indicating that related features should not be used. |
| [`new`](openai_compat/new.md) | `fn` | Creates a new instance of the `LmStudio` client with an initialized configuration, HTTP client, and concurrency semaphore. |
| [`sampling_temperature`](openai_compat/sampling_temperature.md) | `fn` | Retrieves the current temperature setting used for LLM generation sampling. |
| [`set_context_summarize`](openai_compat/set_context_summarize.md) | `fn` | Enables or disables context summarization within the LLM configuration state. |
| [`set_host_port`](openai_compat/set_host_port.md) | `fn` | Updates the configuration's connection parameters by setting the target host and port. This method acquires a lock on the internal configuration before modifying the values. |
| [`set_model`](openai_compat/set_model.md) | `fn` | Sets the currently loaded LLM model name within the LMStudio configuration. This method acquires an internal lock before updating the `model` field in the config struct. |
| [`set_provider`](openai_compat/set_provider.md) | `fn` | Updates the configuration with a new LLM provider and resets the `model_management_supported` runtime flag to reflect whether the new provider supports model management. |
| [`set_reasoning_mode`](openai_compat/set_reasoning_mode.md) | `fn` | Sets whether reasoning mode is active in the configuration by updating the locked state safely. |
| [`set_sampling_temperature`](openai_compat/set_sampling_temperature.md) | `fn` | Sets the sampling temperature parameter for LLM text generation, which controls the randomness of model outputs. Higher values produce more diverse responses while lower values yield more deterministic results. |
| [`set_temperature`](openai_compat/set_temperature.md) | `fn` | Sets the sampling temperature parameter for the LLM configuration stored within this instance. This value influences the randomness of generated text output. |
| [`supports_model_management`](openai_compat/supports_model_management.md) | `fn` | Checks if the LM Studio client instance has model management capabilities enabled via its internal atomic flag. |
| [`unload_instance`](openai_compat/unload_instance.md) | `fn` | Sends a request to the LM Studio API to unload a specific model instance. Returns an error if the server responds with a non-success status code. |
| [`unload_model`](openai_compat/unload_model.md) | `fn` | Unloads a specified LLM model from LM Studio by resolving its ID to loaded instances and terminating them. If no active instances are found, it falls back to sending a legacy API request assuming the server supports direct model unloading. |
| [`unload_model`](openai_compat/unload_model_2.md) | `fn` | Asynchronously unloads a specific LLM model identified by the provided ID. It wraps the underlying operation errors into a `DomainError::Fatal` type for consistent error handling. |
| [`ApiFunction`](openai_compat/ApiFunction.md) | `struct` | Represents a function definition in the LLM Studio API. It encapsulates the function's identifier and its JSON schema description for tool calling. |
| [`ApiToolCall`](openai_compat/ApiToolCall.md) | `struct` | Represents a tool invocation request within the LLM API communication protocol. Used to define specific functions requested by the language model for execution. |
| [`Message`](openai_compat/Message.md) | `struct` | Represents a single message in an LLM conversation, including the speaker's role and content. It supports optional fields for naming the sender and handling structured tool interactions. |
| [`OpenAiCompatClient`](openai_compat/OpenAiCompatClient.md) | `struct` | LM Studio client for communicating with local LLM servers. Provides thread-safe access to configuration and HTTP requests with rate limiting through semaphore gating. |

## Dependencies
- `anyhow`
- `async_trait`
- `crate::app_core`
- `crate::config`
- `futures`
- `serde`
- `serde_json`
- `std::sync`
- `tokio::sync`
- `types`


## Entry Points
- **Client Initialization:** `new` constructs the client with configuration and semaphore; `OpenAiCompatClient` represents the primary struct. - **Chat Completions:** `chat_complete`, `chat_complete_no_gate`, `chat_complete_with_sampling`, `chat_stream`, `chat_stream_locked`. - **Embeddings:** `embeddings` generates vector embeddings for configured models. - **Model Management:** `list_models`, `list_model_inventory`, `load_model`, `unload_instance`, `supports_model_management`. - **Configuration Access:** `get_config`, `set_host_port`, `set_model`, `set_provider`, `sampling_temperature`. - **Data Structures:** `Message` for conversation history, `ApiFunction` for tool definitions.
