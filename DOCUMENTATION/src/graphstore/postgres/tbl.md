## tbl

**Syntax:**
```rs
fn tbl(&self, name: &str) -> String
```

**Description:**
Constructs a fully qualified table identifier using the instance's schema and the provided table name.

**Parameters:**
- `name` — The unqualified name of the table to qualify.

**Returns:**
A formatted string in the form `"schema".table_name`.

**Example:**
```rs
let id = tbl("users"); // Returns "\"public\".users"
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PostgresGraphStore](PostgresGraphStore.md)
- [new](new.md)
- [node_to_cols](node_to_cols.md)
- [init](init.md)
- [set_meta](set_meta.md)
- [get_meta](get_meta.md)
- [upsert_file](upsert_file.md)
- [get_file_cache_key](get_file_cache_key.md)
<!-- OMEN:SEE_ALSO:END -->
