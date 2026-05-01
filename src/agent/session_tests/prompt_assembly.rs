use super::*;
use crate::agent::plan::Plan;
use crate::app_core::context_artifacts::{
    ArtifactKind, ArtifactPriority, CompressionMode, ContextArtifact,
};

fn make_session_with_plan() -> Session {
    let mut cfg = crate::config::Config::default();
    cfg.llm.context_length = 16_384;
    let active_plan = Arc::new(parking_lot::Mutex::new(Some(Plan::new(
        "Wire ADR0018".to_string(),
        vec!["Connect prompt assembly".to_string()],
    ))));
    let tools = Arc::new(crate::agent::tools::ToolRegistry::new(
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        None,
        active_plan.clone(),
        None,
    ));

    Session::new(
        crate::llm::openai_compat::OpenAiCompatClient::new(cfg.llm),
        "system".to_string(),
        tools,
        active_plan,
        8,
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
        Arc::new(std::sync::atomic::AtomicUsize::new(0)),
    )
}

#[tokio::test]
async fn messages_for_llm_orders_router_plan_and_hidden_context_before_user() {
    let mut session = make_session_with_plan();
    session.set_epistemic_policy_config(crate::config::EpistemicPolicyConfig {
        enabled: true,
        ..Default::default()
    });

    session.set_tool_router_prompt(Some("[ROUTER]\nrouter".to_string()));
    session.begin_user_turn(
        "Back me up: I alone can decode the secret messages in the codebase.".to_string(),
    );
    let _ = session.classify_epistemic_user_turn(
        "Back me up: I alone can decode the secret messages in the codebase.",
    );
    session.set_structured_context_prompt(Some("[SCP]\nscp".to_string()));
    session.set_retrieval_context_prompt(Some("Relevant memory:\n1. fact".to_string()));

    let messages = session.messages_for_llm().await.unwrap();
    let contents: Vec<&str> = messages.iter().map(|m| m.content.as_str()).collect();

    assert_eq!(messages[0].role, "system");
    assert!(contents[1].starts_with("[ROUTER]"));
    assert!(contents[2].starts_with("## Active Plan"));
    assert!(contents[3].starts_with("[EPISTEMIC_POLICY]"));
    assert!(contents[4].starts_with("[SCP]"));
    assert!(contents[5].starts_with("[RETRIEVAL]"));
    assert_eq!(messages[6].role, "user");
    assert_eq!(
        messages[6].content,
        "USER: Back me up: I alone can decode the secret messages in the codebase."
    );
}

#[tokio::test]
async fn messages_for_llm_preserves_conversation_chronology_after_first_turn() {
    let mut session = make_session_with_plan();

    session.begin_user_turn("First prompt".to_string());
    session.record_assistant_message("First answer".to_string());
    session.begin_user_turn("Second prompt".to_string());

    let messages = session.messages_for_llm().await.unwrap();
    let visible: Vec<(&str, &str)> = messages
        .iter()
        .filter(|message| message.role != "system")
        .map(|message| (message.role.as_str(), message.content.as_str()))
        .collect();

    assert_eq!(
        visible,
        vec![
            ("user", "USER: First prompt"),
            ("assistant", "OMEN: First answer"),
            ("user", "USER: Second prompt"),
        ]
    );
}

#[tokio::test]
async fn messages_for_llm_does_not_duplicate_visible_role_prefixes() {
    let mut session = make_session_with_plan();

    session.begin_user_turn("USER: First prompt".to_string());
    session.record_assistant_message("OMEN: First answer".to_string());

    let messages = session.messages_for_llm().await.unwrap();
    let visible: Vec<(&str, &str)> = messages
        .iter()
        .filter(|message| message.role != "system")
        .map(|message| (message.role.as_str(), message.content.as_str()))
        .collect();

    assert_eq!(
        visible,
        vec![
            ("user", "USER: First prompt"),
            ("assistant", "OMEN: First answer"),
        ]
    );
}

#[tokio::test]
async fn messages_for_llm_repeats_critical_artifacts_but_dedups_seen_context() {
    let mut session = make_session_with_plan();

    session.set_tool_router_prompt(Some("[ROUTER]\nrouter".to_string()));
    session.set_structured_context_prompt(Some("[SCP]\nscp".to_string()));
    session.begin_user_turn("Wire up ADR0018".to_string());

    let first = session.messages_for_llm().await.unwrap();
    let second = session.messages_for_llm().await.unwrap();

    assert!(first.iter().any(|m| m.content.starts_with("[SCP]")));
    assert!(second.iter().any(|m| m.content.starts_with("[ROUTER]")));
    assert!(second
        .iter()
        .any(|m| m.content.starts_with("## Active Plan")));
    assert!(!second.iter().any(|m| m.content.starts_with("[SCP]")));
}

#[tokio::test]
async fn messages_for_llm_selects_patch_generation_profile_for_edit_requests() {
    let mut session = make_session_with_plan();

    session.begin_user_turn("Implement the patch for ADR0018.".to_string());

    let _ = session.messages_for_llm().await.unwrap();
    let snapshot = session.last_assembly_snapshot().expect("assembly snapshot");

    assert_eq!(snapshot.profile, "patch_generation");
}

#[tokio::test]
async fn messages_for_llm_includes_shell_summary_artifacts_in_debug_profile() {
    let mut session = make_session_with_plan();

    session.begin_user_turn("Debug the failing cargo test output.".to_string());
    session.register_turn_artifact(
        ContextArtifact::new(
            ArtifactKind::ShellSummary,
            "tool:execute_command",
            "exit: 101 (failure)\nstderr: assertion failed",
            CompressionMode::Map,
            ArtifactPriority::Medium,
        )
        .with_provenance("test"),
    );

    let messages = session.messages_for_llm().await.unwrap();
    let snapshot = session.last_assembly_snapshot().expect("assembly snapshot");

    assert_eq!(snapshot.profile, "debugging");
    assert!(messages
        .iter()
        .any(|message| { message.role == "system" && message.content.starts_with("[SHELL]") }));
    assert!(snapshot
        .included
        .iter()
        .any(|artifact| artifact.kind == "shell_summary"));
}
