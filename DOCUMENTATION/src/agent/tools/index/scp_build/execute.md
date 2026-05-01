## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String>
```

**Description:**
Builds an SCP (Source Code Package) JSON file containing processed code files with optional AST representation. Creates a deterministic hash-based output filename and includes metadata about token estimates for each file.

**Parameters:**
- `args` — JSON value containing configuration:
  - `files` — array of file paths to include
  - `output_dir` — directory for output (default: "./SCP")
  - `max_file_chars` — hard cap on code characters per file (default: 20,000)
  - `range_context_lines` — context lines around ranges (default: 2, range: 0-50)
  - `range_merge_gap_lines` — gap threshold for merging ranges (default: 3, range: 0-200)
  - `max_ranges_per_file` — maximum code ranges per file (default: 12, range: 1-200)
  - `ast_max_nodes` — maximum AST nodes to emit (default: 50,000)
  - `ast_max_output_chars` — maximum AST output characters (default: 200,000)
  - `ast_max_leaf_text_len` — max leaf text length in AST (default: 80)
  - `supplements` — optional array of supplement blocks with kind/title/provider/text

**Returns:**
String message containing the SCP hash, output path, and item count on success. Returns error if required fields missing or file operations fail.

**Example:**
```rs
let args = serde_json::json!({
    "files": ["src/main.rs", "src/lib.rs"],
    "output_dir": "./scp_output",
    "max_file_chars": 50_000,
    "representation": "hybrid"
});

let result = execute(args, &security, &config).await?;
// Result: "SCP built: abc123...\nSaved to: ./scp_output/abc123.json\nItems: 2"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [estimate_tokens_heuristic](estimate_tokens_heuristic.md)
- [parse_file_ranges](parse_file_ranges.md)
- [ranges_for_file](ranges_for_file.md)
- [normalize_ranges](normalize_ranges.md)
- [slice_lines_with_markers](slice_lines_with_markers.md)
- [ScpBuildTool](ScpBuildTool.md)
- [name](name.md)
- [description](description.md)
<!-- OMEN:SEE_ALSO:END -->
