use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, SystemEvent};
use crate::app_core::interfaces::StorageRepo;
use crate::llm::Message;

#[tokio::test]
async fn test_create_session_publishes_event() {
    let (bus, event_bus, _, storage, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::CreateSession {
        name: "test-session".to_string(),
        model: "test-model".to_string(),
    })
    .await
    .unwrap();

    let sessions = storage.sessions.lock().unwrap();
    assert_eq!(sessions.len(), 1);

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::SessionStarted(id)) => assert!(id.starts_with("sess-")),
        _ => panic!("Expected SessionStarted event"),
    }
}

#[tokio::test]
async fn test_delete_session_succeeds() {
    let (bus, _, _, storage, _) = make_bus();

    bus.execute(AgentCommand::CreateSession {
        name: "to-delete".to_string(),
        model: "m".to_string(),
    })
    .await
    .unwrap();

    bus.execute(AgentCommand::DeleteSession {
        session_id: "sess-to-delete".to_string(),
    })
    .await
    .unwrap();

    let sessions = storage.sessions.lock().unwrap();
    assert!(sessions.is_empty());
}

#[tokio::test]
async fn test_list_sessions_publishes_event() {
    let (bus, event_bus, _, storage, _) = make_bus();
    let mut rx = event_bus.subscribe();

    let sid_a = storage.create_session("A", "m").await.unwrap();
    let _sid_b = storage.create_session("B", "m").await.unwrap();

    bus.execute(AgentCommand::ListSessions {
        exclude_session_id: Some(sid_a),
    })
    .await
    .unwrap();

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::SessionsListed(list)) => {
            assert_eq!(list.len(), 1);
            assert_eq!(list[0].id, "sess-B");
        }
        _ => panic!("Expected SessionsListed event"),
    }
}

#[tokio::test]
async fn test_load_session_publishes_history_loaded() {
    let (bus, event_bus, _, storage, _) = make_bus();
    let mut rx = event_bus.subscribe();

    let sid = storage.create_session("S", "m").await.unwrap();
    storage
        .save_message(
            &sid,
            &Message {
                role: "user".into(),
                content: "hi".into(),
                name: None,
                tool_calls: None,
                tool_call_id: None,
            },
        )
        .await
        .unwrap();

    bus.execute(AgentCommand::LoadSession {
        session_id: sid.clone(),
    })
    .await
    .unwrap();

    let e1 = rx.try_recv().unwrap();
    let e2 = rx.try_recv().unwrap();
    assert!(matches!(e1, AppEvent::System(SystemEvent::SessionStarted(id)) if id == sid));
    assert!(
        matches!(e2, AppEvent::UI(crate::app_core::events::UIEvent::HistoryLoaded(h)) if h.iter().any(|m| m.content == "hi"))
    );
}

#[tokio::test]
async fn test_save_message_publishes_event() {
    let (bus, event_bus, _, storage, _) = make_bus();
    let mut rx = event_bus.subscribe();

    let msg = Message {
        role: "user".to_string(),
        content: "hello".to_string(),
        tool_calls: None,
        tool_call_id: None,
        name: None,
    };

    bus.execute(AgentCommand::SaveMessage {
        session_id: "sess-1".to_string(),
        msg,
    })
    .await
    .unwrap();

    let messages = storage.messages.lock().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].0, "sess-1");
    assert_eq!(messages[0].1, "hello");

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::MessageSaved { session_id }) => {
            assert_eq!(session_id, "sess-1")
        }
        _ => panic!("Expected MessageSaved event"),
    }
}
