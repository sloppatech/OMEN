# OMEN Architecture Mapped to Societal Structures

*Generated 2026-04-12. Prompt: "Map the current architecture of the code to societal structures.
What historical or current social systems are most similar?"*

---

| OMEN Component | Societal Analogue | Historical / Current Example |
|---|---|---|
| **Archon (sovereign core)** | Executive authority — makes decisions, issues commands, holds continuity of state | The Crown in Westminster systems; the Presidency in a republic |
| **Config (`config.rs`)** | Constitution / founding charter — defines what the sovereign *may* do, not just *wants* to do | U.S. Constitution; Singapore's Constitution |
| **Tool Registry** | Licensed professions list — only enumerated activities are permitted; anything unlisted is forbidden by default | UK Statutory Instruments; FAA type certificates |
| **LOC ratchets / guardrails** | Term limits and separation-of-powers clauses — structural constraints that cannot be quietly eroded | U.S. 22nd Amendment; EU treaty article limits |
| **Selfmod with confirmation gates** | Constitutional amendment process — the sovereign can rewrite its own rules, but only through a prescribed, audited procedure | Article V (U.S.); Article 79 (German Basic Law's *Ewigkeitsklausel*) |
| **Audit log (`audit.jsonl`)** | Hansard / *procès-verbal* — immutable public record of every consequential act | UK Parliamentary Hansard; Swedish *offentlighetsprincipen* (1766) |
| **Eval harness + strict mode** | Imperial examination system / civil service testing — merit scoring gates promotion and deployment | Chinese Keju exams; UK Civil Service Fast Stream |
| **EventBus** | State broadcasting infrastructure — events are published to all subscribers, no private channels | BBC World Service; Soviet TASS wire |
| **Health overlay** | Government transparency dashboard / accountability report | UK Government Performance Dashboard; Estonian e-governance portal |
| **Security config (`require_confirmation`, `restrict_to_cwd`)** | Border control + internal movement permits — the sovereign's reach is geographically and procedurally bounded | Soviet *propiska* system; Schengen border rules |
| **MCP servers** | Foreign embassies / treaty partners — external powers granted specific, revocable access | Diplomatic recognition under Vienna Convention |
| **Agent tools (individual tools)** | Government ministries / departments — each with a narrow mandate, no cross-departmental authority by default | Weberian bureaucracy; UK departmental model |
| **Multi-agent roles (ADR 0013: Supervisor / Coder / Reviewer)** | Cabinet government — specialist ministers with defined portfolios, decisions ratified centrally | Westminster Cabinet; Politburo Standing Committee |
| **Context compaction** | Official records management / institutional memory pruning — old material archived or summarised, recent kept live | UK National Archives 30-year rule; Vatican Secret Archives access tiers |
| **`force=true` in `document_codebase`** | State of emergency / decree powers — normal procedural constraints suspended, full re-scan authorised | Article 48 (Weimar Republic); French Article 16 |

---

## Closest Overall Historical Analogy

**Singaporean technocratic republic** — strong executive authority, written constitutional
constraints that are genuinely enforced, hard numerical limits on institutional size (LOC
ratchets ≈ Singapore's fiscal rules), mandatory audit trails, and a civil service entry system
based on scored evaluations rather than patronage. Self-modification is permitted but only
through a prescribed procedure with witnesses — closer to law reform than to a coup.
