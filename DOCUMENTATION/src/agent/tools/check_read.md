## check_read

**Syntax:**
```rs
pub fn check_read(&mut self, path: &str, content: &str) -> ReadResult
```

**Description:**
Validates a file read operation by detecting content changes and applying a rate-limiting policy to prevent excessive processing of unmodified files. It updates internal tracking counters and hashes for the specified path before returning the appropriate result state.

**Parameters:**
- `path` — The file system path identifying the resource being read.
- `content` — The raw string content of the file currently being processed.

**Returns:**
A `ReadResult` enum variant indicating the status: `Blocked` if read attempts exceed 4 without change, `Cached` for repeated reads (2+) with no change, or `Fresh` for new content or initial reads.

**Example:**
```rs
// Simulating a sequence of reads on an unchanged file
let mut agent = Agent::new();

// First read: Always Fresh
let r1 = agent.check_read("/tmp/data.txt", "original"); 
assert!(matches!(r1, ReadResult::Fresh));

// Second read (no change): Cached
let r2 = agent.check_read("/tmp/data.txt", "original");
assert!(matches!(r2, ReadResult::Cached(2)));

// Fourth read (still no change): Blocked
let r4 = agent.check_read("/tmp/data.txt", "original"); // count reaches 4
// Result: ReadResult::Blocked(4)
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ReadResult](ReadResult.md)
- [compute_hash](compute_hash.md)
- [CodeRepresentation](CodeRepresentation.md)
- [parse_representation](parse_representation.md)
- [ToolCall](ToolCall.md)
- [Tool](Tool.md)
- [validate_path](validate_path.md)
- [WebSearchState](WebSearchState.md)
<!-- OMEN:SEE_ALSO:END -->
