## health_overlay_tab_and_scroll_are_sovereign

**Syntax:**
```rs
fn health_overlay_tab_and_scroll_are_sovereign() -> ()
```

**Description:**
Verifies that switching the health tab resets the scroll position to zero and confirms that loading an audit tail correctly populates state without errors.

**Parameters:**
None.

**Returns:**
This function performs assertions and returns nothing (`()`).

**Example:**
```rs
// This is a unit test verifying sovereign behavior of the health overlay state.
fn test_health_overlay_sovereignty() {
    let mut s = ArchonState::default();
    
    // Simulate setting scroll then switching tabs to verify reset.
    s.apply(&AppEvent::UI(UIEvent::SetHealthScroll(10)));
    s.apply(&AppEvent::UI(UIEvent::HealthTabSet(2)));
    
    // Verify scroll was reset and tab index updated.
    assert_eq!(s.health_overlay.tab_index(), 2);
    assert_eq!(s.health_overlay.scroll, 0);
}
```
