## assert_edit_turn_policy

**Syntax:**
```rs
fn assert_edit_turn_policy(snapshot: &CallSnapshot)
```

**Description:**
Validates that a given call snapshot maintains specific tool persistence and structural integrity required after an editing turn. It ensures critical planning tools are present while confirming that destructive or advanced file modification actions remain absent.

**Parameters:**
- `snapshot` — A reference to the `CallSnapshot` containing data from the current interaction turn, used for state validation.

**Example:**
```rs
// Assuming 'my_snapshot' is a valid CallSnapshot instance
assert_edit_turn_policy(&my_snapshot);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CallSnapshot](CallSnapshot.md)
- [ResponsePlan](ResponsePlan.md)
- [CapturingLlm](CapturingLlm.md)
- [new](new.md)
- [snapshots](snapshots.md)
- [list_models](list_models.md)
- [list_model_inventory](list_model_inventory.md)
- [chat_complete](chat_complete.md)
<!-- OMEN:SEE_ALSO:END -->
