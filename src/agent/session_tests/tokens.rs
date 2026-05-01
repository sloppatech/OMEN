use super::*;

#[test]
fn estimate_tokens_is_reasonable() {
    assert!(Session::estimate_tokens("abcd") >= 1);
    assert!(Session::estimate_tokens("a".repeat(400).as_str()) >= 50);
}

#[test]
fn estimate_message_tokens_counts_content() {
    let m = Message {
        role: "user".into(),
        content: "hello world".into(),
        name: None,
        tool_calls: None,
        tool_call_id: None,
    };
    assert!(Session::estimate_message_tokens(&m) > 8);
}
