## new

**Syntax:**
```rs
pub fn new(themes_dir: PathBuf, initial_theme_name: &str) -> Self
```

**Description:**
Creates a new `ThemeManager` instance with the specified directory and initializes it by loading available themes. It sets a default corporate amber theme if no specific theme can be loaded from the provided directory.

**Parameters:**
- `themes_dir` — The `PathBuf` to the directory containing custom theme files.
- `initial_theme_name` — A string slice indicating the desired initial theme name to load (optional; reverts to default if loading fails).

**Returns:**
A new instance of `ThemeManager` configured with the available themes and an active theme state.

**Example:**
```rs
let manager = ThemeManager::new(
    PathBuf::from("/usr/local/themes"), 
    "my_custom_theme"
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [refresh](refresh.md)
- [ThemeManager](ThemeManager.md)
- [set_theme](set_theme.md)
<!-- OMEN:SEE_ALSO:END -->
