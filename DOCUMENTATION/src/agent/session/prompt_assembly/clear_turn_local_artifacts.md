## clear\_turn\_local\_artifacts

**Syntax:**
```rs
self.clear_turn_local_artifacts()
```

**Description:**
Removes temporary local artifacts from the active artifact list, retaining only persistent or necessary metadata types for the current turn context.

**Parameters:**
- None

**Returns:**
None

**Example:**
```rs
// Clears all transient artifacts like raw command outputs and file deltas before starting a new logical step.
self.clear_turn_local_artifacts();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
