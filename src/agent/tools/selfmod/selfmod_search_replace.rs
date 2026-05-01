/// Apply a list of search/replace blocks to `old_content` sequentially.
///
/// Uses `flexible_search_replace` (exact → blank-line-stripped → relative-indent → fuzzy)
/// so that minor wording/whitespace differences from model-generated search text don't
/// cause hard failures. Falls back to informative errors when no strategy succeeds.
///
/// Priority in `selfmod_plan`: unified_diff > search_replace_blocks > new_content.
pub fn apply_search_replace_blocks(
    path: &str,
    old_content: &str,
    blocks: &[serde_json::Value],
) -> anyhow::Result<String> {
    let mut result = old_content.to_string();

    for (i, block) in blocks.iter().enumerate() {
        let search = block
            .get("search")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("{}: block[{}]: missing 'search' field", path, i))?;
        let replace = block
            .get("replace")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("{}: block[{}]: missing 'replace' field", path, i))?;

        if search.is_empty() {
            return Err(anyhow::anyhow!(
                "{}: block[{}]: 'search' must not be empty",
                path,
                i
            ));
        }

        // Check for ambiguous exact match before attempting flexible matching.
        let exact_count = result.matches(search).count();
        if exact_count > 1 {
            let line_numbers: Vec<usize> = result
                .match_indices(search)
                .map(|(byte_pos, _)| result[..byte_pos].lines().count() + 1)
                .collect();
            return Err(anyhow::anyhow!(
                "{}: block[{}]: search text is ambiguous — found {} matches at lines {:?}.\n\
                 Add more surrounding context lines to make the search text unique.",
                path,
                i,
                exact_count,
                line_numbers
            ));
        }

        // Use flexible matching: exact → blank-line-stripped → relative-indent → fuzzy (0.88).
        // This tolerates minor wording/whitespace differences in model-generated search blocks.
        match crate::agent::search_replace::flexible_search_replace(
            &result, search, replace, true, 0.88,
        )? {
            Some(new_result) => {
                result = new_result;
            }
            None => {
                let preview = &search[..search.len().min(120)];

                // Indentation mismatch hint.
                let first_search_line = search.lines().next().unwrap_or("");
                let search_trimmed = first_search_line.trim_start();
                let search_leading_len =
                    first_search_line.len().saturating_sub(search_trimmed.len());
                let indent_hint = if !search_trimmed.is_empty() {
                    result.lines().enumerate().find_map(|(idx, line)| {
                        if line.trim_start() == search_trimmed {
                            let actual = line.len().saturating_sub(line.trim_start().len());
                            if actual != search_leading_len {
                                Some(format!(
                                    "\nIndentation mismatch: first search line found at file \
                                     line {} but with {} leading space(s) (search block used {}). \
                                     Copy the line verbatim from read_file output.",
                                    idx + 1,
                                    actual,
                                    search_leading_len
                                ))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                } else {
                    None
                };

                let mut msg = format!(
                    "{}: block[{}]: search text not found (exact and fuzzy matching both failed).\n\
                     Copy the text exactly from read_file output, including indentation, or use \
                     a shorter search block (fewer lines) to improve match accuracy.\n\
                     Search text (first 120 chars): {:?}",
                    path, i, preview
                );
                if let Some(hint) = indent_hint {
                    msg.push_str(&hint);
                }
                msg.push_str(
                    "\nAlternative: switch to unified_diff or new_content formats.",
                );
                return Err(anyhow::anyhow!("{}", msg));
            }
        }
    }

    Ok(result)
}
