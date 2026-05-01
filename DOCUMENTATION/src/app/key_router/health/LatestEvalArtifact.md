## LatestEvalArtifact

**Syntax:**
```rs
enum LatestEvalArtifact {
    Result,
    Analysis,
    RunLog,
    Stdout,
    Stderr,
}
```

**Description:**
Defines the specific types of output artifacts produced during a recent evaluation process.

**Example:**
```rs
let artifact = LatestEvalArtifact::Result;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [handle_health_overlay](handle_health_overlay.md)
- [open_latest_eval_artifact](open_latest_eval_artifact.md)
- [sibling_of_latest_result](sibling_of_latest_result.md)
<!-- OMEN:SEE_ALSO:END -->
