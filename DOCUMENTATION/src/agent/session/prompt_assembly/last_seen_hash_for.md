## last_seen_hash_for

**Syntax:**
```rs
&Self::last_seen_hash_for(path: &str) -> Option<&str>
```

**Description:**
Retrieves the previously recorded content hash associated with a given file path from the session's seen set. Returns `None` if no prior entry exists for that path.

**Parameters:**
- `path`: The file system path whose last seen hash is being queried.

**Returns:**
An optional string slice (`&str`) containing the content hash, or `None` if the path has never been encountered.

**Example:**
```rs
let hash = agent_instance.last_seen_hash_for("data/config.txt");
if let Some(h) = hash {
    // Hash found and can be used for comparison
} else {
    // This is the first time encountering this file path
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [record_seen_file](record_seen_file.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
