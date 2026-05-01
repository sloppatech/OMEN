use crate::agent::tools::ToolCall;

pub fn parse_tool_calls(content: &Option<String>) -> Vec<ToolCall> {
    let mut tool_calls = Vec::new();
    let Some(ref c) = content else {
        return tool_calls;
    };
    let Ok(json) = serde_json::from_str::<serde_json::Value>(c) else {
        return tool_calls;
    };
    let Some(choices) = json.get("choices") else {
        return tool_calls;
    };
    let Some(msg) = choices.get(0).and_then(|c| c.get("message")) else {
        return tool_calls;
    };
    let Some(tcs) = msg.get("tool_calls") else {
        return tool_calls;
    };

    let Ok(parsed) =
        serde_json::from_value::<Vec<crate::llm::openai_compat::ApiToolCall>>(tcs.clone())
    else {
        return tool_calls;
    };
    for tc in parsed {
        let args = serde_json::from_str(&tc.function.arguments)
            .unwrap_or_else(|_| serde_json::Value::String(tc.function.arguments.clone()));
        tool_calls.push(ToolCall {
            name: tc.function.name,
            arguments: args,
            id: tc.id,
        });
    }
    tool_calls
}
