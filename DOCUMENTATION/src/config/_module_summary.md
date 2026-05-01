# Module: `src/config`

## Purpose
The `src/config` module establishes baseline configuration parameters for the application, including message retention limits, token lengths, safety margins, and operational constraints like KV cache offloading and logging levels. It also provides validation logic specifically for `SelfMod` candidate counts and algorithm identifiers to ensure parameter integrity before execution.

## Architecture
The module is structured around two primary source files: `defaults.rs`, which defines the constant configuration values via dedicated functions (e.g., `default_context_length`, `default_log_level`), and `selfmod_moa.rs`, which contains domain-specific validation logic for `SelfMod`. The module relies on the parent scope (`super`) to access shared types or context, exporting a cohesive set of initialization routines and constraint checks without external dependencies beyond the local codebase.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`default_context_keep_last_messages`](defaults/default_context_keep_last_messages.md) | `fn` | Returns the default maximum number of messages to retain in a context. This value is used when initializing configuration defaults for message history size. |
| [`default_context_length`](defaults/default_context_length.md) | `fn` | Returns the default maximum context length for model interactions, set to 4096 tokens. This function is used to initialize configuration parameters when no specific value is provided by the user. |
| [`default_context_safety_margin`](defaults/default_context_safety_margin.md) | `fn` | Provides the default safety margin size for context initialization operations. |
| [`default_context_summarize`](defaults/default_context_summarize.md) | `fn` | Indicates whether context summarization is enabled by default in the configuration settings. |
| [`default_embed_context_length`](defaults/default_embed_context_length.md) | `fn` | Returns the configured default length for embedded contexts when no specific value is set during initialization. |
| [`default_keep_recent_tokens`](defaults/default_keep_recent_tokens.md) | `fn` | Returns the default configuration value for keeping recent tokens, which is set to 0. This indicates that by default, no recent tokens are retained unless explicitly configured otherwise. |
| [`default_kv_cache_offload`](defaults/default_kv_cache_offload.md) | `fn` | Provides the default configuration value for enabling KV cache offloading. Returns `true` to enable the feature by default. |
| [`default_log_level`](defaults/default_log_level.md) | `fn` | Returns the default logging severity level for the application configuration. This function ensures a consistent baseline log output of "info" when no explicit level is set by the user. |
| [`default_max_steps`](defaults/default_max_steps.md) | `fn` | Returns the configured default value for the maximum number of steps allowed in operations. |
| [`default_min_upsert_length`](defaults/default_min_upsert_length.md) | `fn` | Returns the default minimum length threshold used for upsert operations. |
| [`validate`](selfmod_moa/validate.md) | `fn` | Validates the configuration parameters for `SelfMod` to ensure they fall within acceptable ranges and formats. It checks candidate counts, temperature steps, and selection algorithm identifiers, returning an error if any constraint is violated. |

## Dependencies
- `super`


## Entry Points
- `default_context_keep_last_messages`: Initializes message history size defaults. - `default_context_length`: Sets default model interaction capacity (4096 tokens). - `default_context_safety_margin`: Defines safety margins for context ops. - `default_context_summarize`: Toggles default context summarization. - `default_embed_context_length`: Configures embedded context lengths. - `default_keep_recent_tokens`: Sets retention policy for recent tokens (0 by default). - `default_kv_cache_offload`: Enables KV cache offloading (`true` by default). - `default_log_level`: Establishes baseline logging severity ("info"). - `default_max_steps`: Defines max operation steps. - `default_min_upsert_length`: Sets upsert length thresholds. - `validate`: Validates `SelfMod` parameters (candidates, temperature, algorithms) against constraints.
