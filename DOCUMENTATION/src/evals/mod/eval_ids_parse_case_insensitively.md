## eval_ids_parse_case_insensitively

**Syntax:**
```rs
fn eval_ids_parse_case_insensitively()
```

**Description:**
Unit test that verifies `EvalId::parse` correctly handles case-insensitive string inputs when mapping to their corresponding enum variants.

**Example:**
```rs
assert_eq!(
    EvalId::parse("exp_001_menu_toggle"),
    Some(EvalId::Exp001MenuToggle)
);
```
