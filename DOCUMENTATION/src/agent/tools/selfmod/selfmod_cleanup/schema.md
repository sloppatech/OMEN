## schema

**Syntax:**
```delphi
function SelfModCleanup.schema: TJSONObject; virtual;
```

**Description:**
Returns a JSON Schema object defining the parameters accepted by the self-mod cleanup tool, including plan ID filtering, dry-run mode, and repository path. This schema is used to validate or describe expected input arguments for the cleanup operation.

**Parameters:**
- `self` — The instance of the `SelfModCleanup` agent (implicit in method call).

**Returns:**
A JSON object representing the schema with defined properties (`plan_id`, `dry_run`, `path`) and their types/descriptions, along with an empty required array.

**Example:**
```delphi
var
  Schema: TJSONObject;
begin
  Schema := SelfModCleanup.schema;
  // Returns: {"type":"object","properties":{"plan_id":{...},"dry_run":{...},"path":{...}},"required":[]}
end;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModCleanupTool](SelfModCleanupTool.md)
- [name](name.md)
- [description](description.md)
- [execute](execute.md)
- [git_worktrees_under_selfmod](git_worktrees_under_selfmod.md)
- [permissive_security](permissive_security.md)
- [git_init_repo](git_init_repo.md)
- [selfmod_cleanup_removes_selfmod_worktree](selfmod_cleanup_removes_selfmod_worktree.md)
<!-- OMEN:SEE_ALSO:END -->
