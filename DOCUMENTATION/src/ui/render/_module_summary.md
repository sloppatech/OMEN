# Module: `src/ui/render`

## Purpose
The `src/ui/render` module provides the layout calculation logic and rendering implementations for the application's user interface components. It computes dynamic rectangular regions for menus, content areas, side panels, and tool panes based on visibility flags and theme constraints. The module also contains specific renderers for complex widgets including configuration editors, history logs, artifact views, terminal panes, and status bars, ensuring consistent visual presentation across the TUI.

## Architecture
The layout system is driven by a set of `build_*_layout` functions (e.g., `build_main_layout`, `build_right_layout`) that decompose a master rectangular area into sub-regions based on configuration flags such as `show_terminal` or debug modes. These calculations rely on helper utilities like `calculate_input_height` and `wrap_text` to determine dimensions for text-heavy components. The rendering layer is state-driven, utilizing specific `DrawState` structs (e.g., `ConfigEditorDrawState`, `ArtifactDrawState`) to track cursor positions, scroll offsets, and selection indices during draw cycles. The module delegates low-level TUI operations via `ratatui` while managing internal state consistency through functions like `update_artifact_dims` and `clear_background`.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`build_center_layout`](layout/build_center_layout.md) | `fn` | Calculates the height required for an input buffer and splits the provided layout area into a vertical arrangement. It returns two rectangular regions: the first represents the remaining space (minimum constraint), and the second corresponds to the calculated input field height. |
| [`build_content_layout`](layout/build_content_layout.md) | `fn` | Calculates and returns a list of layout rectangles based on the provided `area` and visibility flag. If `show_terminal` is true, it splits the area vertically into a flexible content section and a fixed 10-unit terminal footer; otherwise, it returns the original area as a single rectangle. |
| [`build_main_content_layout`](layout/build_main_content_layout.md) | `fn` | Calculates horizontal layout constraints and splits the provided area into sub-regions based on component visibility flags. |
| [`build_main_layout`](layout/build_main_layout.md) | `fn` | Calculates and splits a given rectangular area into three distinct regions arranged vertically: the menu bar, the main content area, and the status bar. |
| [`build_right_layout`](layout/build_right_layout.md) | `fn` | Calculates the layout configuration for the right side of the UI based on a given rectangular area. If debug mode is enabled, it splits the area into vertical sections with 70% and 30% constraints; otherwise, it returns the area as a single unit. |
| [`build_tree_panel_layout`](layout/build_tree_panel_layout.md) | `fn` | Splits the given rectangular area into two vertical sections: a tree panel and a tool pane. Returns an array of rectangles representing each section's layout dimensions. |
| [`calculate_input_height`](text/calculate_input_height.md) | `fn` | Calculates the required vertical height for a text input control based on its content buffer and available display width. It ensures the returned height stays within a defined range of 3 to 15 rows. |
| [`clear_background`](layout/clear_background.md) | `fn` | Clears the background style of a specified rectangular region within the render buffer using the provided theme colors. This ensures all cells in the target area inherit the default background color from the current theme. |
| [`config_field_help`](config/config_field_help.md) | `fn` | Returns a tuple containing the user-facing description and interaction instructions for a specific configuration field. This helper is used by the UI to display context-sensitive help when editing settings. |
| [`config_is_multiline`](config/config_is_multiline.md) | `fn` | Determines whether the specified configuration field should be rendered as a multiline editor. It returns `true` if the field is `SecurityAllowedCommands`, and `false` for all other fields. |
| [`default`](layout/default.md) | `fn` | Initializes a new instance of the layout configuration with standard default dimensions for menus, status bars, and history artifacts. |
| [`draw_artifact`](panes/draw_artifact.md) | `fn` | Renders the artifact pane within a TUI block, displaying either an active code editor with syntax highlighting, a documentation progress indicator, or a placeholder state. It handles cursor management and dynamically updates based on the current `ArtifactDrawState` and theme settings. |
| [`draw_config_buttons`](config/draw_config_buttons.md) | `fn` | Renders a bordered action panel containing "Save all", "Discard", and "Close" buttons within the specified area. It dynamically highlights the active button based on focus state and appends an asterisk to "Save all" if a restart is required for configuration changes. |
| [`draw_config_detail`](config/draw_config_detail.md) | `fn` | Renders a bordered detail panel displaying the currently selected configuration item's key, value, description, and usage hints. The panel updates its title and border style based on the selection state and editor focus. |
| [`draw_config_editor`](config/draw_config_editor.md) | `fn` | Renders the configuration editor widget within a specified screen area, handling text wrapping, scrolling logic for multiline content, and cursor positioning based on the current edit state. |
| [`draw_config_list`](config/draw_config_list.md) | `fn` | Renders a bordered list widget displaying configuration items with scroll support and dynamic styling based on focus and selection state. It handles headers and truncates long keys for display within the defined area. |
| [`draw_help`](help/draw_help.md) | `fn` | Renders the OMEN keyboard shortcuts help popup within a centered rectangular area, applying the current theme styles and scroll offset. |
| [`draw_history`](panes/draw_history.md) | `fn` | Renders the chat history pane with optional markdown rendering, selection highlighting, and dynamic scrolling behavior based on the `auto_scroll` flag. It manages scroll position to ensure the cursor remains visible when not in auto-scroll mode. |
| [`draw_host_input`](panes/draw_host_input.md) | `fn` | Renders a bordered input widget titled "Configure Host (HOST:PORT)" within the specified UI area. It clears the target region and displays the `host_input_buffer` text with an active cursor positioned at the end of the content. |
| [`draw_input`](panes/draw_input.md) | `fn` | Renders the text input pane within a specified area, handling automatic scrolling and cursor positioning based on content length and focus state. It draws a bordered block with dynamic styling depending on whether the Input pane is active. |
| [`draw_status`](status/draw_status.md) | `fn` | Renders the application's status bar into a given UI frame area, reflecting connectivity, model state, context usage, and generation progress. |
| [`draw_status_bar`](status/draw_status_bar.md) | `fn` | Renders a status bar widget with only the top border visible. The border style is dynamically set based on the provided application theme. |
| [`draw_terminal`](panes/draw_terminal.md) | `fn` | Renders the terminal pane within a specified rectangular area, applying active or inactive border styles based on the current focus state. |
| [`draw_tool_browse_tab`](panes/draw_tool_browse_tab.md) | `fn` | Renders the list of available tools within a specific rectangular region, handling empty states and scrollable pagination. It highlights the currently selected tool if the pane has focus. |
| [`draw_tool_log_tab`](panes/draw_tool_log_tab.md) | `fn` | Renders the tool log pane by displaying a live execution status header and a scrollable list of completed or failed calls. It supports highlighting the selected entry in the list and displays associated arguments at the bottom when focus is active. |
| [`draw_tool_pane`](panes/draw_tool_pane.md) | `fn` | Renders a bordered pane displaying the currently executing tool and a scrollable log of recent tool calls with status indicators. It utilizes the provided theme for styling borders, text, and status colors. |
| [`format_elapsed`](status/format_elapsed.md) | `fn` | Formats a duration into a human-readable string indicating elapsed time in seconds or minutes, enclosed in parentheses. |
| [`get_visual_pos`](text/get_visual_pos.md) | `fn` | Calculates the visual line and column coordinates for a given logical character index within a text buffer of fixed display width. It handles wrapping based on character widths and treats newline characters as explicit line breaks. |
| [`new`](layout/new.md) | `fn` | Constructs a new instance of the layout type by delegating to its default implementation. |
| [`update_artifact_dims`](layout/update_artifact_dims.md) | `fn` | Updates the internal dimensions for the last artifact by subtracting 2 from the provided width and height. This calculation ensures the dimensions do not become negative if the input values are less than or equal to 2. |
| [`update_history_dims`](layout/update_history_dims.md) | `fn` | Updates the stored dimensions for the history view by calculating available space. It subtracts 2 from the provided width and height to account for padding or borders before storing them in internal state variables. |
| [`wrap_text`](text/wrap_text.md) | `fn` | Splits a multi-line string into lines of text that do not exceed the specified character width. It processes each line individually, preserving empty lines and breaking longer words only at character boundaries if necessary to fit the width constraint. |
| [`ArtifactDrawState`](panes/ArtifactDrawState.md) | `struct` | Holds the current state and references required to render an artifact pane, including optional access to document progress and summary data. |
| [`ConfigDetailDrawState`](config/ConfigDetailDrawState.md) | `struct` | Holds the runtime state and context required to render the detailed configuration editor view. It tracks the list of items being displayed, the current selection cursor, the active focus target, and whether an item is currently in edit mode. |
| [`ConfigEditorDrawState`](config/ConfigEditorDrawState.md) | `struct` | Holds the runtime state required to render and manage a configuration editor field during a draw cycle. It tracks the specific configuration field being edited, the current text buffer, cursor position, and scroll offset. |
| [`ConfigListDrawState`](config/ConfigListDrawState.md) | `struct` | Holds the runtime state required to render a configuration list in the user interface. It tracks the item collection, current selection index, scroll offset, and active focus mode. |
| [`PaneLayoutRenderer`](layout/PaneLayoutRenderer.md) | `struct` | Represents the layout configuration for a pane renderer, storing dimensions for menu and status bars as well as cached dimensions from the previous render cycle. |
| [`StatusBarState`](status/StatusBarState.md) | `struct` | Represents the complete state of the application's status bar, aggregating connection details, model information, context usage metrics, and generation progress for UI rendering. |

## Dependencies
- `crate::app_core`
- `crate::ui`
- `ratatui`
- `std::rc`
- `std::time`
- `super`
- `unicode_segmentation`
- `unicode_width`


## Entry Points
- **Layout Calculation**: `build_main_layout`, `build_center_layout`, `build_content_layout`, `build_main_content_layout`, `build_right_layout`, `build_tree_panel_layout`. - **Helper Logic**: `calculate_input_height`, `get_visual_pos`, `wrap_text`, `format_elapsed`, `clear_background`, `default`, `new`. - **Rendering Functions**: `draw_host_input`, `draw_input`, `draw_terminal`, `draw_artifact`, `draw_history`, `draw_status`, `draw_config_list`, `draw_config_detail`, `draw_config_editor`, `draw_config_buttons`, `draw_help`, `draw_tool_pane`, `draw_tool_browse_tab`, `draw_tool_log_tab`. - **State Management**: Accessors and initializers for `PaneLayoutRenderer`, `StatusBarState`, `ConfigListDrawState`, `ConfigDetailDrawState`, `ConfigEditorDrawState`, `ArtifactDrawState`.
