## assistant_msg_bg

**Syntax:**
```rs
pub fn assistant_msg_bg(&self) -> Option<Color>
```

**Description:**  
Returns the background color for assistant messages as parsed from the theme configuration. Returns `None` if no color is set.

**Returns:**  
`Option<Color>` — The parsed background color if defined, otherwise `None`.

**Example:**
```rs
if let Some(color) = theme.assistant_msg_bg() {
    // Use color for rendering
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [parse_color](parse_color.md)
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [load_from_dir](load_from_dir.md)
- [load](load.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [get_bg](get_bg.md)
<!-- OMEN:SEE_ALSO:END -->
