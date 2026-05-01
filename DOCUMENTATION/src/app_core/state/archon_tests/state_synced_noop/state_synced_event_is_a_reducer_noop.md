## state_synced_event_is_a_reducer_noop

**Syntax:**
```rs
fn state_synced_event_is_a_reducer_noop()
```

**Description:**
Unit test verifying that applying `AppEvent::System(StateSynced)` results in no modifications to the application state.

**Example:**
```rs
// Verifies StateSynced is a reducer no-op
let mut s = ArchonState::default();
s.apply(&AppEvent::System(SystemEvent::StateSynced));
assert_eq!(before, after);
```
