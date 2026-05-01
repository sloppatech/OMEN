## FilePlan

**Syntax:**
```rs
pub struct FilePlan {
    pub items: Vec<FilePlanItem>,
}
```

**Description:**
Represents a plan for file operations, containing an ordered list of individual file plan items to be processed.

**Fields:**
- `items` — vector of `FilePlanItem` entries defining the files and their planned actions

**Example:**
```rs
let plan = FilePlan {
    items: vec![
        FilePlanItem::create("file1.txt"),
        FilePlanItem::update("file2.txt"),
    ],
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FilePlanItem](FilePlanItem.md)
- [extract_query_tokens](extract_query_tokens.md)
- [plan_files_for_query](plan_files_for_query.md)
<!-- OMEN:SEE_ALSO:END -->
