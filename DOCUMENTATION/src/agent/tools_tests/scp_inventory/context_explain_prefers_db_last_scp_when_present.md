## context_explain_prefers_db_last_scp_when_present

**Syntax:**
```rs
async fn context_explain_prefers_db_last_scp_when_present()
```

**Description:**
This test verifies that the `ContextExplainTool` correctly prioritizes and retrieves the last Session Control Point (SCP) information stored in a SQLite database when available. It ensures the tool's output accurately reflects session details, SCP hashes, and file paths retrieved from the local storage backend.

**Parameters:**
None (this is an asynchronous test function).

**Returns:**
N/A (this is a test function returning `()` on success or panicking via `unwrap`/`assert!`).

**Example:**
```rs
// Minimal usage example showing how the underlying tool behaves with DB data
let tmp_db = std::env::temp_dir().join("test_ctx.db");
std::fs::create_dir_all(&tmp_db.parent().unwrap()).unwrap();

// 1. Set up config and DB
let mut cfg = Config::default();
cfg.storage.backend = crate::config::StorageBackend::Sqlite;
cfg.storage.sqlite.path = Some(tmp_db.to_string_lossy().to_string());

// 2. Inject a known SessionLastScp into the database
crate::app_core::scp_inventory::sqlite_set_session_last_scp(
    &tmp_db,
    &crate::app_core::scp_inventory::SessionLastScp {
        session_id: "test-sess".to_string(),
        scp_hash: "hash-123".to_string(),
        updated_at_rfc3339: chrono::Utc::now().to_rfc3339(),
        representation: "code".to_string(),
        file_count: 1,
        supplement_blocks: 0,
        plan_json: r#"{"version":1,"scp_hash":"hash-123","items":[{"path":"src/main.rs"}]}"#.to_string(),
    },
).unwrap();

// 3. Execute the tool; it should return data derived from the DB above
let tool = ContextExplainTool;
let sec = permissive_security();
let out = tool.execute(serde_json::json!({ "session_id": "test-sess" }), &sec, &cfg).await.unwrap();

// 4. Verify output contains injected values
assert!(out.contains("Session: test-sess"));
assert!(out.contains("Last SCP: hash-123"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [permissive_security](permissive_security.md)
- [scp_list_prefers_db_inventory_when_present](scp_list_prefers_db_inventory_when_present.md)
<!-- OMEN:SEE_ALSO:END -->
