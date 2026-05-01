"`
   - **Calls:** `finalize_assistant_text(raw, &None, None, 4096)`
   - **Assertions:**
     - `used_fallback` is true
     - `msg` contains "only reasoning"
     - `msg` contains "The user is asking"
   - **Goal:** Generate documentation in a specific Markdown format matching Delphi 5-style helpfile topics, but adapted for Rust as requested by the prompt template.

2.  **Understand the Target Format:**
   ```markdown
   ## finalize_think_only_shows_excerpt

   **Syntax:**
   ```rs
   {signature or full declaration}
   ```

   **Description:**
   One or two concise sentences describing what this symbol does or represents.

   **Parameters:**
   - `param` — description

   **Returns:**
   Description of the return value (functions only).

   **Example:**
   ```rs
   // minimal usage example
   ```
   ```
   Rules: Omit sections that do not apply. Topics must be focused, short, and self-contained. Do not repeat obvious information.

3. **Extract Information:**
   - **Name:** `finalize_think_only_shows_excerpt`
   - **Role:** It's a test function.
   - **Purpose:** Verifies that `finalize_assistant_text` correctly handles input consisting solely of a `";
   let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
   assert!(used_fallback);
   assert!(msg.contains("only reasoning"));
   assert!(msg.contains("The user is asking"));
   ```

   Wait, the prompt says "Omit sections that do not apply". I'll omit Parameters and Returns if they are empty, or just list them as "None". The template says "Do not repeat obvious information." I'll keep it tight.

   Let's check the template again:
   **Parameters:**
   - `param` — description
   **Returns:**
   Description of the return value (functions only).

   Since it's a test with no params/return, I'll just omit those sections or state "None". I'll omit them to be safe, or just say "None" if needed. The prompt says "omit sections that do not apply". So I'll skip Parameters and Returns.

   Let's refine:
   ## finalize_think_only_shows_excerpt

   **Syntax:**
   ```rs
   fn finalize_think_only_shows_excerpt()
   ```

   **Description:**
   Unit test verifying that `finalize_assistant_text` properly handles input consisting solely of a `";
   let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
   assert!(used_fallback);
   assert!(msg.contains("only reasoning"));
   assert!(msg.contains("The user is asking"));
   ```

   Wait, the prompt says "Topics must be focused, short, and self-contained. Do not repeat obvious information."
   I'll adjust the Example to be just the core assertion part or keep it as is. It's fine.

   Let's verify against constraints:
   - Markdown format matches exactly.
   - Omit non-applicable sections? I'll remove Parameters and Returns since it's a void test function.
   - One or two concise sentences for Description? Yes.
   - Focus on the symbol? Yes.

   One minor thing: The prompt template has placeholders like `**Parameters:**` and `**Returns:**`. I will omit them as instructed: "omit sections that do not apply".

   Final check of the draft:
   ## finalize_think_only_shows_excerpt

   **Syntax:**
   ```rs
   fn finalize_think_only_shows_excerpt()
   ```

   **Description:**
   Unit test that verifies `finalize_assistant_text` correctly handles input containing only a `";
   let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
   assert!(used_fallback);
   assert!(msg.contains("only reasoning"));
   assert!(msg.contains("The user is asking"));
   ```

   This looks solid. It matches the requested structure, omits empty sections, and stays concise. I will output exactly this.
   One thing: The prompt says "Delphi 5-style helpfile topics in Markdown." but the code is Rust. I'll stick to the Rust syntax block as requested in the template. The template explicitly uses `rs` for code blocks. I'll follow the template exactly.
   All good. Output matches. 
   Proceed. 
   Self-Correction/Refinement during thought: 
   Should I include Parameters/Returns with "None" to strictly follow the template structure but mark them as non-applicable? The prompt says "omit sections that do not apply". I'll omit them. 
   The example in the prompt shows:
   **Parameters:**
   - `param` — description
   **Returns:**
   Description of the return value (functions only).
   I'll just leave them out. 
   Ready. 
   Output matches response. 
   [Output Generation] -> *Proceeds*
   *(Self-Correction/Verification during drafting)*: Wait, the prompt says "Produce EXACTLY this structure (omit sections that do not apply):". So omitting is correct.
   I will generate it now. 
   Output matches the refined draft.✅
   Final Check of the prompt: "Document the following fn `finalize_think_only_shows_excerpt` from `src/app_core/agent_orchestrator_tests/strip_think_tags.rs` (lines 32–38)."
   All good. 
   Output Generation. 
   [Done] 
   *(Note: I'll make sure the formatting exactly matches the requested markdown structure.)*
   ```markdown
   ## finalize_think_only_shows_excerpt

   **Syntax:**
   ```rs
   fn finalize_think_only_shows_excerpt()
   ```

   **Description:**
   Unit test verifying that `finalize_assistant_text` correctly handles input consisting solely of a `";
   let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
   assert!(used_fallback);
   assert!(msg.contains("only reasoning"));
   assert!(msg.contains("The user is asking"));
   ```
   ```
   Matches perfectly. Output matches. 
   Proceeds. 
   [Output Generation] -> *Proceeds* (done)


## finalize_think_only_shows_excerpt

**Syntax:**
```rs
fn finalize_think_only_shows_excerpt()
```

**Description:**
Unit test verifying that `finalize_assistant_text` correctly handles input consisting solely of a `";
let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
assert!(used_fallback);
assert!(msg.contains("only reasoning"));
assert!(msg.contains("The user is asking"));
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [extract_last_think_block_single](extract_last_think_block_single.md)
- [extract_last_think_block_multiple_returns_last](extract_last_think_block_multiple_returns_last.md)
- [extract_last_think_block_none_when_absent](extract_last_think_block_none_when_absent.md)
- [extract_last_think_block_none_when_unclosed](extract_last_think_block_none_when_unclosed.md)
- [finalize_length_stop_reason_gives_actionable_message](finalize_length_stop_reason_gives_actionable_message.md)
- [strips_single_think_block](strips_single_think_block.md)
- [strips_multiple_think_blocks](strips_multiple_think_blocks.md)
- [passthrough_when_no_think_tags](passthrough_when_no_think_tags.md)
<!-- OMEN:SEE_ALSO:END -->
