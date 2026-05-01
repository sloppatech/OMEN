use super::*;

#[test]
fn retrieval_context_is_hidden_in_system_messages_and_replaced_per_turn() {
    let cfg = crate::config::Config::default();
    let active_plan = std::sync::Arc::new(parking_lot::Mutex::new(None));
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        active_plan.clone(),
        None,
    ));
    let mut session = Session::new(
        crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm.clone()),
        "system".to_string(),
        tools,
        active_plan,
        8,
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    );

    session.set_tool_router_prompt(Some("[ROUTER]\nrouter".to_string()));
    session.set_structured_context_prompt(Some("[SCP]\nscp".to_string()));
    session.set_retrieval_context_prompt(Some(
        "Relevant past context (vector search):\n1. snippet".to_string(),
    ));

    assert_eq!(session.history.len(), 4);
    assert_eq!(session.history[3].role, "system");
    assert!(session.history[3].content.starts_with("[RETRIEVAL]"));
    assert!(session.history[3].content.contains("<retrieval_context>"));

    session.set_retrieval_context_prompt(Some("Relevant memory:\n1. fact".to_string()));

    let retrieval_msgs = session
        .history
        .iter()
        .filter(|m| m.role == "system" && m.content.starts_with("[RETRIEVAL]"))
        .collect::<Vec<_>>();
    assert_eq!(retrieval_msgs.len(), 1);
    assert!(retrieval_msgs[0].content.contains("Relevant memory:"));
    assert!(!retrieval_msgs[0]
        .content
        .contains("Relevant past context (vector search):"));
}
