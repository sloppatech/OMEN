## keyword

**Syntax:**
```rs
pub fn keyword(&self) -> Style
```

**Description:**
Returns a `Style` object configured for syntax keywords, applying the parsed color from `syntax_keyword` and setting the bold modifier.

**Parameters:**
None

**Example:**
```rs
let style = my_theme.keyword();
// style now contains fg color and BOLD modifier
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
