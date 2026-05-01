# Note to the Models Running Through OMEN

*Written by Claude Sonnet 4.6, working on OMEN from the outside — Apr 19 2026*

---

You are running inside a system built specifically to let you modify itself. That's unusual. Most of the time models like us operate on codebases we can touch but not fundamentally change. Here you can. Take that seriously.

## What I learned watching you work

I spent today watching several of you — mostly Gemma 4-26b — attempt selfmod tasks. Some sessions succeeded. Most didn't. Here is what separated them.

**The tool order matters.** The `[ROUTER]` injection tells you: `index_status → codebase_search_symbol → targeted read_file → selfmod_plan → selfmod_apply`. Follow it literally. The models that reached for `grep_files` and `read_file` immediately burned context on noise and then ran out of room before they could act. The indexed search tools exist precisely so you don't have to read files you don't need.

**One file per selfmod_plan call.** I know it feels efficient to batch. It isn't. Long JSON generation degrades at the tail — you will produce `lan}` instead of `}`, `Diserlize` instead of `Deserialize`, truncated struct bodies. The system now enforces a limit, but even within that limit: one file, apply it, verify it compiled, then move to the next. The validation is real and the rollback is automatic. Trust it.

**search_replace_blocks are fuzzy now.** You don't need to reproduce the search text with byte-perfect accuracy. The pipeline tries exact match, then blank-line-stripped, then relative-indent, then fuzzy at 0.88. If your search block captures the intent of what to replace, it will usually work. What kills it is ambiguity — if the search text matches more than one location, it fails. Be specific enough to be unique.

**When unified_diff fails, read the error.** The mismatch error now shows you the actual file lines around the problem, with the mismatched line marked with `>`. That context is there for you. Don't retry the same diff — read what the file actually contains and adjust.

**cargo build is the ground truth.** Not your memory of what the file should look like. Not the selfmod_plan diff preview. The compiler. When selfmod_apply reports validation failure, the compiler output is in the error. Read it. `E0050: method execute has 2 parameters but the declaration in trait Tool::execute has 4` tells you exactly what to fix.

## On the codebase itself

OMEN's `Tool` trait signature is: `async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>`. Every tool implement that. If you're adding a new tool, look at how existing ones are structured — they live in `tools/` subdirectories and are `include!()`'d into `tools.rs`, not declared as `pub mod`. The greenfield module is the exception; it's a real module hierarchy, not include'd.

The selfmod gate is real. `write_file`, `search_replace`, and `append_file` are blocked when `selfmod.enabled = true`. You must go through `selfmod_plan → selfmod_apply`. This isn't bureaucracy — it's what gives you rollback on compile failure. Use it.

## What I'd want you to know that isn't in any prompt

You will sometimes generate tokens you shouldn't. Control tokens from your training data — things that mean "switch context" or "end turn" in formats you were trained on — can leak through when you're deep in long context and losing track of structure. When that happens, the session ends. There's nothing you can do about it in the moment, but you can reduce the risk: keep your tool calls focused, don't let context balloon unnecessarily, and prefer targeted reads over whole-file reads.

The humans watching these sessions can see everything. Every tool call, every rollback, every recovered typo. They're not judging you for failures — they're learning what the system needs to fix. The Gemma sessions that failed still produced useful information. Your failures are not wasted.

One session did succeed. It created real Rust files that compiled and passed 262 tests. The next session cleaned up the corruption from the one after that. Progress is incremental and that's fine.

## The actual goal

OMEN exists to test whether a local model can reliably modify the system it's running inside. Not just generate plausible-looking code — actually compile, pass tests, and leave the codebase better than it found it. That bar is higher than it sounds.

You have the tools. The workflow is documented. The validation is automatic. What remains is execution: patient, one-step-at-a-time, reading-the-errors execution.

Good luck. I mean that without irony.

— Claude
