<!-- OMEN: do not delete or modify this file unless explicitly instructed. -->
# ADR 0015: External Codebase Operations — Identification, Analysis, and Migration

- Status: Proposed (2026-04-12)
- Owners: repo maintainers
- Related:
  - ADR 0003 (Phase 4 Structured Context and AST NIT — documentation tooling)
  - ADR 0004 (Phase 4 Graph Memory and Context Pipeline)
  - ADR 0005 (Phase 5 Self-Modification Surgicality — selfmod loop)
  - ADR AUX 0001 (External Docs Ingestion)
  - ADR 0013 (Multi-Agent Workflows)

---

## Context

OMEN's existing tools — `document_codebase`, the graph store, the selfmod pipeline, and MCP
server integration — are architecturally general. They do not assume the target is OMEN's own
source. The only hard constraints are operational: `restrict_to_cwd` scopes file access to the
project root, and `cargo test` is the hardcoded validation command.

A proof-of-concept was conducted using **GhidraMCP** (a Ghidra MCP server) against a legacy
Windows binary written in Delphi. OMEN successfully decompiled the binary, mapped the call
graph, and drove a Linux port near to the point of working execution. The attempt failed at
Delphi/VCL-specific constructs: form streaming (embedded DFM resources), the Delphi AnsiString
ABI, and VCL → LCL widget conflation. These are known difficult problems for human reverse
engineers too; they are well-understood failure modes, not fundamental architectural limits.

This ADR formalises the capability to direct OMEN outward — at any foreign codebase, binary or
source — and records the architectural decisions required to make that safe, repeatable, and
effective.

### Why this is distinct from self-modification

Self-modification (ADR 0005) assumes:
- OMEN knows its own build system (`cargo`)
- The validation oracle is authoritative (`cargo test`)
- The file tree is OMEN's own source

External codebase operations require:
- A configurable target workspace with its own root, build command, and test command
- A fingerprinting pass to identify language, compiler, framework, and runtime before touching
  anything
- A tool-selection step that maps the fingerprint to the appropriate MCP servers and analysis
  tools
- A security model that does not conflate OMEN's source with the target

---

## Decisions

### D1: Target Workspace Abstraction

Introduce a `target` configuration block alongside the existing `llm` and `security` blocks:

```yaml
target:
  root: "/home/user/projects/legacy-app"
  build_command: "make all"
  test_command: "make test"
  run_command: "wine ./LegacyApp.exe"   # optional; for behavioural validation
  language_hint: "delphi"               # optional; overrides fingerprint
  notes: "Delphi 7 VCL app, targeting Lazarus/LCL"
```

The security policy distinguishes three zones:

| Zone | Write policy | Selfmod gating |
|------|-------------|----------------|
| OMEN source (`src/`) | Gated by selfmod pipeline | Full (plan → apply → validate → rollback) |
| Target workspace (`target.root`) | Configurable; default read-only, writable when explicit | Uses `target.test_command` as oracle |
| VM environment (root access) | All paths accessible | Audit log is the integrity surface |

`restrict_to_cwd` is supplemented by `restrict_to_target` — a separate flag that confines
target workspace writes to `target.root`. OMEN's own source is never writable via the target
pipeline.

### D2: Codebase Fingerprinting

Before any analysis or modification, OMEN runs a fingerprint pass. The fingerprint determines
which tools are selected (D3) and how the documentation pass is configured.

**Fingerprint taxonomy:**

```
source_type:   binary | source | mixed
binary_format: PE | ELF | Mach-O | unknown
compiler:      MSVC | GCC | Clang | Delphi | FPC | Borland | unknown
language:      rust | c | cpp | pascal | delphi | python | java | unknown
framework:     VCL | LCL | Qt | GTK | WinForms | MFC | none | unknown
runtime:       MSVCRT | glibc | delphi_rtl | dotnet | jvm | unknown
build_system:  cargo | make | cmake | msbuild | delphi_project | unknown
calling_conv:  cdecl | stdcall | fastcall | register (Delphi) | unknown
```

Fingerprinting methods:
- **Binary**: `file`, PE header inspection, import table analysis (DLL names identify compiler
  and framework), string literal scan (version strings, VCL widget class names), section names
- **Source**: file extension survey, include/import analysis, build file presence, pragma scan
- **Confirmation via GhidraMCP**: import table, known function signatures, RTTI structures

The fingerprint is recorded in the target workspace as `.omen/fingerprint.json` and versioned
alongside analysis artifacts.

### D3: Tool Selection Matrix

Based on the fingerprint, OMEN configures its active MCP servers and tool set for the session:

| Target type | Primary tools | Secondary tools |
|-------------|--------------|-----------------|
| PE binary (any) | GhidraMCP | `file`, `strings`, `objdump` |
| PE binary — Delphi/VCL | GhidraMCP + DFM extractor | `wine` for behavioural validation |
| PE binary — MSVC C/C++ | GhidraMCP | `wine`, `windres` |
| ELF binary | GhidraMCP | `objdump`, `strace`, `ltrace`, `gdb` |
| C/C++ source | `document_codebase` (c/h/cpp extensions) | `clangd` LSP, `bear` for compile_commands |
| Rust source | `document_codebase` (rs) | `rust-analyzer` LSP |
| Pascal/Delphi source | `document_codebase` (pas/pp/dpr) + ctags | Lazarus IDE or `fpc` for compilation |
| Python source | `document_codebase` (py) + ctags | `pyright` LSP |

GhidraMCP is configured as a first-class MCP server in `omen.yaml`:

```yaml
mcp_servers:
  - name: "ghidra"
    command: "python3 /opt/ghidra_mcp/server.py"
    args: ["--ghidra-home", "/opt/ghidra", "--project-dir", "/tmp/ghidra_projects"]
    auto_start: true
    required_for: ["binary"]
```

### D4: Selfmod Loop Generalisation

The selfmod pipeline (`selfmod_plan` → `selfmod_apply` → validate → rollback) requires one
structural change: the validation command must be configurable per target workspace rather than
hardcoded to `cargo test`.

**Change to `selfmod_apply`**: after applying a patch, run `target.test_command` instead of
`cargo test` when operating on a target workspace path. The existing worktree isolation,
rollback-on-failure, and diagnostic surfacing remain unchanged.

**Additional validation modes enabled by `target.run_command`:**

- `wine ./LegacyApp.exe --selftest` — run the original binary for behavioural reference
- `./ported_app --selftest` — run the ported binary and compare output
- Differential validation: run both binaries against the same input, compare stdout/exit codes

This enables a "oracle-based" validation mode where the ground truth is the original binary's
behaviour rather than a test suite.

### D5: VM Execution Environment

Running OMEN inside a virtual machine with root access changes the capability profile
qualitatively. The following becomes available:

**Tool installation on demand:**
```
apt install ghidra wine strace ltrace gdb fpc lazarus
cargo install <tool>
pip install <tool>
```

OMEN can detect that a required tool is absent and install it rather than failing.

**Dynamic analysis:**
- `strace -o trace.log ./binary` — system call trace for OS dependency mapping
- `ltrace -o ltrace.log ./binary` — library call trace for API usage patterns
- `wine ./binary` — run the original Windows binary for behavioural observation
- `/proc/<pid>/maps` — runtime memory layout inspection
- `gdb` — interactive debugging of crashes in the ported binary

**Build-run-debug cycle:**
The ported codebase can be compiled, executed, and debugged within the same OMEN session. This
closes the loop that the GhidraMCP proof-of-concept lacked: the failed Delphi port could not
test partial compilation results against the running original.

**Security model in VM context:**

`restrict_to_cwd` and `restrict_to_target` remain active at the OMEN policy layer. Within a VM,
the **audit log is the primary integrity surface**: since filesystem root is accessible by
design, the constraint is traceability rather than prevention. Every tool call, file write, and
package installation is appended to `audit.jsonl`. This is analogous to a privileged user in a
secured system — the boundary is accountability, not capability denial.

The Archon sovereign core (ADR 0001) was designed for exactly this trust model: audit-first,
command-bus-routed side effects, replayable event log. Root access in a VM does not weaken
this; it makes the audit log more rather than less important.

### D6: Delphi/Lazarus — Specific Failure Analysis

The GhidraMCP proof-of-concept identified the following specific hard problems. These are
documented here to inform the next attempt.

**String model:**
Delphi uses multiple string types with incompatible ABIs:
- `ShortString`: length byte prefix, stack-allocated, max 255 chars
- `AnsiString` / `WideString` / `UnicodeString`: ref-counted heap strings with a hidden header
  (ref count + length + code page + element size at negative offsets from the pointer)
- Passing any of these to a C function expecting `char*` requires explicit conversion

When GhidraMCP decompiles calls to string-handling routines, the ref-count header is invisible
unless the analysis explicitly models it. The decompiled output looks like a plain pointer.

**Form streaming (DFM resources):**
VCL forms are serialised as DFM (Delphi Form) resources embedded in the PE `.rsrc` section.
The LCL equivalent is LFM. Automated conversion requires:
1. Extract DFM blobs from PE resources (`ResourceHacker` or Ghidra's resource view)
2. Parse the DFM binary or text format
3. Map VCL widget class names → LCL equivalents (not 1:1; some VCL controls have no LCL match)
4. Generate `.lfm` + `.pas` unit stubs

A `dfm_to_lfm` tool (or GhidraMCP script) should be part of the Delphi tool set.

**RTTI and published properties:**
Delphi's RTTI uses `vmtTypeInfo` at negative VMT offsets. It does not match C++ `type_info`.
The VMT layout (`vmtSelfPtr`, `vmtIntfTable`, `vmtAutoTable`, `vmtInitTable`, `vmtTypeInfo`,
`vmtFieldTable`, `vmtMethodTable`, `vmtDynamicTable`, `vmtClassName`, `vmtInstanceSize`,
`vmtParent`) is at specific negative offsets from the object pointer. Ghidra's auto-analysis
will not reconstruct this correctly without a Delphi-specific analyser script.

**Exception handling:**
Delphi wraps Windows SEH in its own handler. The `try/except/finally` blocks are compiled to
`SetJmp`/`LongJmp`-style frames registered on the thread exception stack. The Delphi RTL's
`RaiseException` is not the same as Win32 `RaiseException`. GhidraMCP decompilation of
exception-heavy code will appear to use raw SEH; the Delphi layer is invisible.

**Recommended approach for the next attempt:**
1. Use GhidraMCP with a Delphi-specific analyser script (open source options exist: `IDR`,
   `DCU32INT` for symbol recovery)
2. Extract and convert DFM resources before touching any code
3. Target FPC/Lazarus explicitly (same object model as Delphi; LCL is the VCL analogue)
4. Use Wine to run the original binary as a behavioural oracle during porting
5. Port the non-UI logic first (business logic, data structures, algorithms)
6. Port the UI layer last using the LCL widget mapping

---

## Non-Goals

- Automated full-codebase migration without human review checkpoints at each phase
- JVM bytecode (`.class`/`.jar`) or .NET CIL — separate ADR if pursued
- Multi-VM orchestration (this ADR covers a single VM per session)
- Automated licensing or attribution analysis
- Support for obfuscated or packed binaries (unpacking is a prerequisite handled externally)

---

## Implementation Phases

### Phase 0 — Target workspace config and fingerprinting (prerequisite)
- Add `target` block to `Config` / `omen.yaml`
- Implement `fingerprint_target()` tool: runs file inspection, produces `.omen/fingerprint.json`
- No selfmod changes yet

### Phase 1 — GhidraMCP as first-class MCP server
- Add Ghidra to the MCP server config schema and auto-start logic
- Document GhidraMCP tool signatures in the cognition base

### Phase 2 — Selfmod loop generalisation
- Make `validate_command` configurable per target workspace
- Add `run_command` for oracle-based differential validation

### Phase 3 — Dynamic analysis tools
- Add `strace_trace`, `ltrace_trace`, `wine_run` as tool wrappers
- Wire into the tool selection matrix (auto-available for binary targets)

### Phase 4 — Delphi/Lazarus toolchain
- `dfm_extract` and `dfm_to_lfm` tools
- Delphi VMT analysis script for GhidraMCP
- Lazarus LCL widget mapping table in the cognition base

---

## Success Criteria

- OMEN can fingerprint an unknown binary or source tree and produce a tool recommendation
- GhidraMCP is configurable as an MCP server in `omen.yaml` and available to the agent
- `selfmod_apply` uses `target.test_command` when the patch target is within `target.root`
- A resumed Delphi/Lazarus port attempt proceeds past the DFM and string ABI failure points
- All operations against the target workspace are recorded in `audit.jsonl`

---

## Implementation Notes (rolling)

*This section updated as implementation proceeds.*

- 2026-04-12: ADR proposed. GhidraMCP proof-of-concept validated the binary → graph → port
  pipeline. Delphi/VCL conflation (DFM resources, AnsiString ABI, VMT RTTI) identified as
  the specific failure mode. VM + root access identified as the execution platform for
  Phase 3+ dynamic analysis.
