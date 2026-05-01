## header

**Syntax:**
```rs
pub fn header(&self) -> Style;
```

**Description:**
Returns a styled format for the UI header by applying the syntax-defined color and bold formatting.

**Parameters:**
None

**Returns:**
A `Style` instance configured with the parsed header color and the bold modifier.

**Example:**
```rs
let style = my_ui_component.header();
// Use 'style' to apply formatting to a TuiRust render widget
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
