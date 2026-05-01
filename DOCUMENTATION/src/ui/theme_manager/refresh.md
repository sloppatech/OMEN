## refresh

**Syntax:**
```rs
pub fn refresh(&mut self)
```

**Description:**
Scans the themes directory for `.toml` files to populate the list of available themes and ensures that hardcoded fallback themes are always included.

**Parameters:**
- None

**Returns:**
None (void function).

**Example:**
```rs
theme_manager.refresh();
// Now theme_manager.available_themes contains discovered themes plus fallbacks
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [new](new.md)
- [ThemeManager](ThemeManager.md)
- [set_theme](set_theme.md)
<!-- OMEN:SEE_ALSO:END -->
