## set_models

**Syntax:**
```rs
pub fn set_models(&mut self, models: &[String], current_model: &str, current_reasoning: bool)
```

**Description:**
Updates the "Model" menu item in the UI by refreshing its list with available models and adjusting the "Reasoning Mode" label based on the current state. It preserves a static separator line above the model options.

**Parameters:**
- `models` — A slice of strings containing the names of all available models to display.
- `current_model` — The string identifier of the currently selected model (marked with a bullet point in the UI).
- `current_reasoning` — A boolean indicating if reasoning mode is active; determines whether "X" or a space appears next to the Reasoning label.

**Example:**
```rs
// Updates the Model menu with two models, where "llama-v3" is selected and reasoning is on.
let mut menu_system = MenuSystem::new();
menu_system.set_models(
    &["llama-v3", "mistral-7b".to_string()],
    "llama-v3",
    true // current_reasoning
);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [MenuAction](MenuAction.md)
- [MenuItem](MenuItem.md)
- [fill_rect](fill_rect.md)
- [Menu](Menu.md)
- [MenuBar](MenuBar.md)
- [default_menus](default_menus.md)
- [set_themes](set_themes.md)
- [draw_bar](draw_bar.md)
<!-- OMEN:SEE_ALSO:END -->
