# Module: `src/mcp`

## Purpose
The `src/mcp` module implements a runtime client and manager for the Model Context Protocol (MCP). It facilitates communication with external MCP servers via two transport mechanisms: Standard Input/Output (`stdio`) and Server-Sent Events (`sse`). The module handles connection lifecycle management, including initialization, tool discovery, and disconnection. It provides thread-safe access to server states, tools registries, and UI status caches through synchronization primitives like `Arc` and locks. Key responsibilities include establishing transports, executing remote tools with JSON-RPC 2.0 compliance, managing unique request IDs, and broadcasting state changes via an optional event bus.

## Architecture
The architecture centers on two primary structs: `MCPClient`, which manages the runtime resources for a single server connection (I/O handles, transport logic, tool metadata), and `MCPClientManager`, which coordinates multiple servers and maintains global registries. Connection states are tracked via the `McpServerStatus` enum and encapsulated in `McpServerState`. JSON-RPC messages (`JsonRpcRequest`, `JsonRpcResponse`, `JsonRpcError`) are serialized/deserialized using `serde`. Thread safety is enforced through `tokio::sync` primitives, allowing asynchronous access to shared state. Transport-specific logic is abstracted: `connect_stdio` spawns child processes with locked I/O streams, while `connect_sse` handles background event parsing and HTTP POST requests for notifications. Tool execution (`execute`, `call_tool`) parses raw JSON responses into sanitized strings or structured content (text, images).

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`McpServerStatus`](mod/McpServerStatus.md) | `enum` | Represents the various connection states of an MCP (Model Context Protocol) server. This enumeration is used to track whether the server is currently disconnected, in the process of connecting, successfully connected with metadata, or encountering a specific error condition. |
| [`call_tool`](client/call_tool.md) | `fn` | Sends a request to execute an MCP tool with the specified name and arguments. |
| [`connect`](client/connect.md) | `fn` | Establishes an MCP connection via the configured transport, performs initialization handshake, and discovers available server tools. |
| [`connect_server`](mod/connect_server.md) | `fn` | Establishes a connection to an MCP server identified by the provided `name`. It initializes the client, updates the server status to `Connecting`, and attempts the actual handshake. Upon success, it refreshes the registry; on failure, it logs the error state in the server list. |
| [`connect_sse`](client/connect_sse.md) | `fn` | Establishes a Server-Sent Events (SSE) connection to the configured MCP server URL. It spawns a background task to parse incoming event streams, extract the endpoint URL, and resolve pending JSON-RPC requests or responses. |
| [`connect_stdio`](client/connect_stdio.md) | `fn` | Establishes a connection to an MCP server by spawning it as a child process and configuring its standard streams for inter-process communication. The method validates that a command is configured, spawns the process using `tokio::process`, and redirects stdin/stdout into internal locks while optionally streaming stderr logs to the console. |
| [`description`](tool/description.md) | `fn` | Returns the textual description of the MCP tool, or an empty string if no description is defined. This method provides safe access to the optional internal description field. |
| [`disconnect`](client/disconnect.md) | `fn` | Asynchronously terminates all active transport connections (Stdio and SSE) for the MCP client, clears pending events, and publishes a disconnection system event if an event bus is configured. |
| [`disconnect_server`](mod/disconnect_server.md) | `fn` | Asynchronously terminates the connection to a named MCP server and updates its status. It ensures the client state is cleared and triggers a registry refresh upon completion. |
| [`execute`](tool/execute.md) | `fn` | Executes an MCP tool with the provided arguments and processes the raw JSON response into a sanitized string. It extracts text, image, and resource content while handling potential injection warnings and error states. |
| [`get_all_server_states`](mod/get_all_server_states.md) | `fn` | Asynchronously retrieves the current state of all registered servers along with their associated tool lists. It iterates through the internal server map, locking access to ensure thread-safe data retrieval. |
| [`get_mcp_tools`](mod/get_mcp_tools.md) | `fn` | Retrieves and aggregates all MCP (Model Context Protocol) tools from connected servers. Iterates through registered server states, checking connectivity before collecting available tools. |
| [`get_server_status`](mod/get_server_status.md) | `fn` | Retrieves the current status of a named MCP server from the internal registry. |
| [`get_tools`](client/get_tools.md) | `fn` | Retrieves a thread-safe snapshot of all available tools from the MCP client instance. It asynchronously locks internal state to ensure consistency before returning the list. |
| [`get_ui_states_sync`](mod/get_ui_states_sync.md) | `fn` | Returns a thread-safe snapshot of the current UI states cache without modifying the original data. |
| [`is_connected`](client/is_connected.md) | `fn` | Checks if the client is currently connected by verifying the existence of active transport resources. The method returns true only when the underlying stdin or SSE endpoint lock contains a value. |
| [`load_from_config`](mod/load_from_config.md) | `fn` | Asynchronously initializes and attempts to connect MCP servers based on a provided list of configurations. It updates the internal server registry, spawning background tasks for each enabled server to handle connection logic asynchronously. |
| [`name`](client/name.md) | `fn` | Returns the configuration name associated with this client instance as a string slice. |
| [`name`](tool/name.md) | `fn` | Returns a reference to the underlying MCP tool's name property as a string slice. |
| [`new`](client/new.md) | `fn` | Creates a new instance of the MCP client with the provided server configuration and an optional event bus. Initializes all internal state variables, including I/O streams, SSE management, tools registry, and ID counters, to their default empty or uninitialized states. |
| [`new`](mod/new.md) | `fn` | Creates a new instance of the MCP server manager with initialized collections and a provided event bus. |
| [`next_id`](client/next_id.md) | `fn` | Atomically increments the internal counter and returns the current value to ensure thread-safe unique identifiers. |
| [`qualified_name`](tool/qualified_name.md) | `fn` | Constructs a fully qualified identifier for the tool by combining the server name and the specific tool name. The resulting string follows the format `server_name/tool_name`. |
| [`refresh_registry`](mod/refresh_registry.md) | `fn` | Asynchronously updates the internal tool registry with newly fetched MCP tools and synchronizes the UI cache with current server states. This ensures both backend logic and frontend views reflect the latest system configuration. |
| [`schema`](tool/schema.md) | `fn` | Returns the JSON schema definition for the MCP tool. If no input schema is defined, it returns an empty object structure as a default. |
| [`send_notification`](client/send_notification.md) | `fn` | Dispatches an MCP notification to the configured transport mechanism (Stdio or SSE). It wraps the underlying transport-specific logic and returns a result indicating success or failure. |
| [`send_notification_sse`](client/send_notification_sse.md) | `fn` | Sends an SSE notification to the configured endpoint using a POST request with JSON-RPC 2.0 format. It retrieves the SSE endpoint from a thread-safe lock and returns an error if the endpoint is not yet ready or if the HTTP request fails. |
| [`send_notification_stdio`](client/send_notification_stdio.md) | `fn` | Constructs a JSON-RPC 2.0 notification and writes it to the standard input stream for transport to the MCP server. |
| [`send_request`](client/send_request.md) | `fn` | Dispatches an MCP request to the configured transport endpoint (stdio or SSE) and awaits the result. It routes the call internally based on `self.config.transport` and returns either the response JSON or a string error message. |
| [`send_request_sse`](client/send_request_sse.md) | `fn` | Sends a JSON-RPC 2.0 request over an SSE (Server-Sent Events) POST endpoint and waits for the corresponding response. It manages request IDs internally to correlate the outgoing request with the incoming asynchronous response stream. |
| [`send_request_stdio`](client/send_request_stdio.md) | `fn` | Sends a JSON-RPC 2.0 request via standard input to an MCP client process and waits for the response on standard output. It handles serialization, I/O locking, error checking, and deserialization of the result or error. |
| [`server_info`](client/server_info.md) | `fn` | Retrieves the current server information by attempting a non-blocking lock on internal state; returns `None` if unavailable due to locking contention or missing data. |
| [`set_registry`](mod/set_registry.md) | `fn` | Assigns a new `ToolRegistry` instance to the internal tool registry slot within the lock-protected state. This allows thread-safe updates to the active registry configuration by wrapping it in an `Arc`. |
| [`sse_host_header`](client/sse_host_header.md) | `fn` | Retrieves the configured host header value used for Server-Sent Events (SSE). |
| [`JsonRpcError`](client/JsonRpcError.md) | `struct` | Represents a standard JSON-RPC error response containing an error code and a descriptive message string. It is used to signal protocol violations or internal failures within the MCP client implementation. |
| [`JsonRpcNotification`](client/JsonRpcNotification.md) | `struct` | Represents a JSON-RPC notification message used to send requests that do not expect a response. The `params` field is optional and omitted during serialization if it contains no data. |
| [`JsonRpcRequest`](client/JsonRpcRequest.md) | `struct` | Represents a JSON-RPC 2.0 request message containing the protocol version, unique identifier, target method, and optional parameters. Used by the MCP client to initiate remote procedure calls. |
| [`JsonRpcResponse`](client/JsonRpcResponse.md) | `struct` | Represents a JSON-RPC 2.0 response object containing the protocol version, request ID, and either a successful result or an error object. The `jsonrpc` field is currently unused in this implementation context but included for structural compliance. |
| [`MCPClient`](client/MCPClient.md) | `struct` | Represents the core state and runtime resources for a Model Context Protocol (MCP) client, managing both Stdio and SSE transport mechanisms. It holds configuration, I/O handles, tool metadata, and synchronization primitives required to maintain the connection lifecycle. |
| [`MCPClientManager`](mod/MCPClientManager.md) | `struct` | Manages the lifecycle of multiple MCP servers and coordinates events and state snapshots for UI consumption. It maintains internal thread-safe registries for active servers, tools, and a cached status view updated by `refresh_registry`. |
| [`McpServerState`](mod/McpServerState.md) | `struct` | Represents the runtime state of an MCP server instance, encapsulating its configuration, optional active client connection, and current operational status. |
| [`McpTool`](tool/McpTool.md) | `struct` | Represents a registered tool instance, encapsulating the associated server name, the tool's metadata definition, and the shared reference to the MCP client used for execution. |
| [`McpToolInfo`](client/McpToolInfo.md) | `struct` | Represents metadata for an MCP tool including its name, optional description, and JSON schema defining the expected input parameters. |

## Dependencies
- `anyhow`
- `async_trait`
- `crate::agent`
- `crate::app_core`
- `crate::config`
- `crate::mcp`
- `futures`
- `serde`
- `std::collections`
- `std::sync`
- `tokio::io`
- `tokio::sync`


## Entry Points
- `new`: Instantiates a new `MCPClient` or `MCPClientManager` with configuration and optional event bus. - `connect_server`: Initiates connection for a named server, updating status to `Connecting`. - `load_from_config`: Asynchronously initializes servers based on provided configurations. - `disconnect_server`: Terminates connection to a specific named server. - `get_all_server_states` / `get_mcp_tools` / `get_ui_states_sync`: Retrieve current system state snapshots. - `execute` / `call_tool`: Trigger tool execution with arguments and process results. - `refresh_registry`: Updates internal tool registries and UI caches. - `send_request` / `send_notification`: Dispatch JSON-RPC messages via the active transport.
