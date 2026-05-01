# OMEN Agent Tooling Tests

This file is a quick, repeatable checklist to verify OMEN’s agent tool-calling pipeline end-to-end (tool call → confirmation UI → tool execution → tool result fed back to the model).

## Preconditions

- Run OMEN from the crate directory so the filesystem tool sandbox matches what you expect:
  - `cd <path-to-omen-crate>`
  - `cargo run`
- Default security settings usually require confirmation for each tool call. When prompted:
  - Select **Allow Once** (or **Allow Session** if you’re doing many tests).
- These tests intentionally write a small file in the current directory:
  - `agent_tool_test.txt` (safe to overwrite)

## How to run a test

For each test below:

1) Paste the **Prompt** into OMEN’s input box.
2) Confirm the tool when the tool confirmation popup appears.
3) Check the **Expected** result in the UI (and Debug pane).

## Tool: `ls`

**Prompt**

“List the contents of the `src` directory by calling the `ls` tool with `path` set to `src`. After the tool result, summarize what you saw in one sentence.”

**Expected**

- OMEN shows a tool confirmation for `ls`.
- Debug shows `[Tool Output]` containing entries from `src/`.
- Assistant prints a 1-sentence summary (e.g., mentions `app.rs`, `ui/`, etc.).

## Tool: `read_file`

**Prompt**

“Call `read_file` on `README.md`. After you receive the file content, tell me the first heading you see.”

**Expected**

- Tool confirmation for `read_file`.
- Debug shows the file content inside the tool output.
- Assistant responds with the first heading it found.

## Tool: `write_file`

**Prompt**

“Create/overwrite a file named `agent_tool_test.txt` using `write_file`. The content must be exactly:
```
line1: hello
line2: world
```
After writing, confirm the write succeeded.”

**Expected**

- Tool confirmation for `write_file`.
- Debug shows “Successfully wrote…”.
- File `agent_tool_test.txt` exists on disk with the exact content.

## Tool: `search_replace`

**Prompt**

“In `agent_tool_test.txt`, use `search_replace` to replace this exact block:
```
line2: world
```
with:
```
line2: omen
```
Then call `read_file` on `agent_tool_test.txt` to show the updated content.”

**Expected**

- Tool confirmation for `search_replace` (and then for `read_file`).
- Debug shows the search/replace succeeded.
- Assistant shows the updated file content containing `line2: omen`.

## Tool: `execute_command`

**Prompt**

“Call `execute_command` with `command` set to `ls`. After the output, tell me whether STDERR was empty.”

**Expected**

- Tool confirmation for `execute_command`.
- Debug shows `STDOUT:` listing files and `STDERR:` (usually empty).
- Assistant states whether STDERR was empty.

## Security / Confirmation UI sanity test

**Prompt**

“Call `ls` on `.` using the `ls` tool.”

**Expected**

- The confirmation popup appears.
- Keyboard navigation works:
  - Left/Right changes the selection
  - Enter confirms
  - (If implemented) Esc cancels
- Selecting **Allow Session** should avoid repeated prompts for the same tool in the same run (until restart).

## Optional: Vector DB sanity check (Qdrant)

If `vectordb.enabled: true` and Qdrant is reachable:

1) Send: “Remember that my favorite color is ultraviolet.”
2) Send: “What’s my favorite color?”

**Expected**

- The second prompt should include a “Relevant past context (vector search)” block prepended internally (you may also see related debug output if enabled).
- The assistant should answer “ultraviolet”.

