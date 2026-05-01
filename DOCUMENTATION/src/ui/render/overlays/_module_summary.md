# Module: `src/ui/render/overlays`

## Purpose
This module implements a comprehensive suite of UI overlays for the `src/ui/render` layer, providing interactive dialogs, status panels, and configuration pickers. It handles user input for model management (loading/unloading), tool execution (inspection, invocation, permission requests), session control, debugging visibility, documentation ingestion status, security configuration, and MCP server selection. The module leverages `ratatui` to render themed, bordered components with keyboard navigation support within a constrained screen area.

## Architecture
The module is organized as a namespace (`src/ui/render/overlays`) containing individual source files dedicated to specific overlay types: `debug`, `docs`, `health`, `pickers`, `plan`, `prompts`, and `security`. Each file exposes public rendering functions (e.g., `draw_*`) that accept frame dimensions, theme references, and state flags as arguments. The architecture relies on `ratatui` for widget composition and layout calculation, while internal logic handles scrollable lists, cursor positioning, and dynamic styling (borders, colors) based on focus or error states. Dependencies include local context (`crate::agent`, `crate::app_core`) for data access, the base UI crate (`crate::ui`) for themes, and standard utilities like `unicode_width` for text measurement.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`draw_config_picker`](pickers/draw_config_picker.md) | `fn` | Renders a bordered configuration picker overlay within the specified frame area. It handles scrolling and highlights the selected item based on cursor position. |
| [`draw_debug`](debug/draw_debug.md) | `fn` | Renders a bordered debug panel displaying filtered and paginated log output based on the current log level. It handles autoscrolling logic when enabled and dynamically adjusts the border style based on widget focus. |
| [`draw_docs_ingest_overlay`](docs/draw_docs_ingest_overlay.md) | `fn` | Renders a centered overlay window displaying the status of document ingestion (scanning or processing). It dynamically adjusts its content to show progress bars and spinning indicators when active, or configuration details and key bindings when idle. |
| [`draw_docs_root_picker_overlay`](docs/draw_docs_root_picker_overlay.md) | `fn` | Renders a centered overlay window for selecting or confirming a documentation root directory. It displays the current path, any active errors, and a scrollable list of available directories with styling applied from the provided theme. |
| [`draw_health_overlay`](health/draw_health_overlay.md) | `fn` | Draws a health and metrics overlay panel displaying system status information including connection state, model usage, context consumption, tool call logs, and audit entries. The overlay contains three tabs (Summary, Events, Tools) with scrollable content and keyboard navigation support. |
| [`draw_mcp_servers`](pickers/draw_mcp_servers.md) | `fn` | Renders an interactive popup overlay displaying a list of available MCP servers. Highlights the currently selected server based on the cursor index and displays keyboard navigation hints below the list. |
| [`draw_plan_overlay`](plan/draw_plan_overlay.md) | `fn` | Renders a centered plan content overlay within the specified screen area using the provided UI theme. The dialog includes a bordered title and automatically calculates dimensions to fit the available space while maintaining minimum size constraints. |
| [`draw_security_settings`](security/draw_security_settings.md) | `fn` | Renders a modal dialog displaying current security configuration options and allowed commands. It supports interactive navigation via the cursor index and provides an inline editor for adding new commands when `edit_mode` is enabled. |
| [`draw_sessions`](pickers/draw_sessions.md) | `fn` | Renders a modal popup for managing sessions, displaying a list of available sessions with optional deletion markers. It supports distinct visual states for selection, marking, and confirmation dialogs based on the provided flags. |
| [`draw_startup_prompt`](prompts/draw_startup_prompt.md) | `fn` | Renders a centered modal dialog prompting the user to load a specific model at startup. The function clears and styles the background within the allocated area before rendering the instruction text and "Load" / "Cancel" action buttons based on the provided theme. |
| [`draw_tool_inspect_overlay`](prompts/draw_tool_inspect_overlay.md) | `fn` | Renders a centered, bordered overlay window displaying the current tool's inspection details, including its name, status, and arguments. The function calculates appropriate dimensions based on the provided area and applies the current UI theme to style the background, borders, and text. |
| [`draw_tool_invoke_overlay`](prompts/draw_tool_invoke_overlay.md) | `fn` | Renders a centered overlay window that allows users to input parameters and execute a specific tool. It dynamically adjusts the layout based on available space, displaying descriptions, parameter fields with active cursor handling, error messages, and action buttons. |
| [`draw_tool_prompt`](prompts/draw_tool_prompt.md) | `fn` | Renders a confirmation overlay dialog for tool execution requests within the specified screen area. It displays the tool details and renders three interactive buttons ("Allow Once", "Allow Session", "Deny") with visual highlighting based on the current selection index. |
| [`draw_unload_prompt`](prompts/draw_unload_prompt.md) | `fn` | Renders a centered confirmation dialog prompting the user to switch from one model to another. The function draws a bordered window containing current/new model details and two selectable action buttons ("Yes, Unload" or "No, Cancel"). |

## Dependencies
- `crate::agent`
- `crate::app_core`
- `crate::ui`
- `ratatui`
- `super`
- `unicode_width`


## Entry Points
- **draw_config_picker**: Renders a bordered configuration picker overlay with scrolling and cursor-based selection. - **draw_debug**: Displays a filtered, paginated log panel with autoscrolling and dynamic border styling. - **draw_docs_ingest_overlay**: Shows document ingestion status (progress bars or idle details) in a centered window. - **draw_docs_root_picker_overlay**: Allows selection of documentation root directories with path display and error handling. - **draw_health_overlay**: Presents system metrics (connection, model usage, tools) across three navigable tabs. - **draw_mcp_servers**: Lists available MCP servers in an interactive popup with navigation hints. - **draw_plan_overlay**: Displays plan content within a bordered dialog that auto-calculates dimensions. - **draw_security_settings**: Manages security configuration and allowed commands via a modal with inline editing. - **draw_sessions**: Provides session management with deletion markers and distinct visual states for selection/confirmation. - **draw_startup_prompt**: Prompts the user to load a specific model at startup with "Load" / "Cancel" actions. - **draw_tool_inspect_overlay**: Shows tool details (name, status, arguments) in a themed bordered window. - **draw_tool_invoke_overlay**: Enables parameter input and execution for tools with error handling and layout adaptation. - **draw_tool_prompt**: Confirms tool execution requests with "Allow Once", "Allow Session", or "Deny" options. - **draw_unload_prompt**: Confirms model switching with current/new details and "Yes, Unload" / "No, Cancel" buttons.
