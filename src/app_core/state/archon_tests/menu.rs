use super::*;

#[test]
fn menu_state_is_sovereign() {
    let mut s = ArchonState::default();
    s.apply(&AppEvent::UI(UIEvent::MenuOpened));
    assert!(s.menu_is_open);
    assert_eq!(s.menu_active, Some(0));
    assert_eq!(s.menu_item, 0);

    s.apply(&AppEvent::UI(UIEvent::MenuNextItem));
    assert_eq!(s.menu_item, 1);

    s.apply(&AppEvent::UI(UIEvent::MenuNextMenu));
    assert_eq!(s.menu_active, Some(1));
    assert_eq!(s.menu_item, 0);

    s.apply(&AppEvent::UI(UIEvent::MenuClosed));
    assert!(!s.menu_is_open);
    assert_eq!(s.menu_active, None);
}
