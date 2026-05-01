# Module: `src/agent/tools/plugins`

## Purpose
Defines functionality for script-based agent tools, including configuration management, directory scanning, and shell command execution via async I/O.

## Architecture
Uses `ScriptTool` and `ScriptToolManifest` structs to define tool capabilities and metadata. Initialization logic in `load_script_tools` parses YAML files from directories, defaulting schema fields as needed. Execution delegates to `tokio::process` for spawning commands with JSON arguments via stdin, utilizing `tokio::io` for input handling.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](script_tool/description.md) | `fn` | Returns a reference to the internal string field containing the tool's metadata description. |
| [`execute`](script_tool/execute.md) | `fn` | Spawns a shell process to run a configured command, passing serialized JSON arguments via standard input. |
| [`load_script_tools`](script_tool/load_script_tools.md) | `fn` | Scans a specified directory for YAML files, parses their manifests to extract tool definitions, and returns a vector of initialized `ScriptTool` instances. It automatically handles missing or empty schema fields by providing a default object structure. |
| [`name`](script_tool/name.md) | `fn` | Returns the identifier or label associated with the script tool instance. This property provides access to the internal `name` field as a string slice. |
| [`schema`](script_tool/schema.md) | `fn` | Returns a clone of the internal JSON value representing the tool's configuration or capability schema. This method provides read access to the schema without modifying the instance state. |
| [`ScriptTool`](script_tool/ScriptTool.md) | `struct` | Represents a tool configuration used by the agent to execute script-based commands with defined input schemas. |
| [`ScriptToolManifest`](script_tool/ScriptToolManifest.md) | `struct` | Represents the metadata and configuration for a script-based tool plugin. Used to describe available tools with their executable commands and input schemas. |

## Dependencies
- `tokio::io`
- `tokio::process`


## Entry Points
Public symbols include the `ScriptTool` and `ScriptToolManifest` structs. Key functions are `load_script_tools` for discovery and initialization. Instance accessors provide `name`, `description`, and `schema`. Execution is triggered through the `execute` function which manages process spawning.
