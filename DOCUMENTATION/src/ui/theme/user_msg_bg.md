## user_msg_bg

**Syntax:**
```rs
pub fn user_msg_bg(&self) -> Option<Color>
```

**Description:**
Returns the background color for user messages if one has been defined, otherwise returns `None`.

**Parameters:**
- None.

**Example:**
```rs
// Check if a custom user message background is set
if let Some(bg_color) = theme.user_msg_bg() {
    println!("Using custom background: {:?}", bg_color);
} else {
    println!("No custom background defined.");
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
