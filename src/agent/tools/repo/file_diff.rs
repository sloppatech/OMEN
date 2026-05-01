pub struct FileDiffTool;
#[async_trait]
impl Tool for FileDiffTool {
    fn name(&self) -> &str { "file_diff" }
    fn description(&self) -> &str { "Show a unified diff between the current content of a file and a proposed new version. Use this to preview changes before calling write_file or search_replace, so the user and you can review exactly what will change." }
    fn schema(&self) -> serde_json::Value {
        serde_json::json!({
            "type": "object",
            "properties": {
                "path": { "type": "string", "description": "Path to the existing file." },
                "new_content": { "type": "string", "description": "The proposed new content to diff against the current file." },
                "context_lines": { "type": "integer", "description": "Lines of context around each change (default 3)." }
            },
            "required": ["path", "new_content"]
        })
    }
    async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, _config: &Config) -> Result<String> {
        let path_str = args["path"].as_str().ok_or_else(|| anyhow::anyhow!("Missing path"))?;
        let new_content = args["new_content"].as_str().ok_or_else(|| anyhow::anyhow!("Missing new_content"))?;
        let context = args["context_lines"].as_u64().unwrap_or(3) as usize;

        let path = validate_path(path_str, security)?;
        let old_content = std::fs::read_to_string(&path)
            .unwrap_or_else(|_| String::new());

        if old_content == new_content {
            return Ok("No changes — new_content is identical to the current file.".to_string());
        }

        // Produce a unified diff manually (no external diff binary needed).
        let old_lines: Vec<&str> = old_content.lines().collect();
        let new_lines: Vec<&str> = new_content.lines().collect();

        let mut out = format!("--- {}\n+++ {} (proposed)\n", path_str, path_str);
        let hunks = unified_diff_hunks(&old_lines, &new_lines, context);
        if hunks.is_empty() {
            return Ok("No line-level differences detected.".to_string());
        }
        out.push_str(&hunks);
        Ok(out)
    }
}

/// Produces a unified-diff string for two slices of lines with the given context.
fn unified_diff_hunks(old: &[&str], new: &[&str], ctx: usize) -> String {
    // Build edit script: true = same, false = different.
    // Use a simple LCS-based diff (Myers' O(ND) for small files; linear scan for large).
    let m = old.len();
    let n = new.len();

    // Compute LCS lengths (DP table, only keep two rows).
    let mut dp = vec![vec![0usize; n + 1]; m + 1];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            dp[i][j] = if old[i] == new[j] {
                dp[i + 1][j + 1] + 1
            } else {
                dp[i + 1][j].max(dp[i][j + 1])
            };
        }
    }

    // Trace back to build edit ops: ('=', old_i), ('-', old_i), ('+', new_j)
    #[derive(Clone)]
    enum Op { Same(usize, usize), Del(usize), Add(usize) }
    let mut ops: Vec<Op> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < m || j < n {
        if i < m && j < n && old[i] == new[j] {
            ops.push(Op::Same(i, j));
            i += 1; j += 1;
        } else if j < n && (i >= m || dp[i][j + 1] >= dp[i + 1][j]) {
            ops.push(Op::Add(j));
            j += 1;
        } else {
            ops.push(Op::Del(i));
            i += 1;
        }
    }

    // Split into hunks with context.
    let mut out = String::new();
    let len = ops.len();
    let mut k = 0;
    while k < len {
        // Find next non-Same op.
        if matches!(ops[k], Op::Same(..)) { k += 1; continue; }
        // Hunk start: go back `ctx` same-ops.
        let hunk_start = if k >= ctx { k - ctx } else { 0 };
        // Extend hunk until ctx same-ops after last change.
        let mut end = k;
        while end < len {
            if matches!(ops[end], Op::Same(..)) {
                // Count consecutive Same ops.
                let mut same_run = 0;
                let mut e2 = end;
                while e2 < len && matches!(ops[e2], Op::Same(..)) { same_run += 1; e2 += 1; }
                if same_run > ctx * 2 { break; }
                end = e2;
            } else {
                end += 1;
            }
        }
        let hunk_end = (end + ctx).min(len);

        // Collect old/new line numbers.
        let old_start = match &ops[hunk_start] {
            Op::Same(oi, _) | Op::Del(oi) => *oi + 1,
            Op::Add(_) => {
                // Find previous old index.
                ops[..hunk_start].iter().rev().find_map(|o| match o { Op::Same(oi,_)|Op::Del(oi) => Some(*oi+1), _ => None }).unwrap_or(1)
            }
        };
        let new_start = match &ops[hunk_start] {
            Op::Same(_, ni) | Op::Add(ni) => *ni + 1,
            Op::Del(_) => {
                ops[..hunk_start].iter().rev().find_map(|o| match o { Op::Same(_,ni)|Op::Add(ni) => Some(*ni+1), _ => None }).unwrap_or(1)
            }
        };

        let old_count = ops[hunk_start..hunk_end].iter().filter(|o| !matches!(o, Op::Add(_))).count();
        let new_count = ops[hunk_start..hunk_end].iter().filter(|o| !matches!(o, Op::Del(_))).count();

        out.push_str(&format!("@@ -{},{} +{},{} @@\n", old_start, old_count, new_start, new_count));
        for op in &ops[hunk_start..hunk_end] {
            match op {
                Op::Same(oi, _) => out.push_str(&format!(" {}\n", old[*oi])),
                Op::Del(oi)     => out.push_str(&format!("-{}\n", old[*oi])),
                Op::Add(ni)     => out.push_str(&format!("+{}\n", new[*ni])),
            }
        }
        k = hunk_end;
    }
    out
}

