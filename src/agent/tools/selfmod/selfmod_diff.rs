fn selfmod_unified_diff_text(path: &str, old_content: &str, new_content: &str, ctx: usize) -> String {
    if old_content == new_content {
        return format!("--- {}\n+++ {} (proposed)\n(no changes)\n", path, path);
    }
    let old_lines: Vec<&str> = old_content.lines().collect();
    let new_lines: Vec<&str> = new_content.lines().collect();
    let mut out = format!("--- {}\n+++ {} (proposed)\n", path, path);
    out.push_str(&selfmod_unified_diff_hunks(&old_lines, &new_lines, ctx));
    out
}

fn apply_unified_diff(path: &str, old_content: &str, unified_diff: &str) -> Result<String> {
    #[derive(Debug)]
    struct Hunk {
        old_start: usize, // 1-based
        lines: Vec<String>,
    }

    fn parse_hunk_header(s: &str) -> Result<(usize, usize, usize, usize)> {
        // Example: "@@ -3,2 +3,3 @@ optional"
        let s = s
            .strip_prefix("@@")
            .and_then(|x| x.strip_suffix("@@").or_else(|| x.split("@@").next()))
            .unwrap_or(s)
            .trim();
        let mut parts = s.split_whitespace();
        let old_part = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("Invalid hunk header"))?;
        let new_part = parts
            .next()
            .ok_or_else(|| anyhow::anyhow!("Invalid hunk header"))?;

        let parse_range = |p: &str, prefix: char| -> Result<(usize, usize)> {
            let p = p
                .strip_prefix(prefix)
                .ok_or_else(|| anyhow::anyhow!("Invalid hunk header range"))?;
            let mut it = p.split(',');
            let start = it
                .next()
                .ok_or_else(|| anyhow::anyhow!("Invalid hunk header range"))?
                .parse::<usize>()?;
            let count = it
                .next()
                .map(|c| c.parse::<usize>())
                .transpose()?
                .unwrap_or(1);
            Ok((start, count))
        };

        let (old_start, old_count) = parse_range(old_part, '-')?;
        let (new_start, new_count) = parse_range(new_part, '+')?;
        Ok((old_start, old_count, new_start, new_count))
    }

    // Note: use `.lines()` to match `selfmod_unified_diff_text` behavior.
    let old_lines: Vec<&str> = old_content.lines().collect();

    let mut hunks: Vec<Hunk> = Vec::new();
    let mut current: Option<Hunk> = None;
    for raw in unified_diff.lines() {
        if raw.starts_with("@@") {
            if let Some(h) = current.take() {
                hunks.push(h);
            }
            let (old_start, _old_count, _new_start, _new_count) = parse_hunk_header(raw)?;
            current = Some(Hunk {
                old_start,
                lines: Vec::new(),
            });
            continue;
        }
        // Ignore diff file headers and other metadata before the first hunk.
        if current.is_none() {
            continue;
        }
        current.as_mut().unwrap().lines.push(raw.to_string());
    }
    if let Some(h) = current.take() {
        hunks.push(h);
    }

    if hunks.is_empty() {
        // Accept "(no changes)" style diffs.
        if unified_diff.contains("(no changes)") {
            return Ok(old_content.to_string());
        }
        return Err(anyhow::anyhow!(
            "Invalid unified_diff for {}: no hunks found",
            path
        ));
    }

    // Search old_lines for the best position to apply a hunk, using context+deletion
    // lines as the match pattern. Returns the adjusted 0-based start index.
    // Falls back to `hint` if no match is found within the window.
    let find_hunk_offset = |hunk_lines: &[String], hint: usize, window: usize| -> usize {
        let pattern: Vec<&str> = hunk_lines
            .iter()
            .filter(|l| matches!(l.chars().next(), Some(' ') | Some('-')))
            .map(|l| if l.is_empty() { "" } else { &l[1..] })
            .collect();
        if pattern.is_empty() {
            return hint;
        }
        let lo = hint.saturating_sub(window);
        let hi = (hint + window + 1).min(old_lines.len().saturating_sub(pattern.len()) + 1);
        for start in lo..hi {
            if start + pattern.len() > old_lines.len() {
                break;
            }
            if pattern
                .iter()
                .enumerate()
                .all(|(i, &p)| old_lines.get(start + i).copied().unwrap_or("") == p)
            {
                return start;
            }
        }
        hint
    };

    let mut out: Vec<String> = Vec::new();
    let mut old_i: usize = 0;
    for hunk in hunks {
        let hint_old_i = hunk.old_start.saturating_sub(1);
        if hint_old_i > old_lines.len() {
            return Err(anyhow::anyhow!(
                "Invalid unified_diff for {}: hunk old_start beyond file end",
                path
            ));
        }
        // Clamp to file length and ensure we never go backwards (already-consumed lines).
        let target_old_i = find_hunk_offset(&hunk.lines, hint_old_i, 50)
            .min(old_lines.len())
            .max(old_i);
        // Copy unchanged prefix up to located hunk start.
        for l in &old_lines[old_i..target_old_i] {
            out.push((*l).to_string());
        }
        old_i = target_old_i;

        for l in hunk.lines {
            if l.starts_with("\\") {
                // "\ No newline at end of file" – ignore (best-effort).
                continue;
            }
            let (tag, body) = l.split_at(1);
            match tag {
                " " => {
                    // Context lines: offset search already located this hunk.
                    // Push the actual file line (authoritative) and advance.
                    // Guard against model diffs that have more context than the file.
                    if old_i < old_lines.len() {
                        out.push(old_lines[old_i].to_string());
                        old_i += 1;
                    }
                }
                "-" => {
                    // Deletion lines: use trimmed comparison to tolerate minor
                    // whitespace differences in model-generated diffs.
                    if old_i < old_lines.len() {
                        let actual = old_lines[old_i];
                        if actual.trim() != body.trim() {
                            // Include surrounding actual file lines so the model can
                            // reconstruct a correct diff without re-reading the file.
                            let ctx_start = old_i.saturating_sub(4);
                            let ctx_end = (old_i + 5).min(old_lines.len());
                            let ctx_lines: String = old_lines[ctx_start..ctx_end]
                                .iter()
                                .enumerate()
                                .map(|(i, l)| {
                                    let lineno = ctx_start + i + 1;
                                    if ctx_start + i == old_i {
                                        format!("{:>4} > {}\n", lineno, l)
                                    } else {
                                        format!("{:>4}   {}\n", lineno, l)
                                    }
                                })
                                .collect();
                            return Err(anyhow::anyhow!(
                                "Unified diff delete mismatch for {} at line {}.\n\
                                 Diff says delete: {:?}\n\
                                 File actually has: {:?}\n\
                                 Actual file context (line {} marked with >):\n{}\
                                 Use new_content for a full rewrite, or fix the diff lines above.",
                                path,
                                old_i + 1,
                                body,
                                actual,
                                old_i + 1,
                                ctx_lines
                            ));
                        }
                        old_i += 1;
                    }
                }
                "+" => {
                    out.push(body.to_string());
                }
                _ => {
                    return Err(anyhow::anyhow!(
                        "Invalid unified_diff for {}: unexpected hunk line {:?}",
                        path,
                        l
                    ));
                }
            }
        }
    }
    // Copy remaining tail (clamp in case hunk processing advanced old_i past end).
    for l in &old_lines[old_i.min(old_lines.len())..] {
        out.push((*l).to_string());
    }

    let mut s = out.join("\n");
    if old_content.ends_with('\n') {
        s.push('\n');
    }
    Ok(s)
}

fn selfmod_unified_diff_hunks(old: &[&str], new: &[&str], ctx: usize) -> String {
    let m = old.len();
    let n = new.len();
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

    #[derive(Clone)]
    enum Op {
        Same(usize, usize),
        Del(usize),
        Add(usize),
    }

    let mut ops: Vec<Op> = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < m || j < n {
        if i < m && j < n && old[i] == new[j] {
            ops.push(Op::Same(i, j));
            i += 1;
            j += 1;
        } else if j < n && (i >= m || dp[i][j + 1] >= dp[i + 1][j]) {
            ops.push(Op::Add(j));
            j += 1;
        } else {
            ops.push(Op::Del(i));
            i += 1;
        }
    }

    let mut out = String::new();
    let len = ops.len();
    let mut k = 0;
    while k < len {
        if matches!(ops[k], Op::Same(..)) {
            k += 1;
            continue;
        }
        let hunk_start = if k >= ctx { k - ctx } else { 0 };
        let mut end = k;
        while end < len {
            if matches!(ops[end], Op::Same(..)) {
                let mut same_run = 0;
                let mut e2 = end;
                while e2 < len && matches!(ops[e2], Op::Same(..)) {
                    same_run += 1;
                    e2 += 1;
                }
                if same_run > ctx * 2 {
                    break;
                }
                end = e2;
            } else {
                end += 1;
            }
        }
        let hunk_end = (end + ctx).min(len);

        let old_start = match &ops[hunk_start] {
            Op::Same(oi, _) | Op::Del(oi) => *oi + 1,
            Op::Add(_) => ops[..hunk_start]
                .iter()
                .rev()
                .find_map(|o| match o {
                    Op::Same(oi, _) | Op::Del(oi) => Some(*oi + 1),
                    _ => None,
                })
                .unwrap_or(1),
        };
        let new_start = match &ops[hunk_start] {
            Op::Same(_, ni) | Op::Add(ni) => *ni + 1,
            Op::Del(_) => ops[..hunk_start]
                .iter()
                .rev()
                .find_map(|o| match o {
                    Op::Same(_, ni) | Op::Add(ni) => Some(*ni + 1),
                    _ => None,
                })
                .unwrap_or(1),
        };

        let old_count = ops[hunk_start..hunk_end]
            .iter()
            .filter(|o| !matches!(o, Op::Add(_)))
            .count();
        let new_count = ops[hunk_start..hunk_end]
            .iter()
            .filter(|o| !matches!(o, Op::Del(_)))
            .count();

        out.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            old_start, old_count, new_start, new_count
        ));
        for op in &ops[hunk_start..hunk_end] {
            match op {
                Op::Same(oi, _) => out.push_str(&format!(" {}\n", old[*oi])),
                Op::Del(oi) => out.push_str(&format!("-{}\n", old[*oi])),
                Op::Add(ni) => out.push_str(&format!("+{}\n", new[*ni])),
            }
        }
        k = hunk_end;
    }
    out
}

