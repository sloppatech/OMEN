## load_from

**Syntax:**
```rs
pub fn load_from(path: &Path) -> Result<Self>
```

**Description:**
Loads the configuration from a YAML file at the specified path, applying necessary migrations and validation. If the file does not exist, it returns the default configuration instead of an error.

**Parameters:**
- `path` — A reference to the `Path` where the configuration file is located.

**Returns:**
A `Result<Config>` containing the loaded and validated configuration on success, or an error if parsing fails during validation.

**Example:**
```rs
let config = Config::load_from(Path::new("omen.yaml"))?;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [default](default.md)
- [Config](Config.md)
- [default](default_2.md)
- [default](default_3.md)
- [default](default_4.md)
- [default](default_5.md)
- [default](default_6.md)
- [default](default_7.md)
<!-- OMEN:SEE_ALSO:END -->
