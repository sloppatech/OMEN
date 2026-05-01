use super::*;
use crate::app_core::events::{AppEvent, SystemEvent, UIEvent};

#[test]
fn health_overlay_tab_and_scroll_are_sovereign() {
    let mut s = ArchonState::default();

    // Tab change resets scroll.
    s.apply(&AppEvent::UI(UIEvent::SetHealthScroll(10)));
    assert_eq!(s.health_overlay.scroll, 10);

    s.apply(&AppEvent::UI(UIEvent::HealthTabSet(2)));
    assert_eq!(s.health_overlay.tab_index(), 2);
    assert_eq!(s.health_overlay.scroll, 0);

    // Audit tail loaded populates state.
    let lines = vec![crate::app_core::health_logs::AuditLogLine {
        timestamp: "t".to_string(),
        category: "domain".to_string(),
        entry: "e".to_string(),
    }];
    s.apply(&AppEvent::System(SystemEvent::AuditTailLoaded {
        lines: lines.clone(),
    }));
    assert_eq!(s.health_overlay.audit_tail, lines);
    assert!(s.health_overlay.last_load_error.is_none());
}
