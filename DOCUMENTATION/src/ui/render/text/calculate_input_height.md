## calculate_input_height

**Syntax:**
```rs
pub fn calculate_input_height(input_buffer: &str, width: u16) -> u16
```

**Description:**
Calculates the required vertical height for a text input control based on its content buffer and available display width. It ensures the returned height stays within a defined range of 3 to 15 rows.

**Parameters:**
- `input_buffer` — The string containing the user's input, potentially including newline characters.
- `width` — The total pixel or character width available for the control (minimum of 4 is required for valid calculation).

**Returns:**
The calculated number of rows needed to display the text, clamped between a minimum of 3 and a maximum of 15.

**Example:**
```rs
// Given an input string with newlines and a width of 20:
let buffer = "Line one\nThis is a longer line.";
let height = calculate_input_height(buffer, 20);
// Returns the number of rows required to render this text within the box.
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wrap_text](wrap_text.md)
- [get_visual_pos](get_visual_pos.md)
<!-- OMEN:SEE_ALSO:END -->
