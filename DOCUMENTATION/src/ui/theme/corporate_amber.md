## corporate_amber

**Syntax:**
```rs
pub fn corporate_amber() -> Self;
```

**Description:**
Creates and returns a `Theme` instance configured with the "Corporate Amber" color scheme. This theme uses black backgrounds with amber (`214`) accents for active elements and syntax keywords, ensuring high contrast for user interface components like menus and popups.

**Parameters:**
None.

**Returns:**
A fully initialized `Self` (Theme) struct defining the visual appearance of the application interface.

**Example:**
```rs
// Initialize the Corporate Amber theme
let theme = corporate_amber();
// Apply 'theme' to the terminal UI renderer
ui.apply_theme(&theme);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [border_active](border_active.md)
- [border_inactive](border_inactive.md)
- [user_msg_bg](user_msg_bg.md)
- [assistant_msg_bg](assistant_msg_bg.md)
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [parse_color](parse_color.md)
- [load_from_dir](load_from_dir.md)
<!-- OMEN:SEE_ALSO:END -->
