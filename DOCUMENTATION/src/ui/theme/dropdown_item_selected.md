## dropdown_item_selected

**Syntax:**
```rs
pub fn dropdown_item_selected(&self) -> Style
```

**Description:**
Returns a `Style` configuration for the currently selected item in the dropdown menu. The style applies specific foreground and background colors along with bold formatting to indicate selection.

**Parameters:**
None

**Returns:**
A styled object containing the calculated foreground color, background color, and bold modifier based on the component's highlight settings.

**Example:**
```rs
let selected_style = dropdown.dropdown_item_selected();
// Use `selected_style` to render the active menu item with bold text and highlight colors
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
