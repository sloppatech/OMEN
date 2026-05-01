## reset_with_baseline

**Syntax:**
```rs
pub fn reset_with_baseline(&mut self, baseline: StorageConfig, config: Config)
```

**Description:**  
Resets the current configuration state and establishes a new baseline storage along with an original configuration snapshot for restoration purposes.

**Parameters:**
- `baseline` — The StorageConfig to set as the new reference baseline.
- `config` — The Config instance to store as the original for potential future resets.

**Example:**
```rs
editor.reset_with_baseline(baseline_storage, current_config);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [reset](reset.md)
- [ConfigFocus](ConfigFocus.md)
- [ConfigFieldId](ConfigFieldId.md)
- [ConfigItemKind](ConfigItemKind.md)
- [ConfigItem](ConfigItem.md)
- [ConfigPicker](ConfigPicker.md)
- [ConfigEditorState](ConfigEditorState.md)
- [default](default.md)
<!-- OMEN:SEE_ALSO:END -->
