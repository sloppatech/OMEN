## load

**Syntax:**
```rs
pub fn load(name: &str) -> Result<Self>
```

**Description:**
Loads a theme resource by name from the default 'themes' directory. This is a convenience wrapper around `load_from_dir`.

**Parameters:**
- `name` — The identifier or filename of the theme to load.

**Returns:**
A `Result` containing the initialized theme instance on success, or an error if the theme cannot be found or loaded.

**Example:**
```rs
let theme = Theme::load("default")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [load_from_dir](load_from_dir.md)
- [ThemeKind](ThemeKind.md)
- [Theme](Theme.md)
- [parse_color](parse_color.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [get_bg](get_bg.md)
- [get_fg](get_fg.md)
<!-- OMEN:SEE_ALSO:END -->
