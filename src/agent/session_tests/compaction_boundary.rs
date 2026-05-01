use super::*;

fn make_session() -> Session {
    let cfg = crate::config::Config::default();
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        Arc::new(parking_lot::Mutex::new(None)),
        None,
    ));
    Session::new(
        crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
        "sys".to_string(),
        tools,
        Arc::new(parking_lot::Mutex::new(None)),
        50,
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    )
}

#[test]
fn records_file_activity_deduped() {
    let mut s = make_session();
    s.record_file_read("src/a.rs");
    s.record_file_read("src/a.rs");
    s.record_file_read("src/b.rs");
    s.record_file_modified("src/a.rs");
    s.record_file_modified("src/a.rs");

    assert_eq!(s.files_read_since_compaction, vec!["src/a.rs", "src/b.rs"]);
    assert_eq!(s.files_modified_since_compaction, vec!["src/a.rs"]);
}

#[test]
fn strip_context_boundary_removes_block() {
    let summary = "## Goal\nx\n\n## Progress\ny\n\n## Context boundary (files active before summary)\nRead: a\nModified: b\n";
    assert_eq!(
        Session::strip_context_boundary(summary),
        "## Goal\nx\n\n## Progress\ny"
    );
}

#[test]
fn keep_recent_cut_index_prefers_user_boundary() {
    let mut s = make_session();
    s.history = vec![
        Message {
            role: "system".into(),
            content: "sys".into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
        Message {
            role: "user".into(),
            content: "turn1".into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
        Message {
            role: "assistant".into(),
            content: "ok".into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
        Message {
            role: "user".into(),
            content: "turn2".into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
        Message {
            role: "assistant".into(),
            content: "reply2".into(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        },
    ];

    let t_user2 = Session::estimate_message_tokens(&s.history[3]);
    let t_assistant2 = Session::estimate_message_tokens(&s.history[4]);
    let keep_recent = (t_user2 + t_assistant2).saturating_sub(1);

    let cut = s.keep_recent_cut_index(keep_recent, 1);
    assert_eq!(cut, 3);
}
