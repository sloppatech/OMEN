# OMEN Theme Reference

This file explains the theme format OMEN expects.

Use it as a prompt/reference for Gemma so it can generate a `.toml` theme file that you can place into your OMEN config `themes/` directory.

## Where Theme Files Go

Theme files should be saved as:

```text
themes/<ThemeName>.toml
```

Examples:

```text
themes/CorporateAmber.toml
themes/IbmBlue.toml
themes/MyNewTheme.toml
```

In OMEN config, the theme name is the filename without `.toml`.

## Theme Schema

A valid theme TOML file must define these fields:

```toml
name = "My New Theme"

bg = "black"
fg = "white"

border_active = "cyan"
border_inactive = "darkgray"

status_bg = "white"
status_fg = "black"
status_online = "green"
status_offline = "red"

menu_bg = "white"
menu_fg = "black"
menu_highlight_bg = "cyan"
menu_highlight_fg = "black"

popup_bg = "235"
popup_fg = "white"
dropdown_item_fg = "white"

syntax_keyword = "yellow"
syntax_string = "green"
syntax_comment = "darkgray"
syntax_header = "cyan"

user_msg_bg = "237"
assistant_msg_bg = "235"
```

## Field Meanings

- `name`: Human-facing theme name.
- `bg`: Global application background.
- `fg`: Default foreground text color.
- `border_active`: Border color for the currently focused pane.
- `border_inactive`: Border color for unfocused panes.
- `status_bg`: Status bar background.
- `status_fg`: Status bar foreground text.
- `status_online`: Accent for healthy/online/success states.
- `status_offline`: Accent for offline/error/failure states.
- `menu_bg`: Top menu bar background.
- `menu_fg`: Top menu bar foreground text.
- `menu_highlight_bg`: Background for the selected menu item.
- `menu_highlight_fg`: Foreground for the selected menu item.
- `popup_bg`: Background for popups, dropdowns, and modal surfaces.
- `popup_fg`: Foreground for popups, dropdowns, and modal surfaces.
- `dropdown_item_fg`: Foreground for unselected dropdown/menu/list items. If omitted, OMEN falls back to `popup_fg`.
- `syntax_keyword`: Syntax color for keywords and strong accents.
- `syntax_string`: Syntax color for strings and inline-code emphasis.
- `syntax_comment`: Syntax color for comments and muted secondary code text.
- `syntax_header`: Syntax/header accent color. Also used for OMEN-oriented heading accents.
- `user_msg_bg`: Background for user-authored chat blocks.
- `assistant_msg_bg`: Background for machine-generated / OMEN chat blocks.

## Color Formats

Each value must be a string.

Accepted formats:

- Named ANSI colors:
  - `"black"`
  - `"red"`
  - `"green"`
  - `"yellow"`
  - `"blue"`
  - `"magenta"`
  - `"cyan"`
  - `"white"`
  - `"gray"`
  - `"darkgray"`
- 256-color indexes as strings:
  - `"235"`
  - `"214"`
  - `"33"`
- RGB strings:
  - `"rgb(12, 18, 28)"`
- Hex strings:
  - `"#1E2A36"`

## Design Guidance

- Keep `fg` highly readable against `bg`.
- Make `border_active` more visible than `border_inactive`.
- Make menu highlight colors obviously selected.
- Keep popup colors legible and consistent with the rest of the palette.
- Use `dropdown_item_fg` when popup body text and selectable menu-item text need different contrast treatment.
- Make `syntax_keyword` and `syntax_header` visibly distinct from plain text.
- `user_msg_bg` and `assistant_msg_bg` must be visibly different.
- A good default is:
  - user background slightly lighter or more tinted
  - assistant/OMEN background slightly darker or more neutral
- Avoid making both message backgrounds the same black/near-black.

## Current Chat Meaning

These two fields matter for the chat transcript:

- `user_msg_bg`: "User input"
- `assistant_msg_bg`: "Machine generated" / "OMEN"

If you want strong chat differentiation, focus on those two values first.

## Copy-Paste Prompt For Gemma

You can give Gemma this prompt:

````text
Create a TOML theme for OMEN using this exact schema:

name
bg
fg
border_active
border_inactive
status_bg
status_fg
status_online
status_offline
menu_bg
menu_fg
menu_highlight_bg
menu_highlight_fg
popup_bg
popup_fg
dropdown_item_fg
syntax_keyword
syntax_string
syntax_comment
syntax_header
user_msg_bg
assistant_msg_bg

Requirements:
- Output TOML only.
- Every value must be a string.
- Valid color formats are named ANSI colors, 256-color indexes as strings, rgb(r, g, b), or #RRGGBB.
- `dropdown_item_fg` controls the text color for unselected dropdown/menu entries.
- `user_msg_bg` is the backdrop for user input messages.
- `assistant_msg_bg` is the backdrop for machine-generated / OMEN messages.
- Those two background values must be visibly distinct.
- Keep strong text/background contrast.
- Make menu highlight colors obviously selected.
- Make border_active clearer than border_inactive.
````

## Example Theme Direction

If you want Gemma to make something with a specific look, append a style direction like:

```text
Style direction:
- industrial amber terminal
- muted graphite background
- cyan active focus
- warm amber menu highlight
- light gray user chat blocks
- darker charcoal OMEN chat blocks
```

Or:

```text
Style direction:
- deep ocean blue
- pale steel text
- bright teal focused borders
- cool blue user blocks
- darker navy OMEN blocks
```

## Practical Use

Workflow:

1. Give Gemma this Markdown file or paste the prompt section.
2. Ask it to output TOML only.
3. Save the result as `themes/<Name>.toml`.
4. Select that theme in OMEN.
