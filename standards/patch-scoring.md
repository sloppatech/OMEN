<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# Standard: Patch Scoring and Candidate Selection

Applies to: any code that scores, ranks, or selects between candidate patches — currently
`src/app_core/multi_agent/moa_selfmod.rs` and any future multi-agent selection logic.

---

## The Core Rule

**Do not score patches by text size (line count or character count).**

Text-size minimisation directly incentivises the model to:
- Collapse multi-line comments to one line
- Remove blank lines between functions
- Condense readable expressions into unreadable chains
- Strip explanatory variable names in favour of chained operations

These changes reduce token count but degrade the code's readability and OMEN's ability to
make further surgical edits. Well-commented, readable, correctly-structured code is the
goal; a scoring metric that works against that goal must not be used.

---

## Preferred Metrics (in order of preference)

### 1. Temperature ordering — `first_passing` (default)

Candidates are generated at increasing temperatures. The lowest-temperature candidate is the
most conservative, most literal interpretation of the task. Take the first one that passes
basic validation (`schema_ok`). No size computation needed; no gaming possible.

**Use this unless there is a specific reason to prefer a structural metric.**

### 2. Changed-symbol count (structural)

Count the number of distinct `(file, symbol_name)` pairs touched by the patch. A patch that
modifies one function in one file has lower blast radius than a patch that touches five
functions across three files, regardless of how many characters changed.

Extractable from the `changes` array without parsing diff content:
```
score = count of distinct (change.file, symbol_from_diff_header) pairs
```

Does not incentivise any readability tradeoff.

### 3. Affected-file count

Count how many distinct files the patch modifies. The simplest structural metric.
Only gameable by stuffing all changes into one file — which doesn't harm readability
and is often the right structure anyway.

### 4. Impact-graph radius

BFS expansion from changed symbols in `graph_edges`. Measures true downstream impact on
the codebase, not just the patch text. Uses existing OMEN infrastructure (`impact_analyze`).
Most semantically correct; highest compute cost per candidate.

**Use for high-stakes selfmod passes where extra LLM/graph calls are acceptable.**

---

## What NOT to Use

| Metric | Why not |
|--------|---------|
| Line count of diff | Incentivises one-liners, comment collapse, whitespace removal |
| Character count of `new_content` or `replace` blocks | Same as above; units also mismatch with line count (mixed in the current impl) |
| Token count of changed text | Marginally better but still gameable; same incentive direction |
| Compression ratio | Abstract; not actionable for debugging why a candidate was chosen |

---

## Mixed-Unit Warning

If `estimate_change_size` or equivalent computes a score by summing across patch formats:
- unified diffs: counted in **lines**
- `new_content` / `search_replace.replace` blocks: counted in **characters**

These are incommensurable. A 3-line diff has score 3; a 3-character replacement also has
score 3, but means something entirely different. Any function that mixes formats must
normalise to a single unit or avoid the size metric entirely.

The current implementation in `src/app_core/multi_agent/moa_selfmod.rs` has this bug.
When replacing `estimate_change_size`, use lines throughout:
```rust
// unified_diff  → diff_delta_line_count(diff)        [lines]
// new_content   → content.lines().count()            [lines]
// replace block → replace_str.lines().count()        [lines]
```

---

## Default Configuration

The default `candidate_selection` must be `first_passing`, not `min_diff_passing`.

```yaml
selfmod:
  candidate_count: 2
  candidate_temperature_step: 0.15
  candidate_selection: "first_passing"   # ← correct default
```

`min_diff_passing` may be offered as an option for users who explicitly opt in, with
documentation noting the readability tradeoff.

---

## Checklist for Review

When reviewing any candidate-selection or patch-ranking code:

- [ ] Does the scoring function use line count or character count? **If yes, flag.**
- [ ] Does the scoring function mix units across patch formats? **If yes, flag.**
- [ ] Is `min_diff` or `min_diff_passing` the default? **If yes, flag — default must be `first_passing`.**
- [ ] Is the selection result emitted as an audit event? (Required by ADR 0001.)
- [ ] Is the metric documented with its known tradeoffs in a comment near the implementation?
