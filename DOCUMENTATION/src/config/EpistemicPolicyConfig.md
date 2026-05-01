## EpistemicPolicyConfig

**Syntax:**
```rs
pub struct EpistemicPolicyConfig {
    pub enabled: bool,
    pub challenge_mode: String,
    pub high_risk_verifier: bool,
    pub require_external_verification_for_high_risk: bool,
    pub log_policy_events: bool,
    pub allow_operator_override: bool,
    pub deescalation_window_turns: usize,
    pub verifier_model: Option<String>,
}
```

**Description:**
A configuration structure defining various operational policies related to epistemic reasoning and verification within the system. It controls features like challenge modes, risk levels, and logging behavior.

**Example:**
```rs
let config = EpistemicPolicyConfig {
    enabled: true,
    challenge_mode: "calibrated".to_string(),
    high_risk_verifier: true,
    require_external_verification_for_high_risk: true,
    log_policy_events: false,
    allow_operator_override: false,
    deescalation_window_turns: 3,
    verifier_model: None,
};
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [McpTransport](McpTransport.md)
- [McpServerConfig](McpServerConfig.md)
- [McpConfig](McpConfig.md)
- [default](default.md)
- [detect_wine](detect_wine.md)
- [suggest_ghidra_mcp](suggest_ghidra_mcp.md)
- [default](default_2.md)
- [Config](Config.md)
<!-- OMEN:SEE_ALSO:END -->
