pub(super) fn strip_think_tags(content: &str) -> String {
    // <think>...</think> blocks are ephemeral reasoning output from models like Qwen3.
    // They are displayed in the UI via streamed chunks but must not be re-fed to the model
    // as history context; on constrained context windows this burns through available tokens.
    let mut out = String::with_capacity(content.len());
    let mut rest = content;
    loop {
        match rest.find("<think>") {
            None => {
                out.push_str(rest);
                break;
            }
            Some(start) => {
                out.push_str(&rest[..start]);
                rest = &rest[start + "<think>".len()..];
                match rest.find("</think>") {
                    Some(end) => rest = &rest[end + "</think>".len()..],
                    None => break, // unclosed tag: drop remainder
                }
            }
        }
    }
    out.trim().to_string()
}

pub(super) fn extract_last_think_block(content: &str) -> Option<String> {
    let mut last: Option<&str> = None;
    let mut rest = content;
    loop {
        match rest.find("<think>") {
            None => break,
            Some(start) => {
                rest = &rest[start + "<think>".len()..];
                match rest.find("</think>") {
                    Some(end) => {
                        last = Some(&rest[..end]);
                        rest = &rest[end + "</think>".len()..];
                    }
                    None => break,
                }
            }
        }
    }
    last.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub(super) fn finalize_assistant_text(
    assistant_accum: &str,
    content: &Option<String>,
    stop_reason: Option<&str>,
    context_length: usize,
) -> (String, bool) {
    let raw = if !assistant_accum.is_empty() {
        assistant_accum.to_string()
    } else {
        content.clone().unwrap_or_default()
    };

    let text = strip_think_tags(&raw);

    if text.trim().is_empty() {
        if let Some(think_excerpt) = extract_last_think_block(&raw) {
            let truncated: String = think_excerpt.chars().take(400).collect();
            let ellipsis = if think_excerpt.chars().count() > 400 {
                "…"
            } else {
                ""
            };
            let msg = format!(
                "[Model produced only reasoning — no spoken response]\n\n{}{}\n\n{}",
                truncated,
                ellipsis,
                empty_assistant_fallback_text(stop_reason, context_length)
            );
            return (msg, true);
        }
        (
            empty_assistant_fallback_text(stop_reason, context_length),
            true,
        )
    } else {
        (text, false)
    }
}

fn empty_assistant_fallback_text(stop_reason: Option<&str>, context_length: usize) -> String {
    match stop_reason {
        Some("length") => format!(
            "OMEN internal note: context limit reached (finish_reason=length, budget={}t). \
             The model ran out of space mid-generation. \
             Reload the model in LM Studio with a larger context window (≥16384 recommended for thinking models).",
            context_length
        ),
        Some(reason) => format!(
            "OMEN internal note: model ended the turn without assistant text (finish_reason={}). Please retry.",
            reason
        ),
        None => {
            "OMEN internal note: model completed without emitting assistant text. Please retry."
                .to_string()
        }
    }
}
