## tools

**Syntax:**
```delphi
function tools(const tools: TArc<ToolRegistry>): TConfigBuilder;
```

**Description:**
Assigns a custom tool registry to the configuration builder, allowing customization of available operations. This method supports fluent chaining by returning the modified instance.

**Parameters:**
- `tools` — An immutable reference (`Arc<ToolRegistry>`) containing the set of tools to be registered in the application context.

**Returns:**
The updated `TConfigBuilder` instance (Self) to allow further configuration steps.

**Example:**
```delphi
// Assuming a pre-instantiated registry and builder
var
  Registry: TArc<ToolRegistry>;
  Builder: TConfigBuilder;
begin
  Registry := ArcNew(ToolRegistry.Create);
  Builder := TConfigBuilder.New;
  Builder := Builder.tools(Registry);
end;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [CapabilityRegistry](CapabilityRegistry.md)
- [builder](builder.md)
- [RegistryBuilder](RegistryBuilder.md)
- [llm](llm.md)
- [storage](storage.md)
- [indexer](indexer.md)
- [health_logs](health_logs.md)
- [security](security.md)
<!-- OMEN:SEE_ALSO:END -->
