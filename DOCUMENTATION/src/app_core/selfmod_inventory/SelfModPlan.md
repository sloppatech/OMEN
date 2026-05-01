## SelfModPlan

**Syntax:**
```rs
pub struct SelfModPlan {
    plan_id: String,
    session_id: String,
    created_at_rfc3339: String,
    scp_hash: String,
    intent_json: String,
    changes_json: String,
    impact_json: String,
    validation_json: String,
    status: String,
    apply_json: String,
}
```

**Description:**
Represents a plan for self-modifying the application inventory. It encapsulates metadata and JSON payloads describing the intended changes, their effects, and current execution state.

**Parameters:**
- `plan_id` — Unique identifier for this specific modification plan.
- `session_id` — Identifier of the session in which the plan was created.
- `created_at_rfc3339` — Timestamp of creation formatted as RFC 3339 string.
- `scp_hash` — Hash value representing the Self-Change Plan (SCP) content integrity.
- `intent_json` — JSON string describing the intended modifications.
- `changes_json` — JSON string detailing specific changes to be applied.
- `impact_json` — JSON string outlining the potential impact of the plan.
- `validation_json` — JSON string containing validation results or rules.
- `status` — Current lifecycle status; one of "planned", "applied", or "rolled_back".
- `apply_json` — Execution payload for application; contains an empty object `{}` when planned.

**Example:**
```rs
// Creating a SelfModPlan instance
let plan = SelfModPlan {
    plan_id: String::from("p12345"),
    session_id: String::from("sess_001"),
    created_at_rfc3339: "2023-10-27T10:00:00Z".to_string(),
    scp_hash: "a1b2c3d4...".to_string(),
    intent_json: String::from("{\"action\":\"update\"}"),
    changes_json: String::from("[]"),
    impact_json: String::from("{\"risk\":\"low\"}"),
    validation_json: String::from("{}"),
    status: String::from("planned"),
    apply_json: String::from("{}"),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SessionLastSelfModPlan](SessionLastSelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
- [update_plan_status_from_config](update_plan_status_from_config.md)
- [sqlite_init](sqlite_init.md)
<!-- OMEN:SEE_ALSO:END -->
