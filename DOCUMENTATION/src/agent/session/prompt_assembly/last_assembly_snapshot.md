## last_assembly_snapshot

**Syntax:**
```rs
fn last_assembly_snapshot(&self) -> Option<app_prompt_assembly::AssemblyPlanSnapshot>
```

**Description:**
Retrieves an immutable snapshot of the prompt assembly plan as it was before any recent modifications or processing occurred. This is useful for auditing or reverting to a previous state.

**Parameters:**
- `&self` — A reference to the current instance containing the assembly data.

**Returns:**
An `Option<app_prompt_assembly::AssemblyPlanSnapshot>` which contains the last recorded snapshot, or `None` if no assembly history is available.

**Example:**
```rs
if let Some(snapshot) = self.last_assembly_snapshot() {
    // Use the snapshot data here
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
