## context_explain_prefers_session_pointer_when_present

**Syntax:**
```rs
async fn context_explain_prefers_session_pointer_when_present() -> ()
```

**Description:**
Verifies that the `ContextExplainTool` prioritizes loading a specific session's plan when a per-session pointer file (`.omen_last_scp_<session_id>.json`) exists. It ensures the tool correctly retrieves and reports the associated SCP hash, query representation, and plan items for the active session ID.

**Parameters:**
None (This is an integration test function).

**Example:**
```rs
// Minimal usage logic extracted from the test:
let sid = "session-123";
let tool = ContextExplainTool;
let output = tool.execute(
    serde_json::json!({ "__omen_session_id": sid, "max_lines": 120 }),
    &security_config,
    &config
).await?;

// Expected assertions:
assert!(output.contains("Session: session-123"));
assert!(output.contains("Last SCP: deadbeef"));
```
