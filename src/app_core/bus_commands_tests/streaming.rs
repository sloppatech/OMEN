use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, DomainEvent, SystemEvent};
use crate::llm::Message;

#[tokio::test]
async fn test_cancel_generation_publishes_event() {
    let (bus, event_bus, _, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::CancelGeneration).await.unwrap();

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::Domain(DomainEvent::ErrorOccurred(msg)) => assert!(msg.contains("cancelled")),
        _ => panic!("Expected ErrorOccurred event"),
    }
}

#[tokio::test]
async fn test_complete_chat_streams_and_publishes() {
    let (bus, event_bus, _, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::CompleteChat {
        messages: vec![Message {
            role: "user".to_string(),
            content: "hi".to_string(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }],
        tools: vec![],
    })
    .await
    .unwrap();

    let mut events = Vec::new();
    while let Ok(e) = rx.try_recv() {
        events.push(e);
    }

    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::Domain(DomainEvent::MessageChunk(_)))));
    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::Domain(DomainEvent::MessageDone(_)))));
    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::Domain(DomainEvent::AgentTurnComplete))));
}

#[tokio::test]
async fn test_full_event_command_state_cycle() {
    let (bus, event_bus, _, storage, indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::CreateSession {
        name: "cycle-test".to_string(),
        model: "mock".to_string(),
    })
    .await
    .unwrap();

    let sessions = storage.sessions.lock().unwrap();
    assert_eq!(sessions.len(), 1);
    drop(sessions);

    let msg = Message {
        role: "user".to_string(),
        content: "hello".to_string(),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    };
    bus.execute(AgentCommand::SaveMessage {
        session_id: "sess-cycle-test".to_string(),
        msg,
    })
    .await
    .unwrap();

    let messages = storage.messages.lock().unwrap();
    assert_eq!(messages.len(), 1);

    bus.execute(AgentCommand::IndexCodebase).await.unwrap();
    assert!(indexer.indexed.load(std::sync::atomic::Ordering::SeqCst));

    let mut events = Vec::new();
    while let Ok(e) = rx.try_recv() {
        events.push(e);
    }

    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::System(SystemEvent::SessionStarted(_)))));
    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::System(SystemEvent::MessageSaved { .. }))));
    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::System(SystemEvent::IndexStarted))));
    assert!(events
        .iter()
        .any(|e| matches!(e, AppEvent::System(SystemEvent::IndexCompleted))));
}
