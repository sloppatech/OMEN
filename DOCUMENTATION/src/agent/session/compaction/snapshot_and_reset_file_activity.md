## snapshot_and_reset_file_activity

**Syntax:**
```rs
fn snapshot_and_reset_file_activity(&mut self) -> (Vec<String>, Vec<String>)
```

**Description:**
Captures the current state of files tracked since the last compaction and clears these internal counters. The method returns two lists: one containing unique file paths read, and another for modified file paths, both sorted alphabetically.

**Parameters:**
- None (method takes `&mut self` as a receiver).

**Returns:**
A tuple containing two vectors of strings: the first vector holds the unique list of files read, and the second holds the unique list of files modified since the last compaction.

**Example:**
```rs
// Minimal usage example within an agent session
let (read_files, mod_files) = self.snapshot_and_reset_file_activity();
// read_files now contains sorted, deduplicated paths of recently accessed files
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [record_file_read](record_file_read.md)
- [record_file_modified](record_file_modified.md)
- [pressure_compact_history](pressure_compact_history.md)
- [estimated_context_fill_pct](estimated_context_fill_pct.md)
- [estimate_tokens](estimate_tokens.md)
- [estimate_message_tokens](estimate_message_tokens.md)
- [clamp_message_content](clamp_message_content.md)
- [strip_context_boundary](strip_context_boundary.md)
<!-- OMEN:SEE_ALSO:END -->
