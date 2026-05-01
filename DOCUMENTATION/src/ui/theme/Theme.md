## Theme

**Syntax:**
```rs
pub struct Theme {
    pub name: String,
    pub bg: String,
    pub fg: String,
    pub border_active: String,
    pub border_inactive: String,
    pub status_bg: String,
    pub status_fg: String,
    pub status_online: String,
    pub status_offline: String,
    pub menu_bg: String,
    pub menu_fg: String,
    pub menu_highlight_bg: String,
    pub menu_highlight_fg: String,
    pub popup_bg: String,
    pub popup_fg: String,
    pub syntax_keyword: String,
    pub syntax_string: String,
    pub syntax_comment: String,
    pub syntax_header: String,
    pub user_msg_bg: String,
    pub assistant_msg_bg: String,
}
```

**Description:**
Defines the color palette and naming for a UI theme. Each field corresponds to a specific visual element, with default values applied to message backgrounds if left empty.

**Parameters:**
- `name` — The identifier or display name of the theme.
- `bg`, `fg` — Global background and foreground colors.
- `border_active`, `border_inactive` — Colors for active and inactive UI borders.
- `status_bg`, `status_fg` — Background and foreground for status indicators.
- `status_online`, `status_offline` — Specific colors for online and offline states.
- `menu_bg`, `menu_fg` — Colors for the main menu elements.
- `menu_highlight_bg`, `menu_highlight_fg` — Colors for selected or highlighted menu items.
- `popup_bg`, `popup_fg` — Background and foreground for pop-up windows.
- `syntax_keyword`, `syntax_string`, `syntax_comment`, `syntax_header` — Colors for code syntax highlighting components.
- `user_msg_bg`, `assistant_msg_bg` — Backgrounds for user and assistant message blocks; empty strings imply the terminal default.

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [border_active](border_active.md)
- [border_inactive](border_inactive.md)
- [user_msg_bg](user_msg_bg.md)
- [assistant_msg_bg](assistant_msg_bg.md)
- [ThemeKind](ThemeKind.md)
- [parse_color](parse_color.md)
- [load_from_dir](load_from_dir.md)
- [load](load.md)
<!-- OMEN:SEE_ALSO:END -->
