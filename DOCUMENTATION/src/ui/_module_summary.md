# Module: `src/ui`

## Purpose
The `src/ui` module provides the core rendering and state management for a terminal-based user interface. It manages interactive components including file tree navigation, hierarchical menus, pane layouts (terminal, debug, security), and syntax-highlighted text editors ("artifacts"). The module also handles dynamic theming via a manager that loads configurations from disk, ensuring consistent visual presentation across different color schemes while syncing runtime state with external core logic (`ArchonState`).

## Architecture
The module follows a structured separation of concerns: - **State Management**: `UIState` acts as the central hub for runtime data (connection status, model config, logs), synchronizing with external systems via `sync_from_archon`. `PaneLayoutState` and `ThemeManager` handle persistent configuration and theme switching. - **Rendering Primitives**: Functions prefixed with `border_`, `text_`, or named after syntax elements (`comment`, `keyword`) utilize a `Theme` struct to generate `Style` objects for the rendering buffer. Themes are constructed via factory functions like `corporate_amber` and `ibm_blue`. - **Component Logic**: - `TreeView`: Manages file system traversal, node expansion/collapse, and cursor navigation within directories using recursive scanning (`scan_dir`). - `Menu` & `MenuBar`: Handles hierarchical command selection via `MenuItem`, supporting keyboard shortcuts and dynamic list updates (e.g., model lists). - `Artifact`: Represents a text editor instance with internal buffer management. - **Theming**: A dedicated `ThemeManager` loads `.toml` configurations from a directory, providing fallback defaults if files are missing or parsing fails.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`MenuAction`](menu/MenuAction.md) | `enum` | Defines the set of actionable commands available within the application's menu system to control UI states, manage models, configure hosts, and handle MCP server interactions. Each variant represents a specific user intent, with some carrying string parameters for dynamic data like model names or themes. |
| [`NodeKind`](tree_view/NodeKind.md) | `enum` | Defines the type of a node within the tree view component. Distinguishes between file nodes and directory nodes that maintain an expansion state. |
| [`ThemeKind`](theme/ThemeKind.md) | `enum` | Enumerates the available user interface themes for the application. Each variant represents a distinct color scheme configuration. |
| [`assistant_msg_bg`](theme/assistant_msg_bg.md) | `fn` | Returns the background color for assistant messages as parsed from the theme configuration. Returns `None` if no color is set. |
| [`border_active`](theme/border_active.md) | `fn` | Returns a Style object configured with the active border color for UI elements. |
| [`border_inactive`](theme/border_inactive.md) | `fn` | Returns a style configuration for inactive borders using default settings and the parsed foreground color from the theme. |
| [`comment`](theme/comment.md) | `fn` | Returns a default style object with the foreground color set to the theme's comment syntax value. |
| [`content`](artifact/content.md) | `fn` | Retrieves the current text content of the artifact by converting the internal buffer. |
| [`corporate_amber`](theme/corporate_amber.md) | `fn` | Creates and returns a `Theme` instance configured with the "Corporate Amber" color scheme. This theme uses black backgrounds with amber (`214`) accents for active elements and syntax keywords, ensuring high contrast for user interface components like menus and popups. |
| [`default`](pane_layout/default.md) | `fn` | Creates and returns a new instance of the PaneLayout with default visibility settings for all UI panels initialized to false except artifacts, tree, and debug panes which are enabled. |
| [`default_menus`](menu/default_menus.md) | `fn` | Creates and returns a new instance of the menu manager initialized with a predefined set of standard UI menus (Agent, Model, Security, Settings, View, Docs, Help). It sets the initial state where no menu is open or active. |
| [`draw`](tree_view/draw.md) | `fn` | Renders the file tree view within a bordered block, managing scroll offsets and cursor visibility. It iterates through visible nodes to display their names with appropriate icons and indentation based on their depth and expansion state. |
| [`draw_bar`](menu/draw_bar.md) | `fn` | Renders the application's main menu bar within the specified rectangular area using the provided buffer and theme. It fills the background with the configured color and draws each menu item label, highlighting the active one if defined. |
| [`dropdown_bg`](theme/dropdown_bg.md) | `fn` | Returns a `Style` configuration for the dropdown background, setting both background and foreground colors based on the popup theme settings. |
| [`dropdown_item_selected`](theme/dropdown_item_selected.md) | `fn` | Returns a `Style` configuration for the currently selected item in the dropdown menu. The style applies specific foreground and background colors along with bold formatting to indicate selection. |
| [`fill_rect`](menu/fill_rect.md) | `fn` | Fills the specified rectangular area in a `TuiBuf` with spaces. If the rectangle has zero width or height, the function returns immediately without modifying the buffer. |
| [`from_config`](pane_layout/from_config.md) | `fn` | Constructs a new `PaneLayout` instance by initializing its visibility flags based on the corresponding settings in the provided configuration. |
| [`get_bg`](theme/get_bg.md) | `fn` | Retrieves the current background color of the theme by parsing the internal `bg` string representation. This method provides a `Color` struct for use in rendering operations. |
| [`get_fg`](theme/get_fg.md) | `fn` | Retrieves and parses the foreground color defined within the theme instance. |
| [`get_offline_color`](theme/get_offline_color.md) | `fn` | Retrieves the color value configured for the offline status indicator in the current UI theme by parsing its string representation. |
| [`get_online_color`](theme/get_online_color.md) | `fn` | Returns the color parsed from the current online status string. |
| [`header`](theme/header.md) | `fn` | Returns a styled format for the UI header by applying the syntax-defined color and bold formatting. |
| [`ibm_blue`](theme/ibm_blue.md) | `fn` | Constructs a `Theme` instance configured with an IBM Blue color scheme, defining specific RGB values for backgrounds, foregrounds, borders, and syntax highlighting. |
| [`keyword`](theme/keyword.md) | `fn` | Returns a `Style` object configured for syntax keywords, applying the parsed color from `syntax_keyword` and setting the bold modifier. |
| [`load`](theme/load.md) | `fn` | Loads a theme resource by name from the default 'themes' directory. This is a convenience wrapper around `load_from_dir`. |
| [`load_from_dir`](theme/load_from_dir.md) | `fn` | Loads a `Theme` configuration from a file named `{name}.toml` within the specified directory. If the file does not exist or an error occurs during parsing, it returns a predefined fallback theme (e.g., "CorporateAmber" or "IbmBlue"). |
| [`menu_label`](theme/menu_label.md) | `fn` | Returns a `Style` object configured with the foreground and background colors defined in this theme instance, specifically intended for rendering menu label elements. |
| [`menu_label_active`](theme/menu_label_active.md) | `fn` | Returns a `Style` configuration for active menu labels, applying the specified highlight foreground and background colors with bold formatting. |
| [`menubar_bg`](theme/menubar_bg.md) | `fn` | Returns a `Style` object configured with the foreground and background colors derived from the current menu settings. This style is used to define the visual appearance of the menubar. |
| [`move_down`](tree_view/move_down.md) | `fn` | Moves the selection cursor down by one node in the tree, if not already at the last item. |
| [`move_up`](tree_view/move_up.md) | `fn` | Decrements the cursor index by one if it is greater than zero, moving the selection up in the list. |
| [`new`](artifact/new.md) | `fn` | Creates a new instance of the artifact type with the specified title and programming language. It initializes the internal editor buffer using the provided text content and sets the file path to `None`. |
| [`new`](pane_layout/new.md) | `fn` | Creates and returns a new instance of the struct using its default values. This is the standard constructor for initializing a fresh layout object. |
| [`new`](state/new.md) | `fn` | Creates a new instance of the struct by delegating to `Self::default()`. This is a standard constructor pattern used when the default initialization logic fully satisfies the creation requirements. |
| [`new`](theme_manager/new.md) | `fn` | Creates a new `ThemeManager` instance with the specified directory and initializes it by loading available themes. It sets a default corporate amber theme if no specific theme can be loaded from the provided directory. |
| [`new`](tree_view/new.md) | `fn` | Creates a new `TreeView` instance initialized with the specified root directory path and refreshes its internal node list to display the file system contents. |
| [`next_item`](menu/next_item.md) | `fn` | Advances the active selection index to the next available menu item, skipping any entries that lack an associated action. The selection wraps around to the beginning of the list if the end is reached. |
| [`next_menu`](menu/next_menu.md) | `fn` | Advances the active menu to the next one in the list and resets the currently selected item index. If no menu is currently active, this method performs no action. |
| [`parse_color`](theme/parse_color.md) | `fn` | Parses a color string into a `Color` enum value. Supports hexadecimal notation (e.g., `#FF0000`), functional RGB syntax (e.g., `rgb(255, 0, 0)`), named colors, and numeric indices. |
| [`prev_item`](menu/prev_item.md) | `fn` | Moves the selection in the currently active menu to the previous item that has a defined action, wrapping around to the end if necessary. Skips any items where `action` is `None`. |
| [`prev_menu`](menu/prev_menu.md) | `fn` | Navigates to the previous menu in the stack by decrementing the `active_menu` index. If the current index is 0, it loops around to the last available menu and resets the active item selection to the first item (index 0). |
| [`refresh`](theme_manager/refresh.md) | `fn` | Scans the themes directory for `.toml` files to populate the list of available themes and ensures that hardcoded fallback themes are always included. |
| [`refresh`](tree_view/refresh.md) | `fn` | Reloads the node list by rescanning the root directory and restores the previously expanded state for directories. It also ensures the cursor and scroll positions remain within valid bounds after the reload. |
| [`render_dropdown`](menu/render_dropdown.md) | `fn` | Renders the dropdown menu list beneath a specific top-level menu item if the menu is active and not empty. It calculates position based on the current cursor offset, draws the container block with borders, and iterates through items to display labels and shortcuts with appropriate selection highlighting. |
| [`scan_dir`](tree_view/scan_dir.md) | `fn` | Recursively scans the specified directory and its subdirectories to populate the tree view nodes. It respects an expansion state list and filters hidden files when traversing nested directories. |
| [`selected_node`](tree_view/selected_node.md) | `fn` | Returns a reference to the currently selected node in the tree view, or `None` if no node is selected. The selection is determined by the current cursor position within the internal nodes list. |
| [`set_models`](menu/set_models.md) | `fn` | Updates the "Model" menu item in the UI by refreshing its list with available models and adjusting the "Reasoning Mode" label based on the current state. It preserves a static separator line above the model options. |
| [`set_restrict_to_cwd_status`](menu/set_restrict_to_cwd_status.md) | `fn` | Updates the label of the "Restrict to CWD" menu item within the "Security" menu to reflect its current status. The label displays an `[X]` if restricted or a `[ ]` otherwise. |
| [`set_security_confirmation_status`](menu/set_security_confirmation_status.md) | `fn` | Updates the label of the "Require Confirm" menu item within the Security menu to reflect the current confirmation requirement status using `[X]` or `[ ]`. |
| [`set_theme`](theme_manager/set_theme.md) | `fn` | Loads a theme from the configured directory and sets it as the active theme for the UI manager. This operation updates the internal state to use the specified theme immediately. |
| [`set_themes`](menu/set_themes.md) | `fn` | Updates the "View" menu to list available themes, inserting them after any existing separator. It formats the label of the currently active theme with a bullet point and links all items to a `SelectTheme` action. |
| [`set_unsafe_selfmod_status`](menu/set_unsafe_selfmod_status.md) | `fn` | Updates the "Unsafe SelfMod" label within the "Security" menu to indicate its current session status using a checkbox symbol. |
| [`statusbar`](theme/statusbar.md) | `fn` | Creates and returns a `Style` object configured with the foreground and background colors parsed from the instance's status color fields. This style is used to render the application's status bar components. |
| [`string`](theme/string.md) | `fn` | Returns a `Style` object configured with the foreground color parsed from the syntax-specific string representation. This method is used to apply the correct text coloring for string literals within the syntax highlighting theme. |
| [`sync_from_archon`](state/sync_from_archon.md) | `fn` | Synchronizes the current UI state fields with the values provided in an `ArchonState` instance. It updates connection status, model information, generation flags, error messages, session details, tool call logs, and structured context data. |
| [`text`](theme/text.md) | `fn` | Creates a new Style object configured with the current foreground color from the theme. |
| [`toggle`](tree_view/toggle.md) | `fn` | Toggles the expansion state of the currently selected directory node. If expanded, it collapses the directory and its children; if collapsed, it expands it. The tree view is re-scanned to reflect the change while preserving other expanded nodes. |
| [`user_msg_bg`](theme/user_msg_bg.md) | `fn` | Returns the background color for user messages if one has been defined, otherwise returns `None`. |
| [`Artifact`](artifact/Artifact.md) | `struct` | Represents an editor artifact containing its metadata and associated content buffer. The `path` field tracks the source file location to enable saving operations. |
| [`Menu`](menu/Menu.md) | `struct` | Represents a menu component containing a display label and a list of selectable menu items. Used for organizing UI controls into hierarchical menus. |
| [`MenuBar`](menu/MenuBar.md) | `struct` | Represents the container for a menu bar UI component. Tracks the collection of sub-menus and their current selection state. |
| [`MenuItem`](menu/MenuItem.md) | `struct` | Represents a single item within a menu, defining its display text, optional keyboard shortcut, and the associated action to execute. This structure is used to construct menu configurations in the UI module. |
| [`Node`](tree_view/Node.md) | `struct` | Represents a single entry in the tree view hierarchy, containing metadata about its file system location and classification. |
| [`PaneLayoutState`](pane_layout/PaneLayoutState.md) | `struct` | Represents the persistent state of a UI pane layout, tracking visibility toggles for various panels (e.g., terminal, debug, security) and managing scroll positions for help and health views. It also stores the cursor position within the MCP servers list and references an associated `TreeView` instance. |
| [`Theme`](theme/Theme.md) | `struct` | Defines the color palette and naming for a UI theme. Each field corresponds to a specific visual element, with default values applied to message backgrounds if left empty. |
| [`ThemeManager`](theme_manager/ThemeManager.md) | `struct` | Represents the core manager for handling UI theme configurations. It stores the directory path where themes are located, tracks the currently loaded theme, and maintains a list of all detected available theme names. |
| [`ToolLogEntry`](tool_log/ToolLogEntry.md) | `struct` | Represents a single entry in the tool log, containing identification and status information. |
| [`TreeView`](tree_view/TreeView.md) | `struct` | Represents the internal state of a tree view component, managing navigation context and display properties. |
| [`UIMcpServer`](state/UIMcpServer.md) | `struct` | Represents the current state and metadata of an MCP server within the UI. Contains identification information, operational status, available tool lists, and any active error messages. |
| [`UIState`](state/UIState.md) | `struct` | `UIState` encapsulates the complete runtime state of the user interface, including connection status, model configuration, session management, and various view toggles. It tracks real-time data such as generation progress, tool execution logs, context token usage, and detailed health or security audit information for the entire application lifecycle. |
| [`UIToolCall`](state/UIToolCall.md) | `struct` | Represents a call to a UI tool, storing the tool's identifier and its associated arguments. |
| [`UIToolCallEntry`](state/UIToolCallEntry.md) | `struct` | Represents a logged entry for UI tool calls containing identification details and performance metrics. |

## Dependencies
- `anyhow`
- `crate::app_core`
- `crate::llm`
- `crate::ui`
- `ratatui`
- `serde`
- `std::fs`
- `std::path`
- `std::time`


## Entry Points
- **Initialization**: - `new (fn)` on `PaneLayout`: Creates a default layout enabling artifacts, tree, and debug panes. - `new (fn)` on `ThemeManager`: Initializes theme loading from a specified directory, defaulting to "Corporate Amber". - `default_menus (fn)`: Constructs the initial menu bar with standard categories (Agent, Model, Security, etc.). - **Rendering**: - `draw (fn)`: Renders the file tree view with scroll handling. - `draw_bar (fn)`: Renders the main menu bar and highlights active items. - `render_dropdown (fn)`: Displays dropdowns beneath active menu headers. - `fill_rect (fn)`: Utility to clear buffer areas. - **Interaction**: - `toggle (fn)`: Toggles directory expansion in the tree view. - `move_up` / `move_down`: Cursor navigation within lists. - `prev_menu` / `next_menu`: Navigation between top-level menus. - **State Updates**: - `set_theme`, `refresh (ThemeManager)`: Dynamic theme switching and reloading. - `sync_from_archon`: Bulk state synchronization from the application core.
