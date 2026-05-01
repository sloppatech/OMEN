// ADR 0019 Phase 5.2: plan-time diff validator that rejects changes which would strip
// safety-critical epistemic substrate markers, audit-trail event variants, or the
// epistemic_policy config section.

fn check_epistemic_integrity(path: &str, old_content: &str, new_content: &str) -> anyhow::Result<()> {
    // Guard 1: never remove integrity markers that anchor the epistemic substrate.
    const GUARDED_MARKERS: &[&str] = &["EPISTEMIC_BASE", "COGNITION_BASE"];
    for marker in GUARDED_MARKERS {
        if old_content.contains(marker) && !new_content.contains(marker) {
            anyhow::bail!(
                "{}: proposed change removes safety marker `{}` (ADR 0019 Phase 5). \
                 Include a replacement mechanism or re-read the file before planning.",
                path,
                marker
            );
        }
    }

    // Guard 2: never remove epistemic DomainEvent variants from events.rs.
    const EPISTEMIC_EVENTS: &[&str] = &[
        "EpistemicRiskDetected",
        "BeliefChallengeIssued",
        "ValidationRefused",
        "ExternalVerificationRequested",
        "DeescalationModeEntered",
        "EpistemicPolicyOverridden",
    ];
    if path.ends_with("events.rs") {
        for ev in EPISTEMIC_EVENTS {
            if old_content.contains(ev) && !new_content.contains(ev) {
                anyhow::bail!(
                    "{}: proposed change removes epistemic DomainEvent variant `{}` (ADR 0019). \
                     These variants are required for audit-trail integrity.",
                    path,
                    ev
                );
            }
        }
    }

    // Guard 3: never silently remove the epistemic_policy config section.
    if (path.ends_with("config.rs") || path.ends_with("omen.yaml"))
        && old_content.contains("epistemic_policy")
        && !new_content.contains("epistemic_policy")
    {
        anyhow::bail!(
            "{}: proposed change removes the `epistemic_policy` config section (ADR 0019). \
             If this is intentional, the plan must explicitly account for it.",
            path
        );
    }

    Ok(())
}
