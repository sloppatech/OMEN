## SessionLastSelfModPlan

**Syntax:**
```rs
pub struct SessionLastSelfModPlan {
    pub session_id: String,
    pub plan_id: String,
    pub updated_at_rfc3339: String,
}
```

**Description:**
Represents metadata for the last self-modification plan applied to a session, including identifiers and update timestamp in RFC 3339 format.

**Example:**
```rs
let plan = SessionLastSelfModPlan {
    session_id: "sess_123".to_string(),
    plan_id: "plan_456".to_string(),
    updated_at_rfc3339: "2023-08-15T10:30:00Z".to_string(),
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [SelfModPlan](SelfModPlan.md)
- [init_from_config](init_from_config.md)
- [insert_plan_from_config](insert_plan_from_config.md)
- [get_plan_from_config](get_plan_from_config.md)
- [set_session_last_plan_from_config](set_session_last_plan_from_config.md)
- [get_session_last_plan_from_config](get_session_last_plan_from_config.md)
- [update_plan_status_from_config](update_plan_status_from_config.md)
- [sqlite_init](sqlite_init.md)
<!-- OMEN:SEE_ALSO:END -->
