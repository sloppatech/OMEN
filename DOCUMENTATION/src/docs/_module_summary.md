# Module: `src/docs`

## Purpose
The `src/docs` module provides asynchronous ingestion and search capabilities for Rust documentation artifacts. It supports parsing multiple text formats (HTML, Markdown), normalizing content for chunking, and persisting data into SQLite databases with optional full-text search (FTS5) indexing. The module distinguishes between global and project-specific scopes via configuration enums (`DocScope`, `IngestScope`) and corpus types (`IngestCorpus`), enabling targeted ingestion of general documentation or specific summaries (`_module_summary.md`, `_crate_summary.md`).

## Architecture
The architecture centers on an SQLite-backed storage layer managed by connection helpers (`open_global_db`, `open_project_db`, `ensure_schema`). Data flows through a pipeline: file discovery via `should_ingest_path` filters, content parsing using format-specific logic (`select_format`, `html_to_text`, `markdown_or_text_to_text`), and normalization (`normalize_text`, `chunk_chars`) before storage. The `ingest_directory` function orchestrates this process asynchronously, optionally embedding chunks into a vector database. Search functionality (`search`) dynamically detects FTS availability (via `has_fts`) to optimize query performance. Configuration is managed through the `IngestDirectoryOptions` struct and scope enums (`DocScope`, `IngestScope`, `IngestCorpus`, `IngestFormat`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`DocScope`](mod/DocScope.md) | `enum` | Defines the scope of documentation visibility. Distinguishes between globally accessible artifacts and those restricted to a specific project context. |
| [`IngestCorpus`](ingest_directory/IngestCorpus.md) | `enum` | Defines the available corpus options for selecting which source data to ingest into the directory. |
| [`IngestFormat`](ingest_directory/IngestFormat.md) | `enum` | Represents the supported file formats for ingest operations. It determines how source content is parsed and processed based on its structure or extension. |
| [`IngestScope`](ingest_directory/IngestScope.md) | `enum` | Defines the scope level for data ingestion operations. Determines whether ingest actions apply globally across all projects or only to a specific project context. |
| [`as_label`](ingest_directory/as_label.md) | `fn` | Returns a static string identifier corresponding to the current enum variant. |
| [`chunk_chars`](ingest_directory/chunk_chars.md) | `fn` | Splits the input text into a vector of strings, where each string contains at most `chunk_chars` characters. The function automatically filters out any resulting chunks that consist solely of whitespace. |
| [`chunking_is_deterministic`](ingest_directory/chunking_is_deterministic.md) | `fn` | This function splits a string into fixed-size chunks of characters. The `chunking_is_deterministic` unit test verifies that splitting "abcdefghijklmnopqrstuvwxyz" with a chunk size of 10 consistently produces exactly three specific segments in order. |
| [`decode_basic_html_entities`](ingest_directory/decode_basic_html_entities.md) | `fn` | Decodes common HTML entities found in titles by converting them to their corresponding characters. This minimal implementation avoids the dependency of an external HTML-entities crate. |
| [`default_krate`](ingest_directory/default_krate.md) | `fn` | Returns the static string identifier for the current crate variant, or `None` if the variant is `Default`. This function is used to distinguish between module summary configurations. |
| [`default_should_ingest_ext`](ingest_directory/default_should_ingest_ext.md) | `fn` | Determines whether a file extension is recognized as valid for ingestion by checking against a standard set of text-based formats. It safely handles invalid or non-UTF-8 strings by returning false. |
| [`docs_search_can_filter_by_crate`](mod/docs_search_can_filter_by_crate.md) | `fn` | This unit test verifies that the `search` function correctly filters documentation results by a specific crate name. It inserts two distinct documentation items and confirms that querying with a filter returns only the item associated with the specified crate. |
| [`ensure_schema`](mod/ensure_schema.md) | `fn` | Initializes or updates the database schema required for storing documentation items and enabling search capabilities. It creates the main table, handles migrations for older databases, and sets up an optional FTS5 virtual table. |
| [`extract_html_title`](ingest_directory/extract_html_title.md) | `fn` | Extracts the title text from an HTML string by matching the `<title>` tag and decoding any basic HTML entities found within it. Returns `None` if no title is found or if the extracted content is empty after trimming. |
| [`from_str`](ingest_directory/from_str.md) | `fn` | Parses a string to determine the scope of an operation. It matches the lowercase input against "project"; any other value defaults to global. |
| [`from_str`](ingest_directory/from_str_2.md) | `fn` | Parses a string slice to determine the document format based on its file extension. It performs a case-insensitive comparison against known extensions like "html", "markdown", and "text". |
| [`from_str`](ingest_directory/from_str_3.md) | `fn` | Parses a string input to determine the appropriate `IngestMode` variant by converting it to lowercase and matching against known aliases. Returns `ModuleSummaries` for recognized keywords or `Default` otherwise. |
| [`has_fts`](mod/has_fts.md) | `fn` | Checks whether the full-text search table `docs_fts` exists within the SQLite database associated with the given connection. Returns `true` if the table is present, or `false` otherwise. |
| [`html_to_text`](ingest_directory/html_to_text.md) | `fn` | Converts an HTML string into plain text, preferring a dedicated converter for accuracy and normalizing the result for chunking. |
| [`html_to_text_strips_tags_and_keeps_content`](ingest_directory/html_to_text_strips_tags_and_keeps_content.md) | `fn` | Verifies that the `html_to_text` function correctly extracts text content by preserving visible elements like titles and paragraphs while stripping out scripts, styles, and HTML markup. |
| [`ingest_directory`](ingest_directory/ingest_directory.md) | `fn` | Asynchronously ingests documentation files from a specified directory or file, processes them into chunks, and upserts them into the configured storage backend. It optionally embeds these chunks into a vector database if enabled by configuration and available. |
| [`is_module_summary_path`](ingest_directory/is_module_summary_path.md) | `fn` | Checks if the file name of a given `Path` corresponds to a module or crate summary documentation file. It returns true only for files named `_module_summary.md` or `_crate_summary.md`. |
| [`list_ingested`](mod/list_ingested.md) | `fn` | Executes a schema check and queries the `docs_items` table to retrieve a summary of ingested crates. It returns a vector containing tuples with the crate name, item count, and the maximum Rust version found for each entry. |
| [`markdown_or_text_to_text`](ingest_directory/markdown_or_text_to_text.md) | `fn` | Converts the input string to a normalized text format, handling both Markdown and plain text inputs. This function serves as a wrapper around `normalize_text`. |
| [`module_summary_corpus_filters_to_summary_files`](ingest_directory/module_summary_corpus_filters_to_summary_files.md) | `fn` | This test function verifies that the `should_ingest_path` logic correctly filters paths based on an `IngestCorpus::ModuleSummaries` configuration. It ensures that documentation files under specific summary directories are ingested while unrelated files in the same scope are excluded. |
| [`normalize_text`](ingest_directory/normalize_text.md) | `fn` | Normalizes Windows-style line endings (`\r\n`) to Unix style (`\n`) and removes trailing spaces from each line. This ensures stable text chunking by standardizing formatting. |
| [`open_global_db`](mod/open_global_db.md) | `fn` | Opens a global SQLite database connection at the specified path and ensures the required schema is initialized before returning. This function handles both opening the file and validating its structure in a single operation. |
| [`open_project_db`](mod/open_project_db.md) | `fn` | Opens an SQLite database at the specified path and ensures its schema exists before returning the connection. |
| [`open_sqlite`](mod/open_sqlite.md) | `fn` | Opens an SQLite database file for read-write access, creating the file if it does not exist. It establishes a connection with full mutex support to ensure thread safety within the same process. |
| [`search`](mod/search.md) | `fn` | Searches the documentation database for items matching the provided query string. It automatically detects whether a full-text index exists and uses an optimized FTS query or a standard SQL `LIKE` query accordingly, returning up to 50 results with snippet previews. |
| [`select_format`](ingest_directory/select_format.md) | `fn` | Determines the appropriate `IngestFormat` for a given file path based on user options or automatic extension detection. If the format is explicitly set to something other than Auto in the options, that value is returned; otherwise, it infers the format from the file extension. |
| [`should_ingest_path`](ingest_directory/should_ingest_path.md) | `fn` | Determines whether a specific file path should be included in the ingestion process based on the configured corpus and format options. It delegates to `default_should_ingest_ext` for default corpora with auto-format detection or checks if the path matches module summary criteria otherwise. |
| [`stable_docs_payload_id`](ingest_directory/stable_docs_payload_id.md) | `fn` | Generates a unique identifier string for documentation chunks by combining the crate scope, name, relative path, and chunk index. This formatted ID ensures deterministic identification of specific content segments within a documentation set. |
| [`upsert_doc_item`](mod/upsert_doc_item.md) | `fn` | Inserts a new documentation item into the database or updates an existing one based on crate and path. It ensures the schema exists and performs a best-effort update to the full-text search table. |
| [`DocHit`](mod/DocHit.md) | `struct` | Represents a single search result containing documentation details for a specific item. It aggregates the namespace, full identifier path, and optional code signatures or snippets. |
| [`DocsIngestProgressMsg`](ingest_directory/DocsIngestProgressMsg.md) | `struct` | Represents progress information during document ingestion operations. Tracks the number of processed and total files along with the file currently being ingested. |
| [`IngestDirectoryOptions`](ingest_directory/IngestDirectoryOptions.md) | `struct` | Configuration structure for controlling how a directory is ingested into documentation. It defines the target root, scope, crate name, output format, and various constraints like file limits and byte size caps. |
| [`IngestReport`](ingest_directory/IngestReport.md) | `struct` | A struct representing the summary statistics of a document ingestion process, including file counts and embedding metrics. It tracks both successful operations and failure reasons to provide visibility into the health of the ingest pipeline. |

## Dependencies
- `anyhow`
- `crate::config`
- `ignore`
- `regex`
- `rusqlite`
- `std::path`
- `super`


## Entry Points
- **ingest_directory**: Asynchronously ingests documentation files from a directory or file path, processes chunks, and upserts them into storage. - **search**: Queries the documentation database for items matching a query string, utilizing FTS5 if available or falling back to SQL `LIKE`. - **list_ingested**: Retrieves a summary of ingested crates including item counts and maximum Rust versions. - **open_global_db** / **open_project_db**: Initialize connections to global or project-specific SQLite databases with schema validation. - **ensure_schema**: Initializes database tables (`docs_items`, optional `docs_fts`) and handles migrations.
