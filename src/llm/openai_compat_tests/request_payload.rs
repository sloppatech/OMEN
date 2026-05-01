use crate::llm::Message;

use super::super::types::ChatRequest;

#[test]
fn chat_request_omits_empty_stop_sequences() {
    let request = ChatRequest {
        model: "test-model".to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: "hello".to_string(),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }],
        stream: false,
        temperature: 0.7,
        stop: Vec::new(),
        tools: Vec::new(),
    };

    let body = serde_json::to_value(request).expect("serialize chat request");

    assert!(body.get("stop").is_none());
}

#[test]
fn chat_request_serializes_stop_sequences() {
    let request = ChatRequest {
        model: "test-model".to_string(),
        messages: vec![Message {
            role: "user".to_string(),
            content: "hello".to_string(),
            name: None,
            tool_calls: None,
            tool_call_id: None,
        }],
        stream: true,
        temperature: 0.7,
        stop: vec!["<|channel>".to_string(), "<end_of_turn>".to_string()],
        tools: Vec::new(),
    };

    let body = serde_json::to_value(request).expect("serialize chat request");

    assert_eq!(
        body["stop"],
        serde_json::json!(["<|channel>", "<end_of_turn>"])
    );
}
