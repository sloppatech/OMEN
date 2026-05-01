## load_tags

**Syntax:**
```rs
async fn load_tags(&self) -> Result<Vec<Tag>>;
```

**Description:**
Asynchronously retrieves a list of code symbols (tags) from the database, ordered by file path and line number. It constructs an SQL query against the configured schema to extract symbol metadata and maps the result rows into `Tag` structs.

**Parameters:**
None (Method takes no explicit arguments; uses internal state via `&self`).

**Returns:**
A `Result` containing a vector of `Tag` objects, each representing a code symbol with its path, name, kind, and line number.

**Example:**
```rs
let tags = indexer.load_tags().await?;
for tag in tags {
    println!("Found {} at {}:{}", tag.name, tag.fname, tag.line);
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Tag](Tag.md)
- [new](new.md)
- [RepoMapConfig](RepoMapConfig.md)
- [default](default.md)
- [RepoMap](RepoMap.md)
- [generate](generate.md)
- [build_defines](build_defines.md)
- [build_references](build_references.md)
<!-- OMEN:SEE_ALSO:END -->
