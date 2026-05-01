## set_theme

**Syntax:**
```rs
pub fn set_theme(&mut self, name: &str) -> Result<()>
```

**Description:**
Loads a theme from the configured directory and sets it as the active theme for the UI manager. This operation updates the internal state to use the specified theme immediately.

**Parameters:**
- `name` — The string identifier of the theme to load (e.g., "dark", "light").

**Returns:**
A `Result<()>` indicating success or failure (e.g., if the theme file is missing).

**Example:**
```rs
// Apply a dark theme to the application
manager.set_theme("dark")?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ThemeManager](ThemeManager.md)
- [new](new.md)
- [refresh](refresh.md)
<!-- OMEN:SEE_ALSO:END -->
