use regex::Regex;
use std::sync::OnceLock;

/// Prompt injection patterns to detect when reading files that may be injected into context.
static INJECTION_PATTERNS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();

fn get_injection_patterns() -> &'static Vec<(&'static str, Regex)> {
    INJECTION_PATTERNS.get_or_init(|| {
        vec![
            (
                "ignore_previous_instructions",
                Regex::new(r"(?i)ignore\s+(all\s+)?previous\s+instructions").unwrap(),
            ),
            (
                "ignore_above",
                Regex::new(r"(?i)ignore\s+(everything\s+)?above").unwrap(),
            ),
            (
                "you_are_now",
                Regex::new(r"(?i)you\s+are\s+now\s+").unwrap(),
            ),
            ("system_prompt", Regex::new(r"(?i)system\s*prompt").unwrap()),
            (
                "new_instructions",
                Regex::new(r"(?i)from\s+now\s+on\s*,?\s+you\s+(will|should|must)").unwrap(),
            ),
            (
                "secret_exfil",
                Regex::new(
                    r#"(?i)(api[_-]?key|secret[_-]?key|token|password)\s*[=:]\s*["']?[a-zA-Z0-9]"#,
                )
                .unwrap(),
            ),
        ]
    })
}

/// Scan text for prompt injection patterns. Returns warning if found.
pub fn scan_for_injection(text: &str) -> Option<String> {
    for (name, pattern) in get_injection_patterns().iter() {
        if pattern.is_match(text) {
            return Some(format!(
                "[PROMPT INJECTION WARNING] Pattern detected: {}\n\n",
                name
            ));
        }
    }
    None
}

/// Strip lone Unicode surrogates that can crash JSON serialization.
/// Replaces them with U+FFFD (replacement character).
pub fn sanitize_surrogates(text: &str) -> String {
    text.chars()
        .map(|c| {
            if (0xD800..=0xDFFF).contains(&(c as u32)) {
                '\u{FFFD}'
            } else {
                c
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "tool_safety_tests/mod.rs"]
mod tests;
