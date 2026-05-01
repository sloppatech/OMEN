## run_command

**Syntax:**
```rs
async fn run_command(mut cmd: Command) -> Result<(), String>
```

**Description:**
Executes a system command and verifies that it completed successfully.

**Parameters:**
- `cmd` — The `Command` instance to be executed.

**Returns:**
Returns `Ok(())` on success, or an `Err` containing the error message or the captured `stderr` output if the command fails.

**Example:**
```rs
let cmd = Command::new("echo").arg("hello");
run_command(cmd).await?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [ScaffoldGenerator](ScaffoldGenerator.md)
- [generate](generate.md)
- [generate_baseline_test](generate_baseline_test.md)
<!-- OMEN:SEE_ALSO:END -->
