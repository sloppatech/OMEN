# Module: `src/agent/tools/research`

## Purpose
This module implements a deep research tool that orchestrates a GPT-researcher-style loop to conduct comprehensive web searches, summarize sources via LLM gating, and synthesize final reports with citations.

## Architecture
The implementation relies on the `DeepResearchTool` struct as the core type identifier. The workflow is driven by the following logic: - **Query Generation**: `generate_sub_queries` creates sub-topics for a given input. - **Search & Summarization**: The process searches in parallel, then uses `summarize_source` to extract key facts from web content using an LLM gate. - **Synthesis**: `synthesize_report` formats source summaries into a prompt for the final LLM generation. - **LLM Execution**: Core completion logic is handled by `do_llm_complete`, while `research_llm_complete` manages retry logic against fallback configurations if primary host/port mismatches occur.

## Key Components

| Name | Kind | Role |
|------|------|------|
| [`description`](deep_research/description.md) | `fn` | Returns the textual description of this tool, detailing its function to conduct deep research via a GPT-researcher-style orchestration loop. This process involves generating sub-queries, parallel web searches, reading top sources, and synthesizing a final report. |
| [`do_llm_complete`](deep_research/do_llm_complete.md) | `fn` | Sends a non-streaming request to an LLM endpoint using the provided configuration and message history. It returns the content of the first response choice as a `String`. |
| [`execute`](deep_research/execute.md) | `fn` | Orchestrates a deep research process by generating sub-queries for a topic, searching the web in parallel to find sources, summarizing each source via an LLM gate, and synthesizing a final report with citations. |
| [`generate_sub_queries`](deep_research/generate_sub_queries.md) | `fn` | <!-- OMEN:SEE_ALSO:BEGIN --> |
| [`name`](deep_research/name.md) | `fn` | Returns the unique identifier string for this research tool instance. |
| [`research_llm_complete`](deep_research/research_llm_complete.md) | `fn` | Initiates an LLM completion request using the configured worker settings and returns the response string. If the initial request fails due to a mismatch with the primary host or port, it automatically retries the request against the fallback configuration defined in `config.llm`. |
| [`schema`](deep_research/schema.md) | `fn` | Returns the JSON Schema object defining the input parameters for the deep research tool, including topic requirements and optional overrides. |
| [`summarize_source`](deep_research/summarize_source.md) | `fn` | Constructs a prompt for the research LLM to extract and summarize key facts, data, and claims relevant to a specific topic from provided web content. It delegates the actual generation to `research_llm_complete`. |
| [`synthesize_report`](deep_research/synthesize_report.md) | `fn` | Constructs a comprehensive research report by formatting provided source summaries into a structured prompt and passing it to the LLM for generation. |
| [`DeepResearchTool`](deep_research/DeepResearchTool.md) | `struct` | `DeepResearchTool` is a placeholder struct representing the deep research tool capability within the agent's toolset. It serves as a type identifier for initiating complex research operations. |

## Dependencies
- None extracted.


## Entry Points
- `description`: Returns the tool's textual function description. - `execute`: Orchestrates the full research process (generate sub-queries → search → summarize → synthesize). - `name`: Returns the unique identifier string for the tool instance. - `schema`: Returns the JSON Schema defining input parameters and overrides.
