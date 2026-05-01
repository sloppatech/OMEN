## build_history_layout

**Syntax:**
```rs
build_history_layout(messages: &'a [HistoryRenderMessage], inner_width: u16) -> Vec<HistoryLayoutEntry<'a>>
```

**Description:**
Calculates the required layout structure for a sequence of history messages, determining how many lines each message will occupy vertically based on the available content width.

**Parameters:**
- `messages` — A slice containing all `HistoryRenderMessage` objects that need to be rendered into the view.
- `inner_width` — The usable internal width (in pixels or units) available for rendering the history body content.

**Returns:**
A vector of `HistoryLayoutEntry` structs, where each entry describes a message's layout position and calculated line count within the overall scrollable area.

**Example:**
```rs
// Assuming 'history_messages' is populated with data 
// and we know the available width:
let layout = build_history_layout(&history_messages, screen_width);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [HistoryLayoutEntry](HistoryLayoutEntry.md)
- [history_body_width](history_body_width.md)
- [total_visual_lines](total_visual_lines.md)
- [role_style](role_style.md)
- [shift_channel](shift_channel.md)
- [derived_message_bg](derived_message_bg.md)
- [message_bg](message_bg.md)
- [render_message_text](render_message_text.md)
<!-- OMEN:SEE_ALSO:END -->
