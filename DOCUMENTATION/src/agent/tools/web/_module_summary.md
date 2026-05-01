# Module: `src/agent/tools/web`

## Purpose
This module implements two tool capabilities for the agent system: URL content fetching and web search querying. The `ReadUrlTool` retrieves page text using an HTTP client or r.jina.ai reader, applying caching and rate limiting defined in configuration. The `WebSearchTool` executes queries via a self-hosted SearXNG instance, returning results as concise lists containing titles, URLs, and snippets.

## Architecture
Core functionality relies on two marker structs: `ReadUrlTool` represents the URL fetching capability without state, while `WebSearchTool` serves as a type identifier for dispatch logic. Search operations utilize `SearxngResponse` to aggregate results, where each entry is a `SearxngResult` struct encapsulating metadata, source engines, and relevance scores. Input parameters are validated against JSON Schema objects returned by respective schema functions.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](read_url/description.md) | `fn` | Returns a static string describing the tool's purpose, specifically fetching readable text from URLs using r.jina.ai when enabled. |
| [`description`](web_search/description.md) | `fn` | Retrieves the text describing the tool's functionality, specifically noting it searches the web via a self-hosted SearXNG instance. It indicates that results are returned as a concise list containing titles, URLs, and snippets. |
| [`execute`](read_url/execute.md) | `fn` | Fetches the content of a specified URL using an HTTP client or Jina AI reader, applying caching and rate limiting controls defined in the configuration. Returns the page text truncated to a maximum character limit if necessary. |
| [`execute`](web_search/execute.md) | `fn` | Executes a web search query via SearXNG, handling rate limiting, client-side caching, and result formatting. |
| [`name`](read_url/name.md) | `fn` | Returns the string identifier for this tool instance, used to reference it within the agent system. |
| [`name`](web_search/name.md) | `fn` | Returns the identifier string for this tool, which is used to reference the `web_search` functionality. |
| [`schema`](read_url/schema.md) | `fn` | Returns a JSON Schema object defining the input parameters for the web URL reading tool. The schema specifies required fields and optional configuration options for fetching content. |
| [`schema`](web_search/schema.md) | `fn` | Returns a JSON Schema object describing the parameters accepted by the web search tool. The schema defines required fields and optional configuration overrides for SearXNG. |
| [`ReadUrlTool`](read_url/ReadUrlTool.md) | `struct` | An empty marker struct used to represent the `ReadUrl` tool within the agent's tool registry. It serves as a type identifier for the URL fetching functionality without holding any state itself. |
| [`SearxngResponse`](web_search/SearxngResponse.md) | `struct` | Represents the aggregate response from a Searxng web search query, containing a collection of individual search results. The `results` vector is initialized as empty by default if no data is present. |
| [`SearxngResult`](web_search/SearxngResult.md) | `struct` | Represents a structured result returned by the SearXNG search engine. It encapsulates the core metadata and content of a single search hit along with its source engines and optional relevance score. |
| [`WebSearchTool`](web_search/WebSearchTool.md) | `struct` | A placeholder marker type representing the web search tool capability within the agent's architecture. It contains no data fields, serving primarily as a type identifier for dispatch logic. |

## Dependencies
- None extracted.


## Entry Points
- **read_url.rs**: Exports the `ReadUrlTool` struct along with `description`, `execute`, `name`, and `schema` functions for URL fetching operations. - **web_search.rs**: Exports the `WebSearchTool` struct, `SearxngResponse` and `SearxngResult` structs, plus corresponding `description`, `execute`, `name`, and `schema` functions for search operations.
