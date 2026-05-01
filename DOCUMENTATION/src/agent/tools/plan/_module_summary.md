# Module: `src/agent/tools/plan`

## Purpose
This module provides tools for managing multi-step task plans within an agent system. It enables the creation of structured, actionable plans requiring user confirmation and facilitates the advancement of active plans by marking individual steps as completed, skipped, or failed.

## Architecture
The module follows a tool-based architecture centered around two primary structs: - `CreatePlanTool`: Manages the lifecycle of creating new execution plans from JSON inputs. It validates structure (ensuring at least one concrete action) and stores the plan for subsequent operations. - `AdvancePlanTool`: Represents an advanced planning state holding a shared reference to the current active plan (`SharedPlan`) to coordinate agent operations. Both tools interact with a central `SharedPlan` state manager to persist and update plan data. The module enforces strict schema validation via JSON schemas defining required fields (e.g., title, steps array) and step status constraints.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](advance_plan/description.md) | `fn` | Returns a textual explanation of the plan advancement action used to mark steps as completed, skipped, or failed. |
| [`description`](create_plan/description.md) | `fn` | Returns a structured text describing how to create and present a multi-step task plan for user confirmation before execution begins. The method ensures that each step is defined as a single, concrete, actionable item. |
| [`execute`](advance_plan/execute.md) | `fn` | Updates the status of a specific step within an active plan. It parses the provided arguments to identify the step and its new state (completed, skipped, or failed), then delegates the update logic to the internal plan manager. |
| [`execute`](create_plan/execute.md) | `fn` | Creates a new execution plan from JSON arguments, validates the input structure, stores it for subsequent steps, and returns a formatted checklist. |
| [`name`](advance_plan/name.md) | `fn` | Returns the identifier string of this planning tool for use within the agent's tools registry system. |
| [`name`](create_plan/name.md) | `fn` | Returns the unique identifier string for this tool, which is `"create_plan"`. This method allows the agent to identify the specific operation being performed. |
| [`schema`](advance_plan/schema.md) | `fn` | Returns a JSON object describing the schema for step completion status. It defines required and optional fields along with their data types and constraints. |
| [`schema`](create_plan/schema.md) | `fn` | Returns a JSON Schema object defining the structure of an AI-generated plan, including required fields for a title and a list of steps. This schema ensures that generated plans contain at least one concrete action item within the steps array. |
| [`AdvancePlanTool`](advance_plan/AdvancePlanTool.md) | `struct` | Structure representing an advance planning tool that holds a shared reference to a plan for coordinated agent operations. |
| [`CreatePlanTool`](create_plan/CreatePlanTool.md) | `struct` | Represents a tool instance for creating plans, holding a shared reference to the `SharedPlan` state it manages. |

## Dependencies
- None extracted.


## Entry Points
- **Name Registration**: - `name()`: Returns the identifier string `"create_plan"` for the tool registry. - **Plan Creation**: - `execute(arguments)`: Parses JSON arguments to create a new execution plan, validates the structure, stores it, and returns a formatted checklist. - `schema()`: Provides the JSON Schema defining the required title and steps array structure for AI-generated plans. - **Plan Advancement**: - `description()`: Returns textual explanations for marking steps as completed, skipped, or failed. - `execute(arguments)`: Updates specific step statuses (completed, skipped, failed) by parsing arguments and delegating to the internal plan manager. - `schema()`: Defines the JSON schema for step completion status fields and constraints.
