## sys

**Syntax:**
```rs
sys(content: &str): Message
```

**Description:**
Creates a standardized `Message` object designated as the system message, typically used to provide global instructions or context to an AI model.

**Parameters:**
- `content` — The string content that defines the role or initial state of the system message.

**Returns:**
A fully constructed `Message` struct with the role set to "system".

**Example:**
```rs
// Set up initial instructions for a chat session
let system_message = sys("You are a helpful assistant specializing in Delphi programming.");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [inject_if_missing](inject_if_missing.md)
- [build_section](build_section.md)
- [build_body](build_body.md)
- [short_hash](short_hash.md)
- [cfg](cfg.md)
- [no_injection_when_disabled](no_injection_when_disabled.md)
- [no_injection_when_mode_off](no_injection_when_mode_off.md)
- [injects_when_enabled_calibrated](injects_when_enabled_calibrated.md)
<!-- OMEN:SEE_ALSO:END -->
