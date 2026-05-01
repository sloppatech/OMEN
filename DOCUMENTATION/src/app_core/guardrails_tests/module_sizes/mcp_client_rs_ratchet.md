## mcp_client_rs_ratchet

**Syntax:**
```rs
fn mcp_client_rs_ratchet()
```

**Description:**
Verifies that the source file `src/mcp/client.rs` has not exceeded its line-of-code limit of 536. If the current size exceeds this threshold, the function panics to enforce code extraction and maintain project modularity as per ADR 0008.

**Parameters:**
- None

**Returns:**
None (void function; panics on failure).

**Example:**
```rs
// Usage within a test suite or CI check
mcp_client_rs_ratchet();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [check_loc](check_loc.md)
- [phase5_designated_modules_stay_small](phase5_designated_modules_stay_small.md)
- [app_core_modules_stay_bounded](app_core_modules_stay_bounded.md)
- [agent_tool_modules_stay_bounded](agent_tool_modules_stay_bounded.md)
- [app_rs_ratchet](app_rs_ratchet.md)
- [app_draw_rs_ratchet](app_draw_rs_ratchet.md)
- [app_input_handlers_rs_ratchet](app_input_handlers_rs_ratchet.md)
<!-- OMEN:SEE_ALSO:END -->
