use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, SystemEvent};
use std::sync::atomic::Ordering;

#[tokio::test]
async fn test_index_codebase_publishes_events() {
    let (bus, event_bus, _, _, indexer) = make_bus();
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::IndexCodebase).await.unwrap();

    assert!(indexer.indexed.load(Ordering::SeqCst));

    let e1 = rx.try_recv().unwrap();
    let e2 = rx.try_recv().unwrap();
    assert!(matches!(e1, AppEvent::System(SystemEvent::IndexStarted)));
    assert!(matches!(e2, AppEvent::System(SystemEvent::IndexCompleted)));
}
