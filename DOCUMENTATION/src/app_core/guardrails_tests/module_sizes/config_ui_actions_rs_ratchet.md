## config_ui_actions_rs_ratchet

**Syntax:**
```rs
fn config_ui_actions_rs_ratchet()
```

**Description:**
Enforces a maximum size threshold (ratchet) for the `src/app/config_ui/actions.rs` file to prevent unbounded growth of configuration action handlers.

**Example:**
```rs
#[test]
fn test_ui_actions_limit() {
    config_ui_actions_rs_ratchet();
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [ratchet_warn](ratchet_warn.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
