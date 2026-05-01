## config_items

**Syntax:**
```rs
pub(crate) fn config_items(&self) -> Vec<ConfigItem>
```

**Description:**
Generates a structured, categorized list of all application configuration settings for use in a user interface. It transforms the internal configuration state into a sequential collection of headers and editable fields ranging from LLM parameters to security constraints.

**Returns:**
A `Vec<ConfigItem>` containing formatted keys, displayable values, and field identifiers for every configurable setting.

**Example:**
```rs
// Retrieve all items to populate a configuration menu
let items = self.config_items();

for item in items {
    println!("{}: {}", item.key, item.value);
}
```
