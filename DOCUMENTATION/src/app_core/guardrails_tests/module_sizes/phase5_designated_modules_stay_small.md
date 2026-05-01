## phase5_designated_modules_stay_small

**Syntax:**
```rs
fn phase5_designated_modules_stay_small()
```

**Description:**
Verifies that designated Phase 5 self-modification surfaces remain within specified line count limits (650 for tools, 850 for inventory) to ensure they stay surgical and safe for editing. Panics if any module exceeds these thresholds.

**Example:**
```rs
// Called automatically during test execution to enforce guardrails
phase5_designated_modules_stay_small(); 
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
- [app_memory_context_rs_ratchet](app_memory_context_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
