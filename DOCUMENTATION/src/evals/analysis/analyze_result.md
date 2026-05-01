## analyze_result

**Syntax:**
```rs
pub async fn analyze_result(result: &EvalResult) -> Result<EvalAnalysis>
```

**Description:**
Asynchronously processes an evaluation result to generate a comprehensive analysis report, including trend summaries, identified root causes, and actionable next steps based on heuristic matching for specific evaluation IDs.

**Parameters:**
- `result` — A reference to the `EvalResult` containing the execution outcome, score, and failure logs to be analyzed.

**Returns:**
A `Result` containing an `EvalAnalysis` structure populated with synthesized diagnostic information, including summaries, root causes, and recommendations.

**Example:**
```rs
let result = EvalResult {
    eval_id: "EXP_001_menu_toggle".to_string(),
    passed: false,
    score: 0.0,
    failures: vec!["Security menu missing".to_string()],
    ..Default::default()
};

let analysis = analyze_result(&result).await?;
println!("Summary: {}", analysis.summary);
// Output includes identified root causes and next steps for the specific eval_id
```
