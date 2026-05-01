To use this:

`_crate_summary.md`: Describe the purpose of a crate. 


`_module_summary.md`: Descibe the purpose of a module.


`<symbol_name>.md`: Describe a symbol (e.g. `DOCUMENTATION/src/ui/theme/header.md` describes the
`pub fn header(&self) -> style` function in the `src/ui/theme.rs` file)


`_module_summary.state.json` and similar files are used to track the current state of the documentation, necessary
for incremental updates (since compute is limited and time intensive, never re-document the entire code base unless state
changes)


The `document_codebase` function generates files that are heavily inspired (from memory) by the documentation of Borland Delphi around the versions 3 to 5.
