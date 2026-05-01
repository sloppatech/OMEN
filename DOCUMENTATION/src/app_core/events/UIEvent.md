## UIEvent

**Syntax:**
```rs
pub enum UIEvent {
    FocusChanged,
    SetFocus(crate::app_core::state::focus::Focus),
    SetPaneVisible { pane: crate::app_core::state::ui_chrome::PaneId, visible: bool },
    TogglePane(crate::app_core::state::ui_chrome::PaneId),
    SetHelpScroll(u16),
    SetMcpCursor(usize),
    SetHealthScroll(u16),
    HealthTabSet(usize),
    ToolPromptIndexSet(usize),
    ModelPromptPresented(String),
    ModelPromptIndexSet(usize),
    ModelPromptDeclined,
    ModelPromptCleared,
    MenuOpened,
    MenuClosed,
    MenuNextMenu,
    MenuPrevMenu,
    MenuNextItem,
    MenuPrevItem,
    RedrawRequested,
    InputEdit(crate::app_core::input::InputEditOp),
    InputSubmitted(String),
    ModelSelectionRequested,
    SessionListRequested,
    ConfigOpened,
    HelpToggled,
    QuitRequested,
    CancelGeneration,
    ClearHistory,
    HistoryLoaded(Vec<crate::llm::Message>),
}
```

**Description:**
`UIEvent` represents the complete set of user interface interactions and state changes processed by the application's event loop. It encompasses navigation commands (menus, focus), display updates (scrolling, pane visibility), model interactions, and lifecycle events (quit, redraw).

**Parameters:**
- `Focus` — The new focus target or source when focus changes.
- `PaneId` — Identifier of the specific UI pane to make visible or toggle.
- `bool` — Visibility state (`true` for show, `false` for hide) for panes.
- `u16` — Scroll position value for help or health overlays.
- `usize` — Index for MCP cursor, health tabs, tool prompts, or model prompts (clamped by reducer if necessary).
- `String` — Content of a presented model prompt or text submitted via input.
- `InputEditOp` — Specific operation describing an edit to the current input buffer.
- `Vec<Message>` — Collection of loaded history messages when history is restored.

**Example:**
```rs
// Example: Triggering a menu navigation and pane toggle
let event = UIEvent::MenuNextItem;
process_event(event);

let toggle_event = UIEvent::TogglePane(PaneId::Chat);
dispatch(toggle_event);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SystemEvent](SystemEvent.md)
- [DomainEvent](DomainEvent.md)
- [AppEvent](AppEvent.md)
- [category](category.md)
- [serialize](serialize.md)
- [deserialize](deserialize.md)
<!-- OMEN:SEE_ALSO:END -->
