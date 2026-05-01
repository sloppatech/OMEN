## record_seen_file

**Syntax:**
```rs
fn record_seen_file(&mut self, path: &str, content: &str)
```

**Description:**
Records a file artifact into the session's set of seen items using its provided path and hash-derived content. This function updates internal counters reflecting the total number of unique artifacts recorded.

**Parameters:**
- `path` — The filesystem path used to identify the file artifact (e.g., "data/input.txt").
- `content` — The actual string content of the file, which is hashed for uniqueness tracking.

**Example:**
```rs
// Record a new configuration file found during processing
self.record_seen_file("config/settings.json", "{...}");
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [messages_for_llm](messages_for_llm.md)
- [artifact_assembly_plan](artifact_assembly_plan.md)
- [seen_artifact_count](seen_artifact_count.md)
- [last_seen_hash_for](last_seen_hash_for.md)
- [register_turn_artifact](register_turn_artifact.md)
- [clear_turn_local_artifacts](clear_turn_local_artifacts.md)
- [last_assembly_snapshot](last_assembly_snapshot.md)
- [prompt_artifact_candidates](prompt_artifact_candidates.md)
<!-- OMEN:SEE_ALSO:END -->
