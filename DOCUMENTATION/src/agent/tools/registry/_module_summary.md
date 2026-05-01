# Module: `src/agent/tools/registry`

## Purpose
This module manages the registry of available tools for the agent system, aggregating built-in operation tools with optional plugin scripts and Model Context Protocol (MCP) catalogs. It handles tool discovery, description generation, version tracking, and secure execution including thread-safe usage tracking via mutex-protected state.

## Architecture
The core logic resides in the `ToolRegistry` struct, which stores tool instances, cached descriptions for system prompts, and a read tracker protected by internal synchronization primitives. Functionality is modularized across source files: `construction.rs` handles initialization, `dispatch.rs` manages execution and security policies, `mcp.rs` interfaces with Model Context Protocol, and `schemas.rs` provides JSON schema retrieval. The module depends on `crate::agent` for system context, along with standard library components for synchronization (`std::sync`), timing (`std::time`), and path handling (`std::path`).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`build_tools`](construction/build_tools.md) | `fn` | Constructs and returns the complete registry of available tools for the agent system. It aggregates built-in operation tools (file, search, git) with optional plugin scripts loaded from a directory. |
| [`cached_descriptions`](construction/cached_descriptions.md) | `fn` | Generates a formatted string containing the human-readable descriptions and JSON schemas of all provided tools. This function is typically used to construct system prompts or documentation for tool registries. |
| [`call`](dispatch/call.md) | `fn` | Executes a tool identified by name within the provided registry. It first searches statically registered tools, then falls back to dynamically registered MCP tools, returning the result and execution duration. If no matching tool is found, it returns an "Unknown tool" error message. |
| [`call`](mod/call.md) | `fn` | Executes a tool call asynchronously by delegating to the `dispatch` module, enforcing configured security policies. It returns the execution result and the total duration taken. |
| [`current_mcp_version`](mod/current_mcp_version.md) | `fn` | Returns the current version number of the managed MCP (Model Context Protocol) instance associated with the agent. This function acts as a wrapper that delegates to the underlying `mcp::current_version` implementation. |
| [`current_version`](mcp/current_version.md) | `fn` | Retrieves the current version index from the specified MCP tool catalog. |
| [`descriptions`](mcp/descriptions.md) | `fn` | Retrieves a textual representation of tool descriptions contained within the provided MCP tool catalog. |
| [`get_schemas`](mod/get_schemas.md) | `fn` | Retrieves the list of available schemas by delegating to the `schemas` module. It returns these schemas as a vector of JSON values for use by tools in the registry. |
| [`get_schemas`](schemas/get_schemas.md) | `fn` | Constructs and returns a vector of JSON objects representing the function schemas for all available tools, including both native registry tools and MCP (Model Context Protocol) snapshot tools. Each schema object follows the standard "type": "function" format with metadata on name, description, and parameters. |
| [`mcp_descriptions`](mod/mcp_descriptions.md) | `fn` | Returns a concatenated string of descriptions for all configured MCP (Model Context Protocol) servers. This function acts as a wrapper that retrieves the aggregated descriptions from the internal `mcp` module and the current agent's configuration. |
| [`new`](mod/new.md) | `fn` | Creates a new instance of the tool registry, initializing its internal tools, cached descriptions, and read tracker based on the provided configuration. |
| [`set_mcp_tools`](mod/set_mcp_tools.md) | `fn` | Sets the registered Model Context Protocol (MCP) tools for the agent by updating the internal MCP registry. |
| [`set_tools`](mcp/set_tools.md) | `fn` | Assigns a new collection of tools to the specified `McpToolCatalog`, updating the registry's available toolset. This function wraps the underlying catalog's `set_tools` method to provide a convenient entry point for configuration. |
| [`ToolRegistry`](mod/ToolRegistry.md) | `struct` | Represents a registry of available tools within the agent system, storing tool instances, pre-computed descriptions for system prompts, and access to external MCP (Model Context Protocol) catalogs. It provides thread-safe tracking of tool usage via an internal mutex-protected read tracker. |

## Dependencies
- `crate::agent`
- `std::path`
- `std::sync`
- `std::time`
- `super`


## Entry Points
- **ToolRegistry**: Represents the registry storing tool instances, cached descriptions, and MCP catalogs; provides thread-safe usage tracking. - **build_tools**: Constructs and returns the complete registry of available tools, aggregating built-in operations with plugin scripts. - **new**: Creates a new instance of the tool registry, initializing internal state based on configuration. - **call** (sync): Executes a tool by name within the registry, searching static then MCP fallbacks to return results and duration. - **call** (async): Executes a tool call asynchronously via the dispatch module with enforced security policies. - **get_schemas**: Returns JSON objects representing function schemas for all available tools or retrieves schema vectors from the schemas module. - **set_tools**, **set_mcp_tools**: Configure the registry's available toolsets and MCP registrations dynamically. - **cached_descriptions**, **mcp_descriptions**, **descriptions**: Generate formatted strings containing human-readable descriptions and JSON schemas for prompts. - **current_version**, **current_mcp_version**: Retrieve version information from the specified MCP tool catalog or managed instance.
