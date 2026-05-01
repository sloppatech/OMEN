## artifact_kind_from_label

**Syntax:**
```rs
fn artifact_kind_from_label(label: &str) -> Option<ArtifactKind>
```

**Description:**
Retrieves the corresponding `ArtifactKind` enumeration value given a string label. This function is used to reliably categorize artifacts based on their assigned labels.

**Parameters:**
- `label` — The string label identifying the artifact kind (e.g., "memory", "tool\_router").

**Returns:**
An `Option<ArtifactKind>` containing the specific kind if the label matches a predefined type, or `None` if the label is unknown.

**Example:**
```rs
let known_kind = artifact_kind_from_label("memory"); // Some(ArtifactKind::Memory)
let unknown_kind = artifact_kind_from_label("unknown_type"); // None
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
- [last_assembly_snapshot](last_assembly_snapshot.md)
<!-- OMEN:SEE_ALSO:END -->
