## config_field_help

**Syntax:**
```rs
pub fn config_field_help(
    field: crate::app_core::state::config_editor::ConfigFieldId,
) -> (&'static str, &'static str);
```

**Description:**
Returns a tuple containing the user-facing description and interaction instructions for a specific configuration field. This helper is used by the UI to display context-sensitive help when editing settings.

**Parameters:**
- `field` — The identifier of the configuration setting (e.g., `LlmModel`, `UiTheme`) to retrieve help text for.

**Returns:**
A tuple where:
1. The first element (`&'static str`) is a concise description of what the field controls.
2. The second element (`&'static str`) describes how to interact with or modify the field (e.g., "Enter: edit", "Space/Enter: toggle").

**Example:**
```rs
// Usage within an editor loop
let (desc, instruction) = config_field_help(ConfigFieldId::LlmTemperature);
println!("{} | {}", desc, instruction);
// Output: Sampling temperature for the model... | Enter: edit number (e.g. 0.2–1.0).
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [draw_config_buttons](draw_config_buttons.md)
- [config_is_multiline](config_is_multiline.md)
- [ConfigEditorDrawState](ConfigEditorDrawState.md)
- [draw_config_editor](draw_config_editor.md)
- [ConfigDetailDrawState](ConfigDetailDrawState.md)
- [draw_config_detail](draw_config_detail.md)
- [ConfigListDrawState](ConfigListDrawState.md)
- [draw_config_list](draw_config_list.md)
<!-- OMEN:SEE_ALSO:END -->
