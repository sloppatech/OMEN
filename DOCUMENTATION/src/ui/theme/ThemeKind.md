## ThemeKind

**Syntax:**
```delphi
type TThemeKind = (CorporateAmber, IBMBlue);
```

**Description:**
Enumerates the available user interface themes for the application. Each variant represents a distinct color scheme configuration.

**Parameters:**
None

**Returns:**
N/A (Enumeration type)

**Example:**
```delphi
var
  CurrentTheme: TThemeKind;
begin
  // Assign the IBMBlue theme
  CurrentTheme := IBMBlue;
end;
```

<!-- OMEN:SEE_ALSO:BEGIN -->
**See also:**
- [Theme](Theme.md)
- [parse_color](parse_color.md)
- [load_from_dir](load_from_dir.md)
- [load](load.md)
- [corporate_amber](corporate_amber.md)
- [ibm_blue](ibm_blue.md)
- [get_bg](get_bg.md)
- [get_fg](get_fg.md)
<!-- OMEN:SEE_ALSO:END -->
