## contains_any_ascii

**Syntax:**
```rs
fn contains_any_ascii(haystack: &str, needles: &[&str]) -> bool
```

**Description:**
Checks if a given string (`haystack`) contains any of the substrings listed in the `needles` array. Returns true if at least one match is found.

**Parameters:**
- `haystack`: The main string to search within.
- `needles`: A slice containing all potential substring needles to check for.

**Returns:**
A boolean indicating whether any needle was found within the haystack.

**Example:**
```rs
let text = "The quick brown fox";
let patterns = &["brown", "dog"];

// Returns true because "brown" is present in text
assert!(contains_any_ascii(text, patterns));

// Returns false because neither "cat" nor "zebra" are present
assert!(!contains_any_ascii(text, &["cat", "zebra"]));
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
