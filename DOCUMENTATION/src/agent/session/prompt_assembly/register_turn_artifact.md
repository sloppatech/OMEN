## register_turn_artifact

**Syntax:**
```rs
fn register_turn_artifact(&mut self, artifact: ContextArtifact)
```

**Description:**
Adds a newly generated or retrieved context artifact to the agent's active list of artifacts for the current turn.

**Parameters:**
- `artifact` — The `ContextArtifact` instance to be registered and stored in the active set.

**Returns:**
None.

**Example:**
```rs
// Assuming 'self' is the object containing the artifact registry
let new_artifact = ContextArtifact::from_llm("Summary of user intent");
self.register_turn_artifact(new_artifact);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
