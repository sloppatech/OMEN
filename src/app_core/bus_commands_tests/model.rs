use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, SystemEvent};
use std::sync::atomic::Ordering;

#[tokio::test]
async fn test_load_model_publishes_event() {
    let (bus, event_bus, llm, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::LoadModel {
        model_id: "test-model".to_string(),
        context_length: Some(4096),
    })
    .await
    .unwrap();

    assert!(llm.loaded.load(Ordering::SeqCst));
    assert_eq!(llm.load_calls.load(Ordering::SeqCst), 1);

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::ModelLoadStarted { model_id }) => {
            assert_eq!(model_id, "test-model")
        }
        _ => panic!("Expected ModelLoadStarted event"),
    }
    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::ModelLoaded(name)) => assert_eq!(name, "test-model"),
        _ => panic!("Expected ModelLoaded event"),
    }
}

#[tokio::test]
async fn test_load_model_is_idempotent_when_already_loaded() {
    let (bus, event_bus, llm, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    llm.loaded.store(true, Ordering::SeqCst);
    *llm.last_model_id.lock().unwrap() = "mock-model".to_string();

    bus.execute(AgentCommand::LoadModel {
        model_id: "mock-model".to_string(),
        context_length: Some(4096),
    })
    .await
    .unwrap();

    assert_eq!(llm.load_calls.load(Ordering::SeqCst), 0);

    let event = rx.try_recv().unwrap();
    assert!(matches!(
        event,
        AppEvent::System(SystemEvent::ModelLoadStarted { .. })
    ));
    let event = rx.try_recv().unwrap();
    assert!(matches!(
        event,
        AppEvent::System(SystemEvent::NoticeIssued(_))
    ));
    let event = rx.try_recv().unwrap();
    assert!(matches!(
        event,
        AppEvent::System(SystemEvent::ModelLoaded(_))
    ));
}

#[tokio::test]
async fn test_load_model_dedupes_concurrent_requests() {
    let (bus, _event_bus, llm, _, _) = make_bus_with_delay(60, true);

    let bus1 = bus.clone();
    let bus2 = bus.clone();

    let t1 = tokio::spawn(async move {
        bus1.execute(AgentCommand::LoadModel {
            model_id: "mock-model".to_string(),
            context_length: Some(4096),
        })
        .await
    });
    tokio::task::yield_now().await;
    let t2 = tokio::spawn(async move {
        bus2.execute(AgentCommand::LoadModel {
            model_id: "mock-model".to_string(),
            context_length: Some(4096),
        })
        .await
    });

    let r1 = t1.await.unwrap();
    let r2 = t2.await.unwrap();
    assert!(r1.is_ok() && r2.is_ok());

    assert_eq!(llm.load_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn test_load_model_warns_when_inventory_does_not_show_loaded() {
    let (bus, event_bus, llm, _, _) = make_bus_with_delay(0, false);
    let mut rx = event_bus.subscribe();

    let res = bus
        .execute(AgentCommand::LoadModel {
            model_id: "mock-model".to_string(),
            context_length: Some(64000),
        })
        .await;
    assert!(res.is_err());
    assert_eq!(llm.load_calls.load(Ordering::SeqCst), 1);

    let e1 = rx.try_recv().unwrap();
    assert!(matches!(
        e1,
        AppEvent::System(SystemEvent::ModelLoadStarted { .. })
    ));
    let e2 = rx.try_recv().unwrap();
    assert!(matches!(e2, AppEvent::System(SystemEvent::NoticeIssued(_))));
    let e3 = rx.try_recv().unwrap();
    assert!(matches!(
        e3,
        AppEvent::System(SystemEvent::ModelLoadFailed { .. })
    ));
}

#[tokio::test]
async fn test_unload_model_publishes_event() {
    let (bus, event_bus, llm, _, _) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::UnloadModel {
        model_id: "test-model".to_string(),
    })
    .await
    .unwrap();

    assert!(!llm.loaded.load(Ordering::SeqCst));

    let event = rx.try_recv().unwrap();
    match event {
        AppEvent::System(SystemEvent::ModelUnloaded(name)) => assert_eq!(name, "test-model"),
        _ => panic!("Expected ModelUnloaded event"),
    }
}
