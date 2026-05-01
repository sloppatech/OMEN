## parse_color

**Syntax:**
```rs
fn parse_color(s: &str) -> Color
```

**Description:**
Parses a color string into a `Color` enum value. Supports hexadecimal notation (e.g., `#FF0000`), functional RGB syntax (e.g., `rgb(255, 0, 0)`), named colors, and numeric indices.

**Parameters:**
- `s` — The input string to parse as a color representation.

**Returns:**
A `Color` value representing the parsed input. Returns `Color::Reset` if the string cannot be recognized as a valid hex code, RGB tuple, named color, or index.

**Example:**
```rs
let c1 = parse_color("#00FF00"); // Color::Rgb(0, 255, 0)
let c2 = parse_color("red");     // Color::Red
let c3 = parse_color("rgb(100, 50, 0)"); // Color::Rgb(100, 50, 0)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [load_from_dir](load_from_dir.md)
- [load](load.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [get_bg](get_bg.md)
- [get_fg](get_fg.md)
<!-- OMEN:SEE_ALSO:END -->
