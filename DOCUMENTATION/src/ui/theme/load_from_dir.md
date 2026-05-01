## load_from_dir

**Syntax:**
```rs
pub fn load_from_dir(dir: &Path, name: &str) -> Result<Self>
```

**Description:**
Loads a `Theme` configuration from a file named `{name}.toml` within the specified directory. If the file does not exist or an error occurs during parsing, it returns a predefined fallback theme (e.g., "CorporateAmber" or "IbmBlue").

**Parameters:**
- `dir` — The directory path where the theme configuration file is located.
- `name` — The base name of the theme to load (without the `.toml` extension).

**Returns:**
A `Result<Self>` containing the loaded `Theme` instance, or a default theme if the file is missing.

**Example:**
```rs
let theme = Theme::load_from_dir(&config_path, "CorporateAmber")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Theme](Theme.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [ThemeKind](ThemeKind.md)
- [parse_color](parse_color.md)
- [load](load.md)
- [get_bg](get_bg.md)
- [get_fg](get_fg.md)
<!-- OMEN:SEE_ALSO:END -->
