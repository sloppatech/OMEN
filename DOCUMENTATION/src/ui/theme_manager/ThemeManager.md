## ThemeManager

**Syntax:**
```rs
pub struct ThemeManager {
    pub themes_dir: PathBuf,
    pub active_theme: Theme,
    pub available_themes: Vec<String>,
}
```

**Description:**
Represents the core manager for handling UI theme configurations. It stores the directory path where themes are located, tracks the currently loaded theme, and maintains a list of all detected available theme names.

**Parameters:**
- `themes_dir` — The file system path to the directory containing theme files.
- `active_theme` — The current instance of the `Theme` struct that is applied to the UI.
- `available_themes` — A vector of strings listing the names of all themes found in the `themes_dir`.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [refresh](refresh.md)
- [set_theme](set_theme.md)
<!-- OMEN:SEE_ALSO:END -->
