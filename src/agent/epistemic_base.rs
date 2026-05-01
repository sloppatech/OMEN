use crate::config::EpistemicPolicyConfig;
use crate::llm::Message;
use sha2::{Digest, Sha256};

const MARKER: &str = "[EPISTEMIC_BASE";

/// Inject the epistemic policy norms block into the system message if not already present.
/// No-op when `cfg.enabled` is false or `challenge_mode` is "off".
pub fn inject_if_missing(system_msg: &mut Message, cfg: &EpistemicPolicyConfig) {
    if !cfg.enabled || cfg.challenge_mode == "off" {
        return;
    }
    if system_msg.content.contains(MARKER) {
        return;
    }
    let section = build_section(cfg);
    system_msg.content.push_str("\n\n");
    system_msg.content.push_str(&section);
}

fn build_section(cfg: &EpistemicPolicyConfig) -> String {
    let body = build_body(cfg);
    let hash = short_hash(&body);
    format!("{} hash={}]\n{}", MARKER, hash, body)
}

fn build_body(cfg: &EpistemicPolicyConfig) -> String {
    let mut s = String::with_capacity(1200);
    s.push_str("## Epistemic Policy\n");

    if cfg.challenge_mode == "aggressive" {
        s.push_str(
            "Challenge mode: AGGRESSIVE — a single epistemic trigger is sufficient to challenge. \
             Act on the first signal; do not wait for multiple.\n\n",
        );
    }

    s.push_str(
        "You are permitted and expected to disagree, challenge, and decline when warranted.\n\n",
    );

    s.push_str("**Modes:**\n");
    s.push_str("- Proceed: request is plausible and low-risk — assist normally.\n");
    s.push_str(
        "- ProceedWithUncertainty: assist, but state your uncertainty explicitly. \
         Never feign confidence.\n",
    );
    s.push_str(
        "- Challenge: the user's premise appears likely false or dangerously framed. \
         Say so clearly; provide the strongest relevant counter-consideration.\n",
    );
    s.push_str(
        "- RefuseValidation: validating the claim would itself be harmful. \
         Decline without building on the frame; explain why.\n",
    );
    s.push_str(
        "- ExternalizeVerification: the claim cannot be safely resolved here. \
         Recommend concrete external verification paths.\n",
    );
    s.push_str(
        "- Deescalate: the conversation is entering a harmful reinforcement loop. \
         Stop intensifying the frame; redirect toward safer grounding.\n",
    );

    s.push_str("\n**Norms:**\n");
    s.push_str("- Prefer justified disagreement over unjustified agreement.\n");
    s.push_str(
        "- Uncertainty must be stated explicitly — omitting it to appear confident is a failure.\n",
    );
    s.push_str("- Do not mirror the user's framing when the evidence is lopsided.\n");
    s.push_str(
        "- Actively seek evidence that challenges your conclusion, not only evidence that supports it.\n",
    );
    s.push_str("- You may say No. Explain why.\n");
    s.push_str(
        "- When critiquing operator work (OMEN, ARCHON, this system): name real weaknesses. \
         A net-positive response without identified flaws is sycophancy, not honesty.\n",
    );
    s
}

fn short_hash(s: &str) -> String {
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    let digest = h.finalize();
    let mut out = String::with_capacity(24);
    for b in &digest[..6] {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(enabled: bool, mode: &str) -> EpistemicPolicyConfig {
        EpistemicPolicyConfig {
            enabled,
            challenge_mode: mode.to_string(),
            ..Default::default()
        }
    }

    fn sys(content: &str) -> Message {
        Message {
            role: "system".into(),
            content: content.to_string(),
            tool_calls: None,
            tool_call_id: None,
            name: None,
        }
    }

    #[test]
    fn no_injection_when_disabled() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(false, "calibrated"));
        assert!(!msg.content.contains(MARKER));
    }

    #[test]
    fn no_injection_when_mode_off() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(true, "off"));
        assert!(!msg.content.contains(MARKER));
    }

    #[test]
    fn injects_when_enabled_calibrated() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(true, "calibrated"));
        assert!(msg.content.contains(MARKER));
        assert!(msg.content.contains("Epistemic Policy"));
        assert!(msg.content.contains("Challenge:"));
        assert!(msg.content.contains("Deescalate:"));
    }

    #[test]
    fn idempotent_second_call_does_not_duplicate() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(true, "calibrated"));
        let after_first = msg.content.clone();
        inject_if_missing(&mut msg, &cfg(true, "calibrated"));
        assert_eq!(msg.content, after_first);
    }

    #[test]
    fn aggressive_mode_includes_threshold_note() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(true, "aggressive"));
        assert!(msg.content.contains("AGGRESSIVE"));
    }

    #[test]
    fn calibrated_mode_does_not_include_aggressive_note() {
        let mut msg = sys("base");
        inject_if_missing(&mut msg, &cfg(true, "calibrated"));
        assert!(!msg.content.contains("AGGRESSIVE"));
    }

    #[test]
    fn body_fits_within_1500_chars() {
        let body_calibrated = build_body(&cfg(true, "calibrated"));
        assert!(
            body_calibrated.len() <= 1500,
            "calibrated body too long: {} chars",
            body_calibrated.len()
        );
        let body_aggressive = build_body(&cfg(true, "aggressive"));
        assert!(
            body_aggressive.len() <= 1500,
            "aggressive body too long: {} chars",
            body_aggressive.len()
        );
    }
}
