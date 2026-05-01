use crate::app_core::context_artifacts::{
    hash_content, ArtifactKind, ArtifactPriority, CompressionMode, ContextArtifact,
};

const MAX_UNIQUE_ERRORS: usize = 8;
const MAX_REPRESENTATIVE_LINES: usize = 20;
const REPETITION_THRESHOLD: usize = 3;

/// Raw shell output plus its compressed summary, linked by content hashes.
pub struct CompressedShellOutput {
    /// The compressed summary exposed to the model.
    pub summary: String,
    /// Retained raw stdout/stderr for audit and drill-down.
    pub raw_stdout: String,
    pub raw_stderr: String,
    pub exit_code: Option<i32>,
    /// SHA-256 of the raw stdout+stderr, so the summary can be traced back.
    pub raw_content_hash: String,
    pub summary_content_hash: String,
}

/// Compress shell command output into a compact summary while retaining the
/// raw artifact. The model receives `summary`; the raw output is kept for
/// audit and explicit drill-down requests.
///
/// Preserves:
/// - exit status
/// - changed-file counts and representative names
/// - top unique error lines (up to MAX_UNIQUE_ERRORS)
/// - error spans and causal lines
/// - omitted-count annotations for repeated/low-signal lines
pub fn compress_shell_output(
    stdout: &str,
    stderr: &str,
    exit_code: Option<i32>,
) -> CompressedShellOutput {
    let raw_combined = format!("stdout:\n{}\nstderr:\n{}", stdout, stderr);
    let raw_content_hash = hash_content(&raw_combined);

    let summary = build_summary(stdout, stderr, exit_code);
    let summary_content_hash = hash_content(&summary);

    CompressedShellOutput {
        summary,
        raw_stdout: stdout.to_string(),
        raw_stderr: stderr.to_string(),
        exit_code,
        raw_content_hash,
        summary_content_hash,
    }
}

/// Convert a `CompressedShellOutput` into a `ContextArtifact` for prompt assembly.
pub fn to_artifact(
    source: impl Into<String>,
    compressed: CompressedShellOutput,
    prefer_compressed: bool,
) -> ContextArtifact {
    let (kind, content, mode) = if prefer_compressed {
        (
            ArtifactKind::ShellSummary,
            compressed.summary.clone(),
            CompressionMode::Map,
        )
    } else {
        (
            ArtifactKind::RawCommand,
            format!(
                "stdout:\n{}\nstderr:\n{}",
                compressed.raw_stdout, compressed.raw_stderr
            ),
            CompressionMode::Raw,
        )
    };

    ContextArtifact::new(kind, source, content, mode, ArtifactPriority::Medium)
        .with_basis(compressed.raw_content_hash)
        .with_provenance("compress_shell_output")
}

fn build_summary(stdout: &str, stderr: &str, exit_code: Option<i32>) -> String {
    let mut parts: Vec<String> = Vec::new();

    // Exit status line.
    match exit_code {
        Some(0) => parts.push("exit: 0 (success)".to_string()),
        Some(code) => parts.push(format!("exit: {} (failure)", code)),
        None => {}
    }

    // Summarize stderr first — usually more signal.
    if !stderr.trim().is_empty() {
        let stderr_summary = summarize_stream(stderr, "stderr");
        if !stderr_summary.is_empty() {
            parts.push(stderr_summary);
        }
    }

    // Summarize stdout.
    if !stdout.trim().is_empty() {
        let stdout_summary = summarize_stream(stdout, "stdout");
        if !stdout_summary.is_empty() {
            parts.push(stdout_summary);
        }
    }

    if parts.is_empty() {
        return "(no output)".to_string();
    }

    parts.join("\n")
}

fn summarize_stream(text: &str, label: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return String::new();
    }

    let total = lines.len();

    // Classify lines.
    let error_lines: Vec<&str> = lines.iter().filter(|l| is_error_line(l)).copied().collect();

    let path_listing_count = lines.iter().filter(|l| looks_like_path_listing(l)).count();

    // Deduplicate errors while preserving order.
    let unique_errors = dedup_preserve_order(&error_lines);

    let mut out = Vec::new();
    out.push(format!("[{}: {} lines]", label, total));

    // Collapsed path listing.
    if path_listing_count > 5 {
        let non_path: Vec<&str> = lines
            .iter()
            .filter(|l| !looks_like_path_listing(l))
            .copied()
            .collect();
        out.push(format!(
            "  ({} path/listing lines collapsed)",
            path_listing_count
        ));
        if !non_path.is_empty() {
            for l in non_path.iter().take(MAX_REPRESENTATIVE_LINES) {
                out.push(format!("  {}", l));
            }
            let remaining = non_path.len().saturating_sub(MAX_REPRESENTATIVE_LINES);
            if remaining > 0 {
                out.push(format!("  ... ({} more lines omitted)", remaining));
            }
        }
    } else if unique_errors.is_empty() {
        // Low-signal output: show first N lines + omission count.
        let shown = lines.len().min(MAX_REPRESENTATIVE_LINES);
        for l in &lines[..shown] {
            out.push(format!("  {}", l));
        }
        let omitted = total.saturating_sub(shown);
        if omitted > 0 {
            out.push(format!("  ... ({} lines omitted)", omitted));
        }
    } else {
        // Errors present: show unique errors prominently.
        let shown_errors = unique_errors.len().min(MAX_UNIQUE_ERRORS);
        out.push(format!(
            "  {} unique error(s) (showing {}):",
            unique_errors.len(),
            shown_errors
        ));
        for e in &unique_errors[..shown_errors] {
            out.push(format!("  ! {}", e));
        }
        if unique_errors.len() > MAX_UNIQUE_ERRORS {
            out.push(format!(
                "  ... ({} additional errors omitted)",
                unique_errors.len() - MAX_UNIQUE_ERRORS
            ));
        }

        // Include a small window of non-error context lines around errors.
        let context = causal_context(&lines, &error_lines, 2);
        if !context.is_empty() {
            out.push("  context:".to_string());
            for l in context.iter().take(8) {
                out.push(format!("    {}", l));
            }
        }
    }

    out.join("\n")
}

fn is_error_line(line: &str) -> bool {
    let lower = line.to_lowercase();
    lower.contains("error")
        || lower.contains("failed")
        || lower.contains("fatal")
        || lower.contains("panic")
        || lower.contains("cannot")
        || lower.contains("no such file")
        || lower.contains("permission denied")
        || lower.starts_with("^")
        || line.contains("FAILED")
        || line.contains("ERROR")
}

fn looks_like_path_listing(line: &str) -> bool {
    let trimmed = line.trim();
    (trimmed.starts_with('/') || trimmed.starts_with("./") || trimmed.starts_with("../"))
        && !trimmed.contains(' ')
        && trimmed.len() > 3
}

fn dedup_preserve_order<'a>(lines: &[&'a str]) -> Vec<&'a str> {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();
    for &line in lines {
        let normalized = line.trim();
        if seen.insert(normalized) {
            result.push(line);
        }
        if result.len() >= MAX_UNIQUE_ERRORS * 2 {
            break;
        }
    }
    result
}

/// Return lines near error lines (up to `context_radius` lines before/after each error).
/// Deduplicates and caps at a reasonable size.
fn causal_context<'a>(
    all_lines: &[&'a str],
    error_lines: &[&'a str],
    radius: usize,
) -> Vec<&'a str> {
    if error_lines.is_empty() {
        return Vec::new();
    }

    let error_set: std::collections::HashSet<&str> = error_lines.iter().copied().collect();
    let mut indices: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();

    for (i, line) in all_lines.iter().enumerate() {
        if error_set.contains(*line) {
            let start = i.saturating_sub(radius);
            let end = (i + radius + 1).min(all_lines.len());
            for j in start..end {
                indices.insert(j);
            }
        }
    }

    indices
        .into_iter()
        .filter(|&i| !error_set.contains(all_lines[i]))
        .map(|i| all_lines[i])
        .take(REPETITION_THRESHOLD * 4)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exit_code_preserved() {
        let result = compress_shell_output("ok", "", Some(1));
        assert!(result.summary.contains("exit: 1"));
        assert_eq!(result.exit_code, Some(1));
    }

    #[test]
    fn error_lines_surfaced() {
        let stderr = "error: type mismatch\nerror: type mismatch\nsome noise\nerror: other issue";
        let result = compress_shell_output("", stderr, Some(1));
        assert!(result.summary.contains("unique error"));
        // Deduplication: "type mismatch" appears once.
        let count = result.summary.matches("type mismatch").count();
        assert_eq!(count, 1);
    }

    #[test]
    fn path_listings_collapsed() {
        let stdout = "/a/b/c\n/d/e/f\n/g/h/i\n/j/k/l\n/m/n/o\n/p/q/r\n";
        let result = compress_shell_output(stdout, "", Some(0));
        assert!(result.summary.contains("path/listing lines collapsed"));
    }

    #[test]
    fn raw_output_retained() {
        let result = compress_shell_output("hello world", "err line", Some(0));
        assert_eq!(result.raw_stdout, "hello world");
        assert_eq!(result.raw_stderr, "err line");
    }

    #[test]
    fn hashes_differ_for_summary_vs_raw() {
        let result = compress_shell_output("some output", "", Some(0));
        assert_ne!(result.raw_content_hash, result.summary_content_hash);
    }
}
