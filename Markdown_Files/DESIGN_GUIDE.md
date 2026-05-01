# OMEN Design Guide

## Purpose
This guide defines the interaction and visual design standards for OMEN core and plugins. It translates established research and industry design-system principles into concrete, terminal-friendly guidance so the UI feels cohesive, predictable, and efficient across all plugins.

## Research Foundations (Sources)
Our decisions are grounded in:
- Nielsen Norman Group usability heuristics
- ISO 9241-110 interaction principles (2020 edition)
- ISO 9241-11 usability definition (NIST glossary reference)
- Microsoft Fluent design principles
- IBM Carbon Design System guiding principles

Sources:
- https://www.nngroup.com/articles/ten-usability-heuristics/
- https://www.iso.org/standard/75258.html
- https://csrc.nist.gov/glossary/term/usability
- https://fluent2.microsoft.design/design-principles
- https://carbondesignsystem.com/all-about-carbon/what-is-carbon/

## Design Goals
All UI should optimize for:
- **Effectiveness**: users can reliably complete tasks.
- **Efficiency**: minimal steps, fast feedback, low cognitive load.
- **Satisfaction**: calm, consistent, and confident interactions.

## Interaction Principles
These are the non-negotiables for both core and plugin UI:

1. **Visibility of system status**
   - Always show what the system is doing (loading, errors, success, progress).

2. **Match to user language and mental models**
   - Use domain terms the user expects; avoid internal jargon.

3. **User control and freedom**
   - Provide safe exits (Esc) and undo where applicable.

4. **Consistency and standards**
   - Same patterns must behave the same way across core and plugins.

5. **Error prevention and recovery**
   - Prevent mistakes by good defaults and constraints; when errors happen, explain and recover.

6. **Recognition over recall**
   - Make available actions visible; avoid forcing memory.

7. **Efficiency for experts**
   - Keyboard-first flows; shortcuts should accelerate without obscuring basics.

8. **Minimalist, focused UI**
   - Keep the screen calm; only show what’s needed for the task.

9. **Inclusive by default**
   - Interactions must work for diverse abilities and contexts.

10. **Coherent brand system**
   - A unified feel across plugins is mandatory; avoid fragmenting the product.

## UI Conventions for Core + Plugins

### Layout and Structure
- Prefer a **simple 3-part structure** in panels: header, content, footer (hints).
- Keep headers short and informative; avoid decorative text.
- Use whitespace (blank lines) to separate sections; do not overuse separators.

### Feedback and Status
- Provide immediate feedback for any action that changes state.
- Errors must be specific and actionable, never just “failed.”

### Keyboard and Focus
- Every plugin UI must be fully keyboard-operable.
- `Esc` should back out or close panels.
- Arrow keys/PageUp/PageDown/Home/End should scroll or move selection consistently.

### Consistent Language
- Use short, direct labels.
- Prefer verbs for actions and nouns for destinations.
- Avoid jargon and internal names.

### Visual Consistency
- Use theme-driven styles exposed by the core (do not hardcode colors).
- Avoid custom fonts or decorative glyphs that break the product’s visual rhythm.

### Performance Expectations
- Rendering must be fast and incremental; no long blocking tasks in UI thread.
- Any slow operation should indicate progress or busy state.

## Plugin UI Requirements (Enforced Expectations)
- **Panel identity**: provide a concise title and keep it stable across sessions.
- **Interaction parity**: scrolling, selection, and exit behavior must match core conventions.
- **Consistency**: re-use core terminology and patterns; do not invent alternate flows for the same task.
- **Focus-first**: content should guide users toward the next action, not toward exploration.

## Review Checklist (for new UI work)
- Does it maintain system status visibility?
- Is the language aligned with user mental models?
- Can a user exit or undo safely?
- Are patterns consistent with other panels?
- Are errors prevented or clearly recoverable?
- Is it minimal, fast, and focused?
