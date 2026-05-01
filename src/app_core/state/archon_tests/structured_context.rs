use super::*;
use crate::app_core::events::{AppEvent, SystemEvent};

#[test]
fn structured_context_injected_is_recorded() {
    let mut s = ArchonState::default();
    s.apply(&AppEvent::System(SystemEvent::StructuredContextInjected {
        scp_hash: "abc123".to_string(),
        file_count: 7,
        representation: "code".to_string(),
        supplement_blocks: 2,
        source: "context_pipeline".to_string(),
    }));

    let scp = s
        .last_structured_context
        .expect("expected structured context");
    assert_eq!(scp.scp_hash, "abc123");
    assert_eq!(scp.file_count, 7);
    assert_eq!(scp.representation, "code");
    assert_eq!(scp.supplement_blocks, 2);
}
