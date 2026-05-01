# Implementation Plan for ADR 0016: Greenfield Project Creation

## Overview
This plan outlines the steps to implement the four-phase greenfield project creation pipeline as defined in ADR 0016.

## Phase 1: Requirements Brief & Research
### 1.1 Brief Generation (Phase 1)
- [ ] Implement a mechanism to elicit structured information from the user based on a fixed set of questions.
- [ ] Define the YAML schema for `.omen/brief.yaml`.
- [ ] Implement logic to save the resulting brief as `.omen/brief.yaml` in the project root.

### 1.2 Research Loop (Phase 1b)
- [ ] Integrate `gpt-researcher` or a similar tool to perform bounded web searches after the brief is created.
- [ ] Derive search queries from the `description`, `primary_use`, `performance_requirements`, and `existing_integrations` fields in the brief.
- [ ] Implement logic to save findings as `.omen/research.yaml`.
- [ ] Ensure research is skipped if constraints (language, must_use) are already fully specified.

## Phase 2: Stack Selection
### 2.1 Recommendation Engine
- [ ] Implement a compatibility matrix lookup based on `primary_use`, `performance_requirements`, and `target_platform`.
- [ ] Develop the logic to select exactly three stacks + one open slot.
- [ ] Mark one stack as `★ Recommended` based on the brief's constraints.
- [ ] Generate one-line rationales for each choice, citing findings from `research.yaml` where applicable.

### 2.2 UI/Presentation
- [ ] Create a terminal-based presentation (e.g., using a box drawing style) to show the selection menu to the user.
- [ ] Implement the "Option 4" logic for custom stack input and validation against `must_avoid` constraints.

## Phase 3: Scaffold Generation
### 3.1 Project Initialization
- [ ] Implement a dispatcher that runs canonical initialization commands (e.g., `cargo new`, `npm init`) based on the chosen stack.
- [ ] Implement logic to create the `.omen/` directory in the new project and copy the `brief.yaml`.

### 3.2 Baseline CI & Test Hook
- [ ] Generate a minimal, passing test file for the chosen language (e.g., a simple `#[test]` in Rust).
- [ ] Identify and record the `<build_command>` and `<test_command>` for the stack.
- [ ] Implement stub test generation for each success criterion listed in the brief (using `#[ignore]` as a placeholder).

### 3.3 Git Integration
- [ ] Automatically perform an initial commit of the scaffolded project to establish a baseline for the `selfmod` loop.

## Phase 4: Iterative Build & Handoff
### 4.1 Selfmod Loop Integration
- [ ] Configure the existing `selfmod` loop (ADR 0005) to target the new project directory.
- [ ] Set the `validate_command` to the identified `<test_command>`.

### 4.2 Progress Tracking
- [ ] Implement a mechanism to track the number of `#[ignore]` tags in the test suite as a progress metric.
- [ ] Ensure the transition to "existing codebase" semantics (ADR 0015) occurs once the initial test suite passes and is committed.

## Testing Plan
- [ ] Unit tests for brief schema validation.
- [ ] Integration tests for the stack selection logic using various brief profiles.
- [ ] End-to/end simulation of a greenfield creation (from brief to passing scaffold).
