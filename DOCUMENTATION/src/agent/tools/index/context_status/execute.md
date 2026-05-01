## execute

**Syntax:**
```rs
async fn execute(&self, _args: serde_json::Value, _security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Calculates the current token usage percentage relative to the context window budget and returns a formatted status report. It includes warnings for high usage levels (75% or 90%) and details on available versus used tokens.

**Parameters:**
- `_args` — JSON arguments passed to the tool (unused in this implementation).
- `_security` — Reference to the security configuration (unused in this implementation).
- `config` — Reference to the application configuration containing LLM context limits and safety margins.

**Returns:**
A formatted string describing token usage statistics (Used, Budget, Available, Usage percentage) and a status label indicating whether the context is OK, MODERATE, WARNING, or CRITICAL.

**Example:**
```rs
// Assuming typical configuration values:
// max = 100000, margin = 5000, used = 85000
// Output would resemble:
/*
Context window status:

Used:       85000 tokens
Budget:     95000 tokens  (max 100000 - margin 5000)
Available:   10000 tokens
Usage:         89%

Status: MODERATE — roughly half the context is used.
*/
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ContextStatusTool](ContextStatusTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
