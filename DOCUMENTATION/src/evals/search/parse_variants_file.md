## parse_variants_file

**Syntax:**
```rs
fn parse_variants_file(bytes: &[u8]) -> Result<Vec<BTreeMap<String, serde_json::Value>>>
```

**Description:**
Parses a YAML or JSON byte slice into a collection of configuration variants. It extracts key-value pairs from each item in the input list, specifically looking for an `overrides` mapping to redefine properties for that variant.

**Parameters:**
- `bytes` — A byte slice containing the encoded YAML or JSON data.

**Returns:**
A `Result` containing a vector of `BTreeMap` objects, where each map represents the resolved key-value pairs for a single variant.

**Example:**
```rs
let yaml = b"
- id: 1
  overrides:
    status: active
- id: 2
  name: default
";
let variants = parse_variants_file(yaml).unwrap();
// Result: [ {"id": 1, "status": "active"}, {"id": 2, "name": "default"} ]
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [set_json_dot_path](set_json_dot_path.md)
- [apply_config_overrides](apply_config_overrides.md)
- [run_variant_search](run_variant_search.md)
- [run_suite_search](run_suite_search.md)
<!-- OMEN:SEE_ALSO:END -->
