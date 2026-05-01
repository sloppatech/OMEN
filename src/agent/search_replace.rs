use anyhow::Result;

#[derive(Debug, Clone, Copy)]
pub struct Preproc {
    pub strip_blank_lines: bool,
    pub relative_indent: bool,
}

pub fn flexible_search_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    fuzzy_threshold: f32,
) -> Result<Option<String>> {
    let strategies: &[fn(&str, &str, &str, bool, f32) -> Option<String>] =
        &[exact_search_and_replace, fuzzy_block_replace];

    let preprocs = [
        Preproc {
            strip_blank_lines: false,
            relative_indent: false,
        },
        Preproc {
            strip_blank_lines: true,
            relative_indent: false,
        },
        Preproc {
            strip_blank_lines: false,
            relative_indent: true,
        },
        Preproc {
            strip_blank_lines: true,
            relative_indent: true,
        },
    ];

    for strategy in strategies {
        for preproc in preprocs {
            if let Some(res) = try_strategy(
                original,
                search,
                replace,
                *strategy,
                preproc,
                require_unique,
                fuzzy_threshold,
            )? {
                return Ok(Some(res));
            }
        }
    }
    Ok(None)
}

fn try_strategy(
    original: &str,
    search: &str,
    replace: &str,
    strategy: fn(&str, &str, &str, bool, f32) -> Option<String>,
    preproc: Preproc,
    require_unique: bool,
    fuzzy_threshold: f32,
) -> Result<Option<String>> {
    let mut o = ensure_trailing_newline(original);
    let mut s = ensure_trailing_newline(search);
    let mut r = ensure_trailing_newline(replace);

    if preproc.strip_blank_lines {
        o = strip_blank_lines(&o);
        s = strip_blank_lines(&s);
        r = strip_blank_lines(&r);
    }

    if preproc.relative_indent {
        let mut ri = RelativeIndenter::new(&[&o, &s, &r])?;
        o = ri.make_relative(&o)?;
        s = ri.make_relative(&s)?;
        r = ri.make_relative(&r)?;

        let res = strategy(&o, &s, &r, require_unique, fuzzy_threshold);
        let Some(res) = res else {
            return Ok(None);
        };
        let abs = ri.make_absolute(&res)?;
        return Ok(Some(abs));
    }

    Ok(strategy(&o, &s, &r, require_unique, fuzzy_threshold))
}

fn ensure_trailing_newline(s: &str) -> String {
    if s.ends_with('\n') {
        s.to_string()
    } else {
        let mut out = s.to_string();
        out.push('\n');
        out
    }
}

fn strip_blank_lines(s: &str) -> String {
    // Match Aider behavior: strip leading/trailing '\n' then add one newline back.
    let trimmed = s.trim_matches('\n');
    let mut out = trimmed.to_string();
    out.push('\n');
    out
}

fn exact_search_and_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    _fuzzy_threshold: f32,
) -> Option<String> {
    if search.trim().is_empty() {
        return None;
    }
    let count = original.matches(search).count();
    if count == 0 {
        return None;
    }
    if require_unique && count > 1 {
        return None;
    }
    Some(original.replace(search, replace))
}

fn fuzzy_block_replace(
    original: &str,
    search: &str,
    replace: &str,
    require_unique: bool,
    fuzzy_threshold: f32,
) -> Option<String> {
    if search.trim().is_empty() {
        return None;
    }

    // If exact match exists (even if non-unique), prefer exact handling.
    let count = original.matches(search).count();
    if count > 0 {
        if require_unique && count > 1 {
            return None;
        }
        return Some(original.replace(search, replace));
    }

    let search_lines: Vec<&str> = split_lines(search);
    if search_lines.is_empty() {
        return None;
    }
    let replace_lines: Vec<&str> = split_lines(replace);
    let original_lines: Vec<&str> = split_lines(original);

    // Pick an anchor line: longest non-empty trimmed line.
    let mut anchor_idx: Option<usize> = None;
    let mut anchor_line: &str = "";
    for (i, l) in search_lines.iter().enumerate() {
        let t = l.trim_end();
        if t.trim().is_empty() {
            continue;
        }
        if t.len() > anchor_line.len() {
            anchor_line = t;
            anchor_idx = Some(i);
        }
    }
    let anchor_idx = anchor_idx?;

    let mut best: Option<(usize, f32)> = None; // (start, score)
    let slack = (search_lines.len() / 3).max(6);
    let threshold = fuzzy_threshold.clamp(0.5, 0.99);

    for (pos, ol) in original_lines.iter().enumerate() {
        if ol.trim_end() != anchor_line {
            continue;
        }
        let start = pos.saturating_sub(anchor_idx);

        let score = score_window(&original_lines, start, &search_lines, slack);
        if score >= threshold {
            match best {
                None => best = Some((start, score)),
                Some((_, best_score)) if score > best_score => best = Some((start, score)),
                _ => {}
            }
        }
    }

    let (start, _score) = best?;
    let end = (start + search_lines.len()).min(original_lines.len());
    let mut out = String::new();
    for l in &original_lines[..start] {
        out.push_str(l);
    }
    for l in &replace_lines {
        out.push_str(l);
    }
    for l in &original_lines[end..] {
        out.push_str(l);
    }
    Some(out)
}

fn split_lines(s: &str) -> Vec<&str> {
    // Keep line endings like the python implementation.
    let mut out = Vec::new();
    let mut start = 0usize;
    for (i, b) in s.as_bytes().iter().enumerate() {
        if *b == b'\n' {
            out.push(&s[start..=i]);
            start = i + 1;
        }
    }
    if start < s.len() {
        out.push(&s[start..]);
    }
    out
}

fn score_window(original_lines: &[&str], start: usize, search_lines: &[&str], slack: usize) -> f32 {
    let max_end = (start + search_lines.len() + slack).min(original_lines.len());
    let window = &original_lines[start..max_end];

    let significant: Vec<&str> = search_lines
        .iter()
        .copied()
        .filter(|l| !l.trim().is_empty())
        .collect();
    if significant.is_empty() {
        return 0.0;
    }

    // Greedy subsequence match within the window.
    let mut j = 0usize;
    let mut matched = 0usize;
    for s in &significant {
        let s = s.trim_end();
        while j < window.len() {
            if window[j].trim_end() == s {
                matched += 1;
                j += 1;
                break;
            }
            j += 1;
        }
    }
    matched as f32 / (significant.len() as f32)
}

struct RelativeIndenter {
    marker: char,
}

impl RelativeIndenter {
    fn new(texts: &[&str]) -> Result<Self> {
        let mut used = std::collections::HashSet::new();
        for t in texts {
            for ch in t.chars() {
                used.insert(ch);
            }
        }

        let arrow = '←';
        if !used.contains(&arrow) {
            return Ok(Self { marker: arrow });
        }

        for codepoint in (0x10000u32..=0x10FFFFu32).rev() {
            if let Some(ch) = char::from_u32(codepoint) {
                if !used.contains(&ch) {
                    return Ok(Self { marker: ch });
                }
            }
        }

        Err(anyhow::anyhow!("Could not find a unique outdent marker"))
    }

    fn make_relative(&mut self, text: &str) -> Result<String> {
        if text.chars().any(|c| c == self.marker) {
            return Err(anyhow::anyhow!(
                "Text already contains the outdent marker: {}",
                self.marker
            ));
        }

        let lines = split_lines(text);
        let mut out = String::new();
        let mut prev_indent = String::new();

        for line in lines {
            let line_wo_end = line.trim_end_matches(&['\n', '\r'][..]);
            let len_indent = line_wo_end.len() - line_wo_end.trim_start().len();
            let indent = &line[..len_indent];
            let change = len_indent as isize - prev_indent.len() as isize;

            let cur_indent = if change > 0 {
                let change = change as usize;
                let i = indent.len().saturating_sub(change);
                indent[i..].to_string()
            } else if change < 0 {
                std::iter::repeat(self.marker)
                    .take((-change) as usize)
                    .collect()
            } else {
                String::new()
            };

            out.push_str(&cur_indent);
            out.push('\n');
            out.push_str(&line[len_indent..]);

            prev_indent = indent.to_string();
        }

        Ok(out)
    }

    fn make_absolute(&mut self, text: &str) -> Result<String> {
        let lines = split_lines(text);
        if lines.len() % 2 != 0 {
            return Err(anyhow::anyhow!("Relative-indented text has odd line count"));
        }

        let mut out = String::new();
        let mut prev_indent = String::new();
        let mut i = 0usize;
        while i < lines.len() {
            let dent = lines[i].trim_end_matches(&['\n', '\r'][..]);
            let non_indent = lines[i + 1];
            i += 2;

            let cur_indent = if dent.chars().all(|c| c == self.marker) && !dent.is_empty() {
                let len_outdent = dent.chars().count();
                let new_len = prev_indent.chars().count().saturating_sub(len_outdent);
                prev_indent.chars().take(new_len).collect::<String>()
            } else {
                let mut s = prev_indent.clone();
                s.push_str(dent);
                s
            };

            if non_indent.trim_matches(&['\n', '\r'][..]).is_empty() {
                out.push_str(non_indent);
            } else {
                out.push_str(&cur_indent);
                out.push_str(non_indent);
            }

            prev_indent = cur_indent;
        }

        if out.chars().any(|c| c == self.marker) {
            return Err(anyhow::anyhow!(
                "Error transforming text back to absolute indents"
            ));
        }

        Ok(out)
    }
}

#[cfg(test)]
#[path = "search_replace_tests/mod.rs"]
mod tests;
