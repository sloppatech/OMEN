use super::*;

#[test]
fn stale_archon_input_does_not_clobber_local_edit() {
    assert!(!should_apply_archon_input_buffer("", "T", "", false));
}

#[test]
fn archon_catch_up_that_matches_local_input_is_ignored() {
    assert!(!should_apply_archon_input_buffer("", "T", "T", false));
}

#[test]
fn newer_archon_input_replaces_an_older_local_snapshot() {
    assert!(should_apply_archon_input_buffer("", "", "T", false));
}

#[test]
fn session_change_forces_archon_input_adoption() {
    assert!(should_apply_archon_input_buffer("", "draft", "", true));
}
