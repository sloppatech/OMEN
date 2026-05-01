## exp001_menu_toggle_eval_nonblocking

**Syntax:**
```rs
fn exp001_menu_toggle_eval_nonblocking();
```

**Description:**
Runs the non-blocking evaluation harness for the `Exp001MenuToggle` invariant, printing failures to stderr without halting execution by default. It enforces a build failure via panic only when the environment variable `OMEN_STRICT_EVALS` is set to `"1"`.

**Parameters:**
- None.

**Returns:**
None (void function).

**Example:**
```rs
// Default mode: logs failures but continues execution
exp001_menu_toggle_eval_nonblocking();

// Strict mode: panic on failure (requires environment variable)
std::env::set_var("OMEN_STRICT_EVALS", "1");
exp001_menu_toggle_eval_nonblocking();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [security_menu_labels_reflect_security_config_on_update_menu_state](security_menu_labels_reflect_security_config_on_update_menu_state.md)
<!-- OMEN:SEE_ALSO:END -->
