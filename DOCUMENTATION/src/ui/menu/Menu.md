## Menu

**Syntax:**
```rs
pub struct Menu {
    pub label: String,
    pub items: Vec<MenuItem>,
}
```

**Description:**
Represents a menu component containing a display label and a list of selectable menu items. Used for organizing UI controls into hierarchical menus.

**Fields:**
- `label` — Text displayed as the menu title or header
- `items` — Vector containing individual MenuItem entries in the menu

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuItem](MenuItem.md)
- [fill_rect](fill_rect.md)
- [MenuAction](MenuAction.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_models](set_models.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
