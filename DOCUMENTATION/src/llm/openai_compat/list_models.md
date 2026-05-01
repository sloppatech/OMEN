## list_models

**Syntax:**  
```rs
pub async fn list_models(&self) -> Result<Vec<String>>
```

**Description:**  
Retrieves a list of model identifiers from the LM Studio server by fetching full model metadata and extracting unique IDs.

**Returns:**  
On success, returns `Ok` containing a vector of model ID strings; on failure, returns an error indicating why retrieval failed.

**Example:**  
```rs
let client = OpenAiCompatClient::new();
let models = client.list_models().await?;
println!("Available models: {:?}", models);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [list_models_full](list_models_full.md)
- [list_models](list_models_2.md)
- [Message](Message.md)
- [ApiToolCall](ApiToolCall.md)
- [ApiFunction](ApiFunction.md)
<!-- OMEN:SEE_ALSO:END -->
