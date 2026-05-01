<!-- User/operator guide. For architecture and design decisions see root README.md and adr/. -->

# OMEN - Terminal AI Agent Interface

A powerful terminal-based interface for interacting with local LLM models via LM Studio, featuring secure command execution and a rich TUI experience.

## Features

- **Rich Terminal UI**: Built with `ratatui` for an immersive terminal experience
- **LM Studio Integration**: Connect to your local LM Studio server for AI interactions
- **Secure Command Execution**: Execute shell commands with configurable security restrictions
- **Session Management**: Maintain conversation sessions with the AI agent
- **Configurable Interface**: Customize what panels are displayed (tree, artifacts, terminal, debug)
- **Multiple Model Support**: Switch between available LLM models dynamically

## Prerequisites

- Rust (latest stable)
- LM Studio running locally or accessible via network
- Terminal emulator with UTF-8 support

## Installation

```bash
cargo build --release
```

The binary will be located at `target/release/omen`.

## Configuration

OMEN reads configuration from:

- `$XDG_CONFIG_HOME/omen/omen.yaml` (if `XDG_CONFIG_HOME` is set), otherwise
- `~/.config/omen/omen.yaml`

On first run, OMEN creates the directory and seeds a default config.

Example `omen.yaml`:

```yaml
llm:
  model: mistralai/devstral-small-2-2512
  host: localhost # may also be a full URL like "https://api.lambda.ai"
  port: 1234      # ignored when host contains ://
  api_key: ""     # optional; adds Authorization: Bearer <api_key>
  temperature: 0.7
  reasoning_mode: false

storage:
  backend: sqlite # or postgres
  sqlite:
    path: omen.db # stored under ~/.config/omen by default
  postgres:
    url: postgres://USER:PASS@hostname.example.com:5432/omen
    schema: omen
    connect_timeout_ms: 1500

security:
  allowed_commands:
    - ls
    - cargo build
    - cargo test
    - python3
  require_confirmation: true
  restrict_to_cwd: true

ui:
  show_tree: true
  show_artifacts: true
  show_terminal: false
  show_debug: true
  show_host: false
  
vectordb:
  enabled: true
  qdrant_url: http://localhost:6333
  collection: omen_memory
  embedding_model: nomic-embed-text-v1.5
  embedding_context_length: 2048
  top_k: 6
  query_timeout_ms: 450

docs:
  embed_to_vectordb: true
  vectordb_collection: omen_docs
  vectordb_top_k: 8
  chunk_chars: 1200
  min_embed_length: 200

memory:
  enabled: true
  embed_to_vectordb: true
  vectordb_collection: omen_memory_items
  vectordb_top_k: 8
  max_context_items: 4

context_pipeline:
  enabled: false
  auto_build: true
  output_dir: ./SCP
  max_files: 12
  representation: code
```

### Configuration Options

#### LLM Settings
| Option | Description | Default |
|--------|-------------|----------|
| `model` | The model identifier to use | - |
| `host` | LM Studio server host | localhost |
| `port` | LM Studio server port | 1234 |
| `temperature` | Generation temperature (0-1) | 0.7 |
| `reasoning_mode` | Enable reasoning mode | false |
| `context_length` | Model context window size (tokens) | 4096 |
| `context_safety_margin` | Tokens reserved to avoid truncation | 512 |
| `context_keep_last_messages` | Minimum recent messages to preserve during context trim | 16 |
| `context_summarize` | Summarize older messages when context is full | true |
| `kv_cache_offload` | Offload KV cache to reduce VRAM usage | true |
| `aux_hosts` | Additional LLM hosts for multi-GPU / remote setups (list of `{host, port, model, label?}`) | [] |

#### Security Settings
| Option | Description | Default |
|--------|-------------|----------|
| `allowed_commands` | List of allowed shell commands | [] |
| `require_confirmation` | Require confirmation before command execution | true |
| `restrict_to_cwd` | Restrict commands to current working directory | true |
| `max_steps` | Maximum agent steps per turn before halting | 50 |

#### UI Settings
| Option | Description | Default |
|--------|-------------|----------|
| `show_tree` | Show file tree panel | false |
| `show_artifacts` | Show artifact output | false |
| `show_terminal` | Show integrated terminal | false |
| `show_debug` | Show debug information | true |
| `show_host` | Display host information | false |
| `theme` | Color theme name (see `themes/` directory) | CorporateAmber |
| `log_level` | Log verbosity: `error`, `warn`, `info`, `debug`, `trace` | info |

#### Vector DB Settings
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Enable Qdrant-backed semantic memory | false |
| `qdrant_url` | Qdrant base URL | http://localhost:6333 |
| `collection` | Qdrant collection for chat context | omen_memory |
| `embedding_model` | LM Studio embeddings model ID | nomic-embed-text-v1.5 |
| `embedding_context_length` | Context length used when loading the embedding model | 2048 |
| `top_k` | Vector hits to retrieve | 6 |
| `query_timeout_ms` | Search timeout (ms) | 450 |
| `min_upsert_length` | Minimum text length to embed (shorter items skipped) | 20 |

#### Docs Settings
| Option | Description | Default |
|--------|-------------|----------|
| `embed_to_vectordb` | Allow docs ingestion to embed docs into Qdrant | false |
| `vectordb_collection` | Qdrant collection for docs chunks | omen_docs |
| `vectordb_top_k` | Default max results for semantic docs search | 8 |
| `chunk_chars` | Chunk size for docs ingestion (characters) | 1200 |
| `min_embed_length` | Minimum chunk length to embed | 200 |

#### Memory Settings
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Enable structured memory store | true |
| `embed_to_vectordb` | Allow memory items to embed into Qdrant | false |
| `vectordb_collection` | Qdrant collection for memory items | omen_memory_items |
| `vectordb_top_k` | Default max results for semantic memory search | 8 |
| `max_context_items` | Max memory items injected into chat context | 4 |

#### Web Settings
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Enable web search via SearXNG | false |
| `searxng_url` | SearXNG instance base URL | - |
| `timeout_ms` | Search request timeout (ms) | 9000 |
| `min_interval_ms` | Minimum delay between searches (ms) | 1200 |
| `cache_ttl_ms` | How long to cache search results (ms) | 60000 |
| `max_results` | Maximum search results to return | 8 |
| `language` | Restrict results to a language code (e.g. `en`) | null |
| `use_jina_reader` | Use Jina Reader for cleaner URL content extraction | true |

#### Context Pipeline Settings (Phase 4)
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Enable SCP-based structured context injection | false |
| `auto_build` | Automatically build and inject SCP per user turn | true |
| `max_files` | Maximum files to include in an SCP bundle | 12 |
| `representation` | Code representation: `code`, `ast_nit`, or `hybrid` | code |
| `output_dir` | Directory to persist SCP artifacts | ./SCP |
| `inject_explain` | Prepend a "why included" plan summary before the SCP payload | true |
| `include_repo_map` | Include repo map supplement in the SCP | true |
| `repo_map_mode` | Repo map mode: `lite` (fast) or `focus` (detailed; Postgres only) | lite |
| `include_memory_semantic` | Include semantic memory hits supplement (requires vectordb + memory embedding) | false |
| `include_docs_semantic` | Include semantic docs hits supplement (requires vectordb + docs embedding) | false |
| `semantic_max_results` | Max results for semantic supplements | 6 |
| `supplement_max_chars` | Hard cap (chars) per supplement block | 12000 |
| `max_total_tokens_est` | Estimated max total tokens for SCP file bodies (used for auto-tuning) | 8000 |
| `max_file_chars` | Hard cap chars per file in `scp_build` | 20000 |
| `auto_tune_max_file_chars` | Auto-compute per-file max chars from `max_total_tokens_est` and file count | true |
| `use_line_ranges` | Pass per-file `file_ranges` to `scp_build` (use spans vs whole-file truncation) | true |
| `range_context_lines` | When using line ranges, include ±N context lines | 2 |
| `range_merge_gap_lines` | Merge adjacent ranges if gap ≤ N lines | 3 |
| `max_ranges_per_file` | Cap ranges per file after normalization | 12 |
| `include_file_header_lines` | Always include first N lines as a header range when using ranges | 40 |
| `include_impact_analysis` | Include impact analysis supplement and expand file plan via `impact_expand` for edit/patch tasks | true |
| `impact_max_depth` | Impact analysis BFS depth | 2 |
| `impact_max_nodes` | Impact analysis node cap | 160 |
| `include_codebase_bm25` | Use Postgres BM25 chunk search to add file candidates | true |
| `bm25_max_results` | Max BM25 results to consider | 10 |

#### Research Settings
| Option | Description | Default |
|--------|-------------|----------|
| `max_sub_queries` | Maximum sub-queries generated per deep research task | 4 |
| `max_sources` | Maximum unique URLs read and summarized | 8 |
| `max_source_chars` | Maximum characters read from each source | 4000 |

#### Plugins Settings
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Load plugin tools from `~/.config/omen/plugins/*.yaml` | true |

#### Snippets Settings
| Option | Description | Default |
|--------|-------------|----------|
| `enabled` | Enable snippet expansion (`/name` in input expands to snippet text) | true |

#### MCP Settings
Configure Model Context Protocol servers. Each entry in the `servers` list supports:

| Option | Description | Default |
|--------|-------------|----------|
| `name` | Server identifier (required) | - |
| `command` | Executable to launch (stdio transport) | - |
| `args` | Arguments to pass to the command | [] |
| `transport` | `stdio` or `sse` | stdio |
| `url` | Base URL for SSE transport | null |
| `host_header` | Override `Host` header for SSE (useful behind proxies) | null |
| `enabled` | Enable this server | false |

Example:
```yaml
mcp:
  servers:
    - name: my-server
      command: /usr/local/bin/my-mcp-server
      args: ["--port", "8080"]
      transport: stdio
      enabled: true
```

## Usage

```bash
./omen
```

### Ingest external documentation (FPC/Lazarus HTML)

OMEN can ingest a folder of extracted `.html`/`.htm` docs into the docs DB and optionally embed them into Qdrant
for semantic retrieval.

CLI (runs without starting the TUI):

```bash
omen docs ingest-directory --root /path/to/lazarus-html --crate lazarus --format html --embed
```

TUI:
- `ESC` → `Docs` → `Ingest/Embed HTML Docs…`

### Keyboard Controls

- `ESC`: Open/close top menu
- `CTRL+K` then `L`: Load previous session
- `CTRL+K` then `C`: Clear chat
- `CTRL+Left/Right` (or `CTRL+Up/Down`): Switch panes
- `F1`: Help / shortcuts popup

## Architecture

OMEN is organized into several core modules:

- **`app`**: Application state management and event handling
- **`ui`**: Terminal UI rendering with ratatui
- **`agent`**: AI agent logic, sessions, and LLM communication
- **`config`**: Configuration loading and validation
- **`llm`**: LM Studio client implementation for model interactions
- **`storage`**: SQLite-backed session/message persistence
- **`vectordb`**: Qdrant memory + embeddings via LM Studio

## Dependencies

- `ratatui`: Terminal UI framework
- `crossterm`: Cross-platform terminal library
- `tokio`: Async runtime
- `reqwest`: HTTP client for LM Studio API
- `serde`: Serialization/deserialization with YAML and JSON support
- And many more...

## Security Notes

⚠️ **Important**: Command execution can be dangerous. Always review the `allowed_commands` list carefully before enabling command execution.

The security features help protect your system:
- Commands require confirmation by default
- Allowed commands are explicitly whitelisted
- Optional working directory restrictions prevent unintended file access

## Development

```bash
# Run tests
cargo test

# Build for development
cargo build

# Lint and format
cargo clippy -- -D warnings
cargo fmt
```

## DietPi Postgres (Multi-User) Notes

Recommended isolation model: create a distinct Postgres role per OMEN user and give each role its own schema in a shared `omen` database. Then set `storage.backend: postgres`, `storage.postgres.url`, and `storage.postgres.schema` accordingly.
