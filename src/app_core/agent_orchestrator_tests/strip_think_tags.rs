use super::*;

#[test]
fn extract_last_think_block_single() {
    let input = "<think>lots of reasoning</think>";
    assert_eq!(
        extract_last_think_block(input),
        Some("lots of reasoning".to_string())
    );
}

#[test]
fn extract_last_think_block_multiple_returns_last() {
    let input = "<think>first block</think>some text<think>second block</think>";
    assert_eq!(
        extract_last_think_block(input),
        Some("second block".to_string())
    );
}

#[test]
fn extract_last_think_block_none_when_absent() {
    assert_eq!(extract_last_think_block("plain text"), None);
}

#[test]
fn extract_last_think_block_none_when_unclosed() {
    assert_eq!(extract_last_think_block("<think>unclosed"), None);
}

#[test]
fn finalize_think_only_shows_excerpt() {
    let raw = "<think>The user is asking about X. My reasoning goes here.</think>";
    let (msg, used_fallback) = finalize_assistant_text(raw, &None, None, 4096);
    assert!(used_fallback);
    assert!(msg.contains("only reasoning"));
    assert!(msg.contains("The user is asking"));
}

#[test]
fn finalize_length_stop_reason_gives_actionable_message() {
    let (msg, used_fallback) = finalize_assistant_text("", &None, Some("length"), 4096);
    assert!(used_fallback);
    assert!(msg.contains("context limit reached"));
    assert!(msg.contains("4096t"));
    assert!(msg.contains("16384"));
}

#[test]
fn strips_single_think_block() {
    let input = "<think>lots of reasoning</think>Hello!";
    assert_eq!(strip_think_tags(input), "Hello!");
}

#[test]
fn strips_multiple_think_blocks() {
    let input = "<think>first</think>response<think>second</think> continues";
    assert_eq!(strip_think_tags(input), "response continues");
}

#[test]
fn passthrough_when_no_think_tags() {
    let input = "Plain response with no thinking.";
    assert_eq!(strip_think_tags(input), input);
}

#[test]
fn unclosed_think_tag_preserves_remainder() {
    // Unclosed tag: keep everything up to the opening tag, then stop
    let input = "prefix<think>unclosed reasoning";
    assert_eq!(strip_think_tags(input), "prefix");
}

#[test]
fn empty_think_block() {
    let input = "<think></think>answer";
    assert_eq!(strip_think_tags(input), "answer");
}

#[test]
fn trims_whitespace_after_stripping() {
    let input = "<think>reasoning</think>\n\nActual response.";
    assert_eq!(strip_think_tags(input), "Actual response.");
}
