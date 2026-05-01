use super::*;

#[test]
fn model_prompt_is_sovereign() {
    let mut s = ArchonState::default();
    s.apply(&AppEvent::UI(UIEvent::ModelPromptPresented(
        "m".to_string(),
    )));
    assert_eq!(s.pending_model_change.as_deref(), Some("m"));
    assert_eq!(s.model_unload_confirm_index, 0);

    s.apply(&AppEvent::UI(UIEvent::ModelPromptIndexSet(1)));
    assert_eq!(s.model_unload_confirm_index, 1);

    s.apply(&AppEvent::UI(UIEvent::ModelPromptDeclined));
    assert!(s.pending_model_change.is_none());
    assert!(s.model_declined_load);
    assert_eq!(s.model_unload_confirm_index, 0);
}
