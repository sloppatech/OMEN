## Op

**Syntax:**
```rs
enum Op { Same(usize, usize), Del(usize), Add(usize) }
```

**Description:**
Defines operations resulting from a file comparison diff process. `Same` indicates identical line ranges using start and end indices, while `Del` and `Add` represent removed or inserted line indices respectively.

**Example:**
```rs
match op {
    Op::Same(start, _) => println!("Match: {}", start),
    _ => {}
}
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [FileDiffTool](FileDiffTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
- [execute](execute.md)
- [unified_diff_hunks](unified_diff_hunks.md)
<!-- OMEN:SEE_ALSO:END -->
