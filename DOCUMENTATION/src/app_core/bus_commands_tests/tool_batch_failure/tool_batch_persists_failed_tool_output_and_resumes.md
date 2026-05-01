## tool_batch_persists_failed_tool_output_and_resumes

**Description:**
This test verifies that the `CommandBus` correctly handles a batch containing failed tool calls by persisting error messages to storage and resuming execution once after the failure is processed. It confirms the batch state is cleaned up post-finalization while ensuring the specific "Error:" output from the failed tool is recorded in the message history.

**Parameters:**
- None (This is an asynchronous test function used for verification).

**Returns:**
None.

**Example:**
```rs
// Minimal usage pattern within a test suite:
async fn tool_batch_persists_failed_tool_output_and_resumes() {
    let (bus, event_bus, _llm, storage, _indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    // Setup session and batch configuration
    let cfg = Config::default();
    let session = Arc::new(tokio::sync::Mutex::new(crate::agent::session::Session::new(
        crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
        "sys".to_string(),
        bus.tools(),
        Arc::new(parking_lot::Mutex::new(None)),
        50,
    )));
    bus.set_session_async(session).await;

    // Trigger batch with a failing tool call
    let calls = vec![crate::agent::tools::ToolCall {
        name: "read_file".to_string(),
        arguments: serde_json::json!({"path": "__omen_definitely_missing__"}),
        id: "tc-1".to_string(),
    }];

    bus.execute(AgentCommand::BeginToolBatch {
        session_id: "s".to_string(),
        calls,
    })
    .await
    .unwrap();

    // Await resume event and verify persistence logic
    wait_for_event(&mut rx, Duration::from_millis(250), |e| {
        matches!(e, AppEvent::Domain(DomainEvent::ToolResumed { tool_name, .. }) if tool_name == "tool_batch")
    }).await;

    // Verify state cleanup and error logging
    let batches = bus.tool_batches.lock().await;
    assert!(batches.get("s").is_none());

    tokio::time::sleep(Duration::from_millis(10)).await;
    let msgs = storage.messages.lock().unwrap();
    assert!(msgs.iter().any(|(_, c)| c.contains("<tool_output>") && c.contains("Error:")));
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [wait_for_event](wait_for_event.md)
<!-- OMEN:SEE_ALSO:END -->
