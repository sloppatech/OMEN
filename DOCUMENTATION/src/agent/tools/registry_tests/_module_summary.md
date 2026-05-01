# Module: `src/agent/tools/registry_tests`

## Purpose
This module provides isolated unit tests for the `ToolRegistry` validation logic, specifically focusing on MCP (Model Context Protocol) tool handling and YAML manifest loading. It utilizes a `DummyTool` placeholder to verify schema registration, JSON serialization, and error handling for unknown tools without requiring full implementation details.

## Architecture
The test suite relies on two primary source files: `mcp.rs` handles tests for MCP-specific behaviors (registration, schema inclusion, and callable status), while `plugins.rs` verifies script loading from YAML manifests. The core testing logic uses the `DummyTool` struct as a marker to simulate tool registration. Key validation points include ensuring tools return "ok" upon invocation via `call`, confirming their presence in `get_schemas` output, and verifying that unregistered tool requests trigger specific "Unknown tool" error messages rather than crashing.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](mcp/description.md) | `fn` | Returns the descriptive name of the tool as a string slice. For this specific implementation, it always returns "dummy". |
| [`execute`](mcp/execute.md) | `fn` | A placeholder implementation for the MCP tool execution handler that accepts arguments and configuration but currently returns a static success status. It is used primarily for testing registry validation logic in isolation. |
| [`loads_script_tools_from_yaml_manifests`](plugins/loads_script_tools_from_yaml_manifests.md) | `fn` | Verifies that tool scripts are correctly loaded from YAML manifests within a temporary directory and validates schema defaulting behavior when parameter definitions are omitted. |
| [`mcp_tools_are_callable_via_registry_call`](mcp/mcp_tools_are_callable_via_registry_call.md) | `fn` | Verifies that tools registered as MCP (Model Context Protocol) tools can be successfully invoked through the `ToolRegistry::call` method. The test initializes a registry, registers a dummy tool, and asserts that calling it returns "ok". |
| [`mcp_tools_are_included_in_get_schemas`](mcp/mcp_tools_are_included_in_get_schemas.md) | `fn` | Verifies that tools registered via `set_mcp_tools` are correctly included in the JSON schemas returned by `get_schemas`. This test ensures that MCP (Model Context Protocol) tools are properly serialized with their expected metadata, such as the function name. |
| [`name`](mcp/name.md) | `fn` | Returns the identifier string for this mock tool used within registry tests. |
| [`schema`](mcp/schema.md) | `fn` | Returns a JSON object representing the tool's schema definition, initialized as an empty object with type "object" and no properties. |
| [`unknown_tool_returns_unknown_message`](mcp/unknown_tool_returns_unknown_message.md) | `fn` | Verifies that the `ToolRegistry` correctly returns an error message indicating an "Unknown tool" when a request is made for a tool name that has not been registered. This test ensures proper handling of invalid tool invocations without crashing or executing undefined behavior. |
| [`DummyTool`](mcp/DummyTool.md) | `struct` | A zero-sized marker struct used as a placeholder for testing the MCP tool registry within the agent subsystem. |

## Dependencies
- `async_trait`
- `crate::config`
- `super`


## Entry Points
- `description`: Returns the descriptive name of the test tool (constant "dummy"). - `execute`: Placeholder handler for testing execution logic, returns static success. - `loads_script_tools_from_yaml_manifests`: Validates YAML manifest loading and schema defaulting. - `mcp_tools_are_callable_via_registry_call`: Asserts successful invocation via `ToolRegistry::call`. - `mcp_tools_are_included_in_get_schemas`: Checks JSON schema serialization of registered MCP tools. - `name`: Returns the identifier string for the mock tool. - `schema`: Provides a JSON object definition for the tool (empty type "object"). - `unknown_tool_returns_unknown_message`: Verifies error handling for invalid tool names.
