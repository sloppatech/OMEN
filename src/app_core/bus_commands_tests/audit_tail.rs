use super::support::*;
use crate::app_core::commands::AgentCommand;
use crate::app_core::events::{AppEvent, SystemEvent};

#[tokio::test]
async fn load_audit_tail_publishes_audit_tail_loaded_event() {
    let lines = vec![
        crate::app_core::health_logs::AuditLogLine {
            timestamp: "t1".to_string(),
            category: "domain".to_string(),
            entry: "e1".to_string(),
        },
        crate::app_core::health_logs::AuditLogLine {
            timestamp: "t2".to_string(),
            category: "system".to_string(),
            entry: "e2".to_string(),
        },
    ];

    let (bus, event_bus, _llm, _storage, _indexer, _health) =
        make_bus_with_health_logs(lines.clone());
    let mut rx = event_bus.subscribe();

    bus.execute(AgentCommand::LoadAuditTail { max_lines: 200 })
        .await
        .unwrap();

    let e = rx.try_recv().unwrap();
    assert!(matches!(
        e,
        AppEvent::System(SystemEvent::AuditTailLoaded { ref lines }) if lines.len() == 2
    ));
}
