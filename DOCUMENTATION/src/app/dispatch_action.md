## dispatch_action

**Syntax:**
```rs
async fn dispatch_action(&mut self, action: MenuAction)
```

**Description:**
Processes a `MenuAction` by executing the corresponding application logic, such as toggling UI panes, managing model states, or spawning background tasks. This function concludes by closing the menu and resetting focus to the input pane if the menu was previously active.

**Parameters:**
- `action` — The specific `MenuAction` variant to execute, determining which subsystem (UI, LLM, MCP, Security) is affected.

**Example:**
```rs
// Triggering a model switch action would look like:
self.dispatch_action(MenuAction::SelectModel("llama3".to_string())).await;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ModelSelectionDecision](ModelSelectionDecision.md)
- [decide_model_selection](decide_model_selection.md)
- [save_config](save_config.md)
- [publish_event](publish_event.md)
- [ui_set_focus](ui_set_focus.md)
- [ui_set_pane_visible](ui_set_pane_visible.md)
- [ui_set_mcp_cursor](ui_set_mcp_cursor.md)
- [dispatch_command](dispatch_command.md)
<!-- OMEN:SEE_ALSO:END -->
