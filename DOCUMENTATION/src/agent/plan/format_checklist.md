## format_checklist

**Syntax:**
```rs
pub fn format_checklist(&self) -> String
```

**Description:**
Generates a formatted markdown string representing the current state of a plan, including its title and all steps with their respective status markers.

**Parameters:**
- None (method on `Self`)

**Returns:**
A `String` containing the formatted checklist where each step is prefixed by a symbol indicating its status (e.g., `[x]`, `[ ]`).

**Example:**
```rs
// Assuming plan.title = "Build System" and steps contain mixed statuses:
// Output:
// ## Plan: "Build System"
// [~] 1. Compile code
// [-] 2. Run tests
// [!] 3. Deploy to prod
let output = my_plan.format_checklist();
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [PlanStepStatus](PlanStepStatus.md)
- [PlanStep](PlanStep.md)
- [Plan](Plan.md)
- [new](new.md)
- [format_for_system_prompt](format_for_system_prompt.md)
- [advance](advance.md)
<!-- OMEN:SEE_ALSO:END -->
