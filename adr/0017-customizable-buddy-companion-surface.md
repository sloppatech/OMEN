<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0017: Customizable Buddy Companion Surface

- Status: Proposed (2026-04-13)
- Owners: repo maintainers
- Related:
  - ADR 0001 (Archon Sovereign Core)
  - ADR 0002 (Archon Guardrails and ToolRegistry Decomposition)
  - ADR 0013 (Multi-Agent Workflows — optional future orchestration hooks)
- External inspiration:
  - Claude Code `/buddy` (interaction pattern)
  - `https://github.com/Kagamma/satania-buddy`

---

## Context

OMEN currently has no first-class "buddy" or companion surface. The runtime is an audit-first,
event-driven terminal agent: `ArchonState` is the source of truth, the UI is a projection, and
all side effects are supposed to flow through explicit command and tool boundaries.

The requested direction is not a generic mascot bolted onto the TUI. The request is specifically
for something analogous to Claude Code's `/buddy`, but with the character-driven, moddable, and
persistent-assistant qualities associated with `satania-buddy`: a companion that can stay present,
react to activity, expose commands, and be heavily customized.

That request creates three design constraints:

1. **ARCHON sovereignty must remain intact.** A buddy must not become a second hidden control
   plane. It cannot directly mutate state, reach around `CommandBus`, or invent side effects
   outside the audit trail.
2. **Customization must be a first-class requirement.** The point is not one hardcoded mascot.
   OMEN needs packable personas, assets, behaviors, aliases, and UI policies.
3. **The implementation must be concept-inspired, not an upstream transplant.** OMEN and
   `satania-buddy` are different systems with different runtime models, UI assumptions, and
   maintenance costs. The correct move is to adopt the useful product ideas, then implement them
   natively around OMEN's event bus, command bus, and plugin/MCP seams.

The architectural question is therefore: how can OMEN gain a `/buddy`-style companion without
breaking the "state sovereign, effects explicit, UI reactive" contract?

---

## Decision

OMEN should adopt an **optional Buddy Companion Surface** implemented as a thin, highly
customizable projection over ARCHON rather than as a separate assistant runtime.

The buddy is defined as:

- a **state projection** over selected `AppEvent`s and `ArchonState` snapshots,
- a **presentation layer** that can render in one or more surfaces,
- an **intent layer** that may suggest or request commands,
- a **configuration pack system** that allows user-defined personas and behaviors.

The buddy is explicitly **not**:

- a second source of truth,
- a direct tool executor,
- a bypass around confirmation policy,
- a hardcoded single-character feature.

The initial OMEN-facing interface should be a `/buddy` command family plus config-backed pack
loading. The first rendering target should stay inside OMEN's own UI model, with optional local
web/desktop surfaces added later from the same buddy state.

---

## Design

### 1. Architectural shape

The feature should be split into four layers:

1. **Buddy state**
   - `BuddyState` stores the active pack, visibility, verbosity mode, current reaction, pending
     bubbles, highlighted hints, and pack-resolved UI preferences.
   - This state is derived; it is not allowed to own domain truth that belongs in `ArchonState`.

2. **Buddy projection**
   - `BuddyProjector` subscribes to the `EventBus` and translates selected runtime events into
     buddy-facing facts such as:
     - tool started / completed / failed,
     - tests started / passed / failed,
     - plan updated,
     - model switched,
     - session became idle / busy,
     - warning or error conditions.
   - The projector reduces those facts into `BuddyState`.

3. **Buddy surfaces**
   - A TUI pane, overlay, popup, or local web widget renders from `BuddyState`.
   - Surfaces do not implement logic beyond local interaction handling.
   - Multiple surfaces may coexist and subscribe to the same derived state.

4. **Buddy intent gateway**
   - Pack-defined actions may emit suggestions, request command execution, or trigger existing UI
     events.
   - All executable actions must still flow through `CommandBus`, `ToolRegistry`, and existing
     confirmation policy.

This keeps the buddy inside OMEN's architecture instead of creating a parallel mini-application.

### 2. `/buddy` command family

The user entry point should be a slash-command surface, for example:

- `/buddy on|off`
- `/buddy pack <id>`
- `/buddy mode quiet|normal|verbose`
- `/buddy inspect`
- `/buddy reload`
- `/buddy edit`

The goal is not command novelty. The goal is operability: the buddy must be easy to toggle,
switch, reload, and debug without leaving OMEN.

### 3. Buddy packs as the customization unit

Customization should be organized around **buddy packs**, not hardcoded branches in Rust code.

Suggested pack contents:

```yaml
id: satania
display_name: "Satania"
extends: default

persona:
  tone: playful
  verbosity: normal
  system_overlay: "You are the visible buddy surface for OMEN."

assets:
  avatar_idle: avatars/satania-idle.txt
  avatar_busy: avatars/satania-busy.txt
  bubble_theme: themes/neon.toml

reactions:
  - when: tool_call_failed
    say: "That broke at {{tool_name}}."
    mood: annoyed
  - when: tests_passed
    say: "Green. Ship it if the diff is sane."
    mood: smug

commands:
  aliases:
    diagnose: health_overlay
    refresh: refresh_models
  quick_actions:
    - label: "Retry models"
      command: refresh_models

ui:
  default_surface: tui
  bubble_position: right
  compact_hud: true

policy:
  quiet_hours: []
  suppress_on_streaming: false
```

Packs should support **inheritance and layering**:

1. built-in defaults,
2. user-global pack overrides,
3. workspace-local overrides,
4. runtime session overrides from `/buddy`.

That layering is what makes "highly customizable" real instead of rhetorical.

### 4. Separate engine from content

One useful idea to copy from the `satania-buddy` ecosystem is the separation between the runtime
engine and the character/content layer. OMEN should follow the same principle:

- the **engine** lives in OMEN core,
- packs/assets/themes live in user- or workspace-managed directories,
- pack discovery is data-driven and hot-reloadable.

Suggested search order:

1. built-in packs shipped with OMEN,
2. XDG/global config packs,
3. repository-local `.omen/buddies/`,
4. explicit path passed via config or command.

### 5. Declarative-first behavior model

The first implementation should prefer **declarative rules** over arbitrary scripting.

Why:

- OMEN already has enough complexity in the command/tool layer.
- Arbitrary buddy scripts would become a second automation substrate with poor auditability.
- Most desired customizations are text, assets, aliases, filters, timing, and reaction rules.

The first version should therefore support:

- templated reaction text,
- condition/action rules over named buddy events,
- command aliases that map onto existing commands,
- quick actions gated by existing policy,
- theme and layout settings.

Only after that should OMEN consider optional scripting hooks, and even then only under explicit
constraints:

- scripts are sandboxed,
- scripts cannot directly read/write files or network,
- scripts cannot directly invoke tools,
- scripts can only return structured buddy actions that the main runtime validates.

### 6. Surface strategy

The buddy should be designed once and rendered many ways.

The recommended order is:

1. **TUI-native buddy pane / speech bubble**
   - cheapest to ship,
   - keeps observability inside the main product,
   - reuses existing key routing and sovereign UI state.

2. **Optional local web surface**
   - useful for more expressive visuals,
   - can reuse the same buddy state feed,
   - can coexist with the TUI instead of replacing it.

3. **Optional detached desktop companion**
   - only after the state model and pack format are stable,
   - should connect through a local state/event bridge rather than bespoke ad hoc RPC.

This sequencing prevents OMEN from overcommitting to animation and shell integration before the
core control model is correct.

### 7. Guardrails

The buddy must stay inside OMEN's existing safety model.

Required constraints:

- Buddy-triggered actions are logged and attributable.
- The buddy cannot bypass tool confirmation policy.
- Packs cannot directly inject unrestricted shell commands.
- The buddy can suggest, stage, or request actions; execution still belongs to the audited
  command path.
- The entire subsystem has a kill switch in config.
- Quiet mode must exist for users who want zero ambient chatter.

### 8. Configuration surface

The feature should be configurable from `omen.yaml` so that pack selection and policy do not have
to be hardcoded in code or hidden in one-off environment variables.

Suggested shape:

```yaml
buddy:
  enabled: false
  default_pack: default
  default_surface: tui
  mode: normal
  packs:
    - ~/.config/omen/buddies
    - .omen/buddies
  allow_scripts: false
  allow_quick_actions: true
  quiet_mode: false
```

This gives OMEN a stable operator-facing contract while preserving room for workspace-level
overrides and future surfaces.

---

## Consequences

### Positive

- OMEN gains a persistent, characterful interaction mode without corrupting its architecture.
- Users get real customization: persona, visuals, reactions, aliases, layout, and workspace-local
  overrides.
- The feature can start in the TUI and later grow into richer local surfaces without redesigning
  the core.
- The pack boundary creates a clean modding model.

### Negative

- This adds a second UI vocabulary to maintain: core agent UI plus buddy UI.
- Poor pack design could turn the feature into noise instead of signal.
- If scripting is added too early, the buddy becomes a guardrail escape hatch.
- A visually rich surface can easily consume engineering time disproportionate to its research
  value.

### Neutral but important

- The right comparison target is not "can OMEN clone `satania-buddy`?" but "can OMEN absorb the
  useful companion-product ideas while remaining an ARCHON system?"

---

## Alternatives Considered

### 1. Hardcode one mascot directly into the TUI

Rejected. This would deliver novelty but not the requested customization, and it would encourage
feature logic to leak into rendering code.

### 2. Vendor or directly embed `satania-buddy`

Rejected. The runtime model, UI assumptions, and maintenance surface do not match OMEN. A direct
embed would be brittle even before considering licensing and clean-room concerns.

### 3. Build the buddy as a completely separate external app first

Rejected as the first step. It delays the valuable part — a clean OMEN-side state and control
model — and increases integration complexity too early.

### 4. Recommended: in-process buddy projection with externalizable surfaces

Accepted as the proposal. This respects ARCHON, enables customization, and leaves room for later
UI expansion.

---

## Proposed Implementation Phases

### Phase 1: Core control model

- add `/buddy` commands,
- add `BuddyState`,
- add pack discovery/loading,
- add event-to-buddy projection,
- add a simple TUI buddy pane or bubble.

### Phase 2: Customization depth

- add pack inheritance,
- add hot reload,
- add templated reactions,
- add alias and quick-action definitions,
- add quiet/verbosity policies.

### Phase 3: Additional surfaces

- add a local web buddy surface,
- add a local state/event bridge,
- keep all surfaces backed by the same `BuddyState`.

### Phase 4: Optional advanced extensibility

- add tightly sandboxed scripting hooks if declarative packs prove insufficient,
- add richer animation, voice, and workspace-specific themes,
- expose pack diagnostics and validation tooling.

---

## Recommendation

Proceed with a **clean-room, data-driven buddy subsystem** for OMEN. Treat `satania-buddy` as
product inspiration for persistence, character packs, and modding — not as an implementation to
import wholesale. If this is built, it should look like an ARCHON-native companion layer with a
strong pack format, strict command boundaries, and multiple optional surfaces, all controlled by
`/buddy`.
