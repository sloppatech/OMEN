## description

**Syntax:**
```rs
fn description(&self) -> &str;
```

**Description:**
Returns a string explaining that this tool applies an Aider-style SEARCH/REPLACE edit to a file. It highlights the method's ability to use multiple normalization strategies and handle files with minor deviations from the search block.

**Example:**
```rs
// usage example
let desc = my_tool.description();
println!("{}", desc); 
// Output: Apply an Aider-style SEARCH/REPLACE edit...
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SearchReplaceTool](SearchReplaceTool.md)
- [name](name.md)
- [schema](schema.md)
- [execute](execute.md)
<!-- OMEN:SEE_ALSO:END -->
