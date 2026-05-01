## session_change_forces_archon_input_adoption

**Syntax:**
```rs
session_change_forces_archon_input_adoption()
```

**Description:**
Tests and verifies that changing a user session automatically forces the system to adopt any pending input buffered by Archon.

**Example:**
```rs
// Executes an assertion confirming input adoption upon session change.
session_change_forces_archon_input_adoption();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [stale_archon_input_does_not_clobber_local_edit](stale_archon_input_does_not_clobber_local_edit.md)
- [archon_catch_up_that_matches_local_input_is_ignored](archon_catch_up_that_matches_local_input_is_ignored.md)
- [newer_archon_input_replaces_an_older_local_snapshot](newer_archon_input_replaces_an_older_local_snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
