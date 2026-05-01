## scp_list_prefers_db_inventory_when_present

**Syntax:**
```rs
async fn scp_list_prefers_db_inventory_when_present()
```

**Description:**
Test function verifying that SCP list operations prefer database inventory when available. The output prefix indicates whether the inventory source is from the database.

**Parameters:**
None (test helper)

**Returns:**
None (unit test assertion)

**Example:**
```rs
// Verify DB-backed inventory is preferred
let out = ScpListTool.execute(params, security, &cfg).await;
assert!(out.starts_with("SCP list (db):")); // indicates DB source used
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [context_explain_prefers_db_last_scp_when_present](context_explain_prefers_db_last_scp_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
