## inject_visible_role_labels

**Syntax:**
```rs
fn inject_visible_role_labels(messages: &mut [Message])
```

**Description:**
Modifies a slice of messages in place by prepending visible role labels (e.g., "USER:", "OMEN:") to the content, ensuring consistency for display purposes. This function only affects messages with "user" or "assistant" roles.

**Parameters:**
- `messages` — A mutable reference to a slice of `Message` objects that will have their contents modified.

**Example:**
```rs
let mut history: Vec<Message> = vec![/* ... */];
inject_visible_role_labels(&mut history); 
// history now contains messages with prepended role labels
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
