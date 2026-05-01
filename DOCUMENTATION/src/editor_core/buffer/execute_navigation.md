## execute_navigation

**Syntax:**
```rs
fn execute_navigation(&mut self, action: NavigationAction, context: ActionContext)
```

**Description:**
Dispatches a specific navigation command to the corresponding movement method based on the `action` enum variant. It handles cursor positioning operations such as moving left, right, up, down, word boundaries, line starts/ends, and page scrolling.

**Parameters:**
- `&mut self` — A mutable reference to the editor buffer instance executing the navigation.
- `action: NavigationAction` — The specific movement command to perform (e.g., move left, move right).
- `context: ActionContext` — Contextual data required for calculations, including wrap width and page height.

**Example:**
```rs
// Execute a 'Move Left' action while selecting text
buffer.execute_navigation(
    NavigationAction::MoveLeft { selecting: true },
    context
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [move_left](move_left.md)
- [move_right](move_right.md)
- [move_up](move_up.md)
- [move_down](move_down.md)
- [move_line_start](move_line_start.md)
- [move_line_end](move_line_end.md)
- [page_up](page_up.md)
- [page_down](page_down.md)
<!-- OMEN:SEE_ALSO:END -->
