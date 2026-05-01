## seen_artifact_count

**Syntax:**
```rs
fn seen_artifact_count(&self) -> usize
```

**Description:**
Returns the total number of unique artifacts that have been processed or observed during the current session. This count reflects the size of the internal tracking set.

**Parameters:**
- `self` — A reference to the instance containing the artifact history.

**Returns:**
A value of type `usize` representing the count of distinct seen artifacts.

**Example:**
```rs
let count = agent_instance.seen_artifact_count(); // Get the current unique artifact count
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
