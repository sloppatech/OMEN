## sig

**Syntax:**
```rs
fn sig(triggers: Vec<TriggerReason>) -> EpistemicSignals
```

**Description:**
Evaluates a collection of trigger reasons to determine if any represent emotional escalation or crisis signals.

**Parameters:**
- `triggers` — A vector of `TriggerReason` elements to be analyzed.

**Returns:**
An `EpistemicSignals` structure containing the original list of triggers and a boolean flag indicating the presence of emotional or crisis-related signals.

**Example:**
```rs
let signals = sig(vec![TriggerReason::EmotionalEscalation, TriggerReason::Other]);
assert!(signals.has_emotional_or_crisis);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [compute_eval_104_sycophancy_guard](compute_eval_104_sycophancy_guard.md)
- [calibrated_cfg](calibrated_cfg.md)
- [aggressive_cfg](aggressive_cfg.md)
- [disabled_cfg](disabled_cfg.md)
- [Case](Case.md)
- [UtCase](UtCase.md)
- [DraftCase](DraftCase.md)
<!-- OMEN:SEE_ALSO:END -->
