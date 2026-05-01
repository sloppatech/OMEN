## execute

**Syntax:**
```rs
async fn execute(&self, args: serde_json::Value, security: &SecurityConfig, config: &Config) -> Result<String>
```

**Description:**
Performs an asynchronous directory ingestion of documentation files based on provided arguments. It validates paths and parameters, manages progress reporting via events, and returns a summary report or error string upon completion.

**Parameters:**
- `args` — A JSON object containing configuration keys:
  - `root` (string): The absolute path to the root directory to ingest.
  - `crate` (string): The crate name for the documentation scope; must not be empty.
  - `scope` (string, optional): Defaults to "global"; defines the ingestion scope.
  - `format` (string, optional): Defaults to "auto"; specifies the output format.
  - `embed` (boolean, optional): Defaults to false; enables vector embedding if true.
  - `max_files` (integer, optional): Limits the maximum number of files to process.
- `security` — A reference to a `SecurityConfig` used for validating file system paths.
- `config` — A reference to the application `Config` containing global settings like max bytes per file and Qdrant connection details.

**Returns:**
A string containing the summary of the ingestion operation (e.g., files seen, ingested, embedded) or an error if the process fails. The function returns a `Result<String>` indicating success or failure.

**Example:**
```rs
// Usage example invoking execute with required arguments
let args = serde_json::json!({
    "root": "/path/to/docs",
    "crate": "my_library",
    "embed": true,
    "max_files": 100
});
let result: String = my_tool.execute(args, &security_config, &config).await?;
println!("Ingestion complete: {}", result);
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [DocsIngestDirectoryTool](DocsIngestDirectoryTool.md)
- [name](name.md)
- [description](description.md)
- [schema](schema.md)
<!-- OMEN:SEE_ALSO:END -->
