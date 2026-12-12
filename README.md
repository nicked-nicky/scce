# SCCE — Short-Chaining Command Engine

![Rust](https://shields.io/badge/Rust-1.96.0+-c52022?labelColor=8e181a&logo=rust&logoColor=ffffff)
![License](https://shields.io/badge/License-MIT-blue)
![Status](https://shields.io/badge/Status-Alpha-orange)
![Build](https://shields.io/badge/Build-Passing-success)
![Version](https://shields.io/badge/Version-0.3.1-lightgrey)

> **A hyper-compact script automation engine for developers.** Define commands once, chain them densely, execute everywhere. Built for IDE integration and CLI-driven scripting.

---

## 🎯 Vision

SCCE eliminates boilerplate in automation workflows. Instead of writing shell scripts with verbose syntax, you compose micro-commands into **dense, chainable expressions**—then execute them from your IDE, CLI, or embedded context.

```bash
# Traditional shell scripting (verbose)
touch main.rs && mkdir src && git add . && git commit -m "init"

# SCCE scripting (dense, reusable, templated)
cf@r -e=rs main; cd@r src; ga . "Initial commit"; gc
```

**Why SCCE exists:**
- **IDEs need automation APIs**, not shell spawning
- **Scripts should be data**, queryable and composable, not text blobs
- **Developers repeat patterns**—codify them once, use everywhere
- **Placeholders enable templates**—one script, infinite contexts

---

## 📋 Table of Contents

- [Core Concepts](#core-concepts)
- [Features](#features)
- [Roadmap](#roadmap)
- [Technical Architecture](#technical-architecture)
- [Getting Started](#getting-started)
- [Command Reference](#-command-reference)
- [Usage Examples](#usage-examples)
- [Contributing](#contributing)
- [License](#license)

---

## 🧠 Core Concepts

### 1. Micro-Primitives
Commands are mapped to **1–5 character glyphs** for minimal keystroke overhead, one real subcommand abbreviation per domain letter (`c*` file ops, `g*` git, `d*` docker, `p*` package, `a*`/`u*` archive):

| Glyph | Command | Status |
|-------|---------|--------|
| `cf` | Create File | ✅ Done |
| `cd` | Create Directory | ✅ Done |
| `rm` | Remove File/Directory | ✅ Done |
| `ga` | Git Add | ✅ Done |
| `gc` | Git Commit | ✅ Done |
| `gp` | Git Push | ✅ Done |
| `db` | Docker Build | ✅ Done |
| `dr` | Docker Run | ✅ Done |
| `pi` | Install a Package | ✅ Done |
| `az` | Create a Zip Archive | ✅ Done |

46 commands total across 6 categories — see [Command Reference](#-command-reference) for the full list, or browse the interactive TUI (`scce` with no arguments), which lists every command grouped by category.

### 2. Chain Reactions
Commands are chained sequentially using `;`. The engine parses and executes them in order:

```
cf@r -e=rs main; cd@r src; ga . "Init"; gc
 └─────┬─────┘           └──────┬──────┘
   Action-Location-Flags      Arguments
```

**Execution is atomic per chain**: if any command fails, the entire chain stops (fail-fast).

### 3. Location Resolution
Commands use **Location Blobs** to resolve paths dynamically:

| Blob | Resolves To | Use Case |
|------|-------------|----------|
| `@r` | Project Root | File-system operations relative to repo |
| `@m` | Manual (argument-provided) | Absolute or custom paths |
| (none) | Current Working Directory | Relative to shell cwd |

```bash
cf@r -e=rs main        # Creates main.rs in project root
cf@m /tmp/test.txt     # Creates test.txt in /tmp
cf data.json           # Creates data.json in cwd
```

### 4. Flags & Parameters
Flags modify command behavior using `-name=value` syntax:

| Flag | Purpose | Example |
|------|---------|---------|
| `-e=<ext>` | File extension | `cf -e=py script` |
| `-p` | Create parent directories | `cf@m -p /a/b/c/file.txt` |
| `-m=<msg>` | Message (git, etc.) | `gc "-m=Commit message"` |
| `-f` | Force operation | `rm -f protected_file` |

Note the last one: the tokenizer treats a quoted span as *everything between the quotes*, full stop — it doesn't glue a preceding `-m=` onto it. So a flag value with spaces needs the whole `-flag=value` wrapped in quotes (`"-m=Commit message"`), not just the value (`-m="Commit message"`, which silently drops the `-m=` and leaves "Commit message" as a stray positional argument).

### 5. Placeholders & Templates
Scripts can embed **dynamic placeholders** (written `{{NAME}}`) to create reusable templates. In a `.scce` file, a key matching a placeholder name documents it:

```
# Template script with placeholders
body: cf@r -e={{FILE_EXT}} {{FILENAME}}; cd@r {{TARGET_DIR}}
FILE_EXT: File extension, e.g. rs
FILENAME: File name, e.g. main
TARGET_DIR: Directory to create

# Substitution at runtime
{FILE_EXT: "rs", FILENAME: "main", TARGET_DIR: "src"}
↓
cf@r -e=rs main; cd@r src
```

> ⚠️ The definitions are loaded, but substitution itself is not implemented
> yet — bodies currently run with the `{{...}}` text intact.

**Benefits:**
- One template, infinite instances
- IDE can prompt for placeholder values
- Scripts remain version-controllable and auditable

---

## ✨ Features

### Phase 1: Core (v0.1.0 — Current)
- ✅ Lexer & Parser with escape sequence support
- ✅ `CommandRegistry` + `ScriptRegistry` with metadata
- ✅ `cf` (create file) + `cd` (create directory)
- ✅ Location resolution (@r, @m, CWD)
- ✅ Flag parsing and handling (-e, -p)
- ✅ Hierarchical logging system
- ✅ Registry introspection: every command's description, locations, and flags are queryable metadata (used by the TUI, and by any future IDE tooling)

### Phase 2: Interactive CLI (v0.2.1 — Current)
- ✅ Ratatui-based TUI script builder (`scce` with no arguments)
- ✅ Mode menu (the "upper layer"): one-time script, permanent script, or exit
- ✅ Guided command selection → location selection → flag add/edit → arguments
- ✅ Chain review screen: add, delete, clear, and execute/save multi-command chains
- ✅ In-place flag values (`-e=val`) and boolean flags, toggled per command
- ✅ Permanent scripts: fill in name/glyph/description, get a `.scce` file on disk
- ✅ Non-exiting navigation: Esc/q always steps back one screen; only the mode
  menu's "Exit" quits. The builder auto-resets to the mode menu after a
  successful execute or save instead of getting stuck
- ✅ Loading saved `.scce` scripts from disk into the engine at startup
- 🔄 Placeholder substitution (definitions are loaded; substitution not applied yet)
- 🔄 Loading a saved `.scce` script back into the builder
- 🔄 Execution history & dry-run mode

### Phase 3: Command Expansion (v0.3.0 — Current)
- ✅ File operations: `rm`, `mv`, `cp`
- ✅ Git integration: 15 commands (`gi`, `ga`, `gc`, `gp`, `gl`, `gb`, `gs`, `gd`, `gm`, `gr`, `gt`, `gco`, `gst`, `glo`, `gcl`)
- ✅ Docker integration: 11 commands (`db`, `dr`, `ds`, `de`, `dl`, `di`, `dp`, `drm`, `drmi`, `dcu`, `dcd`)
- ✅ Package management: 6 commands (`pi`, `pu`, `pud`, `pb`, `pt`, `pr`) — auto-detects npm/cargo/pip
- ✅ Archive operations: 4 commands (`az`, `uz`, `at`, `ut`) — wraps zip/tar
- ✅ Text/content operations: 5 commands (`ct`, `ap`, `fr`, `se`, `ln`) — pure `std::fs`, no subprocess
- ✅ Command categories: the registry tags every command with a domain (IO/Git/Docker/Package/Archive/Text), and the TUI's command list groups by it
- ✅ Locations are opt-in per command — only registered where the command actually operates on a directory (e.g. `docker ps` takes none; `docker build` takes the standard set)

### Phase 4: Advanced Features (v0.4.0+)
- ⏳ Conditional logic (`if`/`else`)
- ⏳ Variable expansion & environment substitution
- ⏳ Error handling & rollback mechanisms
- ⏳ Script versioning & export (→ bash/zsh/fish)
- ⏳ Language Server Protocol (LSP) for IDE syntax highlighting
- ⏳ Script marketplace & package manager

---

## 🗺️ Roadmap

```
v0.1.0 (Current)
├── Core parsing & execution ✅
├── Basic IO commands ✅
└── Logging system ✅

v0.2.x (Current)
├── Ratatui TUI script builder ✅
├── Mode menu: one-time vs. permanent script, exit ✅
├── Command/location/flag/argument selection flow ✅
├── Chain review, edit, execution & save ✅
├── Permanent scripts saved as .scce files ✅
├── Non-exiting navigation with auto-reset after run/save ✅
├── Loading saved `.scce` scripts from disk at startup ✅
├── Placeholder system (in progress)
└── Loading saved scripts back into the builder (in progress)

v0.3.0 (Current)
├── Git command suite (15 commands) ✅
├── Docker integration (11 commands) ✅
├── Package management (6 commands, npm/cargo/pip) ✅
├── Archive operations (4 commands) ✅
├── Text/content operations (5 commands) ✅
└── Category-grouped command list in the TUI ✅

v0.4.0+ (2027+)
├── Conditional execution
├── LSP for editors
├── Script marketplace
└── IDE plugins (VS Code, JetBrains)
```

---

## 🏗️ Technical Architecture

### Codebase Structure
```
src/
├── main.rs          # Entry point; routes to one-shot CLI or the TUI
├── ast.rs           # Lexer + parser + AST (CommandChain, Command, Flag)
├── engine.rs        # Execution orchestrator & recursion handler
├── registry.rs      # Command & Script registries with metadata
├── context.rs       # Execution context (project root, logger)
├── cli.rs           # One-shot CLI: `scce "cf@r main; cd@r src"`
├── commands/
│   ├── mod.rs       # Command module registry
│   ├── shared.rs    # resolve_base_dir, ensure_parents, run_external — used by every module below
│   ├── io.rs        # File/directory operations (cf, cd, rm, mv, cp)
│   ├── git.rs       # Git integration (15 commands)
│   ├── docker.rs    # Docker integration (11 commands)
│   ├── package.rs   # npm/cargo/pip auto-detection (6 commands)
│   ├── archive.rs   # zip/tar wrapping (4 commands)
│   └── text.rs      # Pure std::fs text ops: cat, append, find/replace, search, symlink (5 commands)
├── tui/
│   ├── mod.rs       # Terminal setup/teardown + event loop
│   ├── app.rs       # State machine: command → location → flags → args → chain
│   └── ui.rs        # Ratatui rendering for each screen
├── scripts.rs       # `.scce` loader: scans scripts/ folders and registers scripts
├── logger.rs        # Hierarchical logging with macros
└── errors.rs         # Error types & propagation
```

### Execution Flow
```
Input String
     ↓
Lexer (tokenize)
     ↓
Parser (CommandChain + Command + Flags)
     ↓
EngineContext (setup state, logger)
     ↓
CommandRegistry lookup
     ↓
Handler execution
     ├─ Success → next command in chain
     └─ Error → fail-fast, propagate error
```

### Key Design Patterns

**1. Registry Pattern**
- Commands & scripts are registered, not hard-coded
- Metadata (descriptions, locations, flags) travels with handlers
- IDE can query registry for autocomplete/help

**2. Hierarchical Logging**
- Zero-cost abstraction using macros
- Configurable verbosity per module
- Helps with debugging complex chains

**3. Fail-Fast with Context**
- Errors include location info (line, command, state)
- Chains stop immediately on error (no partial execution)

**4. Templating via Substitution**
- Placeholders are just string tokens
- Substitution happens pre-parsing
- Scripts remain pure text, auditable & versionable

---

## 🚀 Getting Started

### Prerequisites
- Rust 1.96.0+
- Cargo

### Installation

```bash
# Clone the repo
git clone https://github.com/yourusername/scce.git
cd scce

# Build (release)
cargo build --release

# Binary will be at target/release/SCCE
```

### First Run

```bash
# Launch the interactive TUI (no arguments) — browse every command,
# grouped by category, without memorizing the glyph syntax
./target/release/SCCE

# Or run a chain directly in one-shot mode
./target/release/SCCE "cf@r -e=rs main; cd@r src"

# Verify
ls -la main.rs
ls -la src
```

### Interactive Mode (TUI)

Running the binary with **no arguments** launches the interactive script builder instead of requiring you to memorize the glyph syntax:

```bash
./target/release/SCCE
```

You land on the mode menu first — the upper layer of the builder:

- **One-time script** — build a chain and run it immediately; nothing is saved.
- **Permanent script** — build a chain, then fill in a name, glyph, and description to receive a reusable `scripts/<glyph>.scce` file.
- **Exit** — the only action that actually quits SCCE.

From there: select a command → pick a location (if the command supports one) → toggle/add flags (with values, e.g. `-e=rs`) → type arguments → land on the chain review screen, where you can add more commands, delete or clear entries, and either execute (one-time) or save (permanent) the chain.

Esc/q never quits — they just step back one screen, so you can freely back out of a command or switch modes without losing the program. Once a chain is executed or a script is saved, the builder resets itself and drops you back on the mode menu, ready to build the next one. Press `?` on most screens for the full keybinding cheat sheet.

---

## 📚 Command Reference

All commands follow the same convention: directory-scoped commands take the standard `@r`/`@m`/CWD location set (skip it to default to CWD); commands that address a resource by name/id instead of a path (most Docker daemon commands) take none at all. This same list, grouped by category, is browsable live in the TUI's command list (`scce` with no arguments).

### IO

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `cf` | Create file | @r · @m · CWD | `-e=<ext>`, `-p` |
| `cd` | Create directory | @r · @m · CWD | `-p` |
| `rm` | Remove file/directory | @r · @m · CWD | — |
| `mv` | Move/rename | @r · @m · CWD | `-p` |
| `cp` | Copy | @r · @m · CWD | `-p` |

### Git

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `gi` | Init repo | @r · @m · CWD | — |
| `gcl` | Clone | @r · @m · CWD | `-b=<branch>` |
| `ga` | Stage files | @r · @m · CWD | `-A` |
| `gc` | Commit | @r · @m · CWD | `-m=<msg>`, `-amend` |
| `gp` | Push | @r · @m · CWD | `-r=<remote>`, `-b=<branch>`, `-f` |
| `gl` | Pull | @r · @m · CWD | `-r=<remote>`, `-b=<branch>` |
| `gb` | Create/list branch | @r · @m · CWD | `-d` |
| `gs` | Status | @r · @m · CWD | `-s` |
| `gd` | Diff | @r · @m · CWD | `-staged` |
| `gm` | Merge | @r · @m · CWD | `-no-ff` |
| `gr` | Reset | @r · @m · CWD | `-hard`, `-soft` |
| `gt` | Create/delete tag | @r · @m · CWD | `-d` |
| `gco` | Checkout | @r · @m · CWD | `-b` |
| `gst` | Stash | @r · @m · CWD | `-pop` |
| `glo` | Log | @r · @m · CWD | `-n=<count>` |

Every git command runs with `--no-pager` prefixed globally, so a subcommand that would normally invoke `less` (log, diff, ...) can't hang waiting for input that never comes — important when git is being driven from the TUI or a non-interactive script.

### Docker

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `db` | Build image | @r · @m · CWD (build context) | `-t=<tag>`, `-f=<dockerfile>` |
| `dcu` | Compose up | @r · @m · CWD | `-d` |
| `dcd` | Compose down | @r · @m · CWD | `-v` |
| `dr` | Run container | — | `-d`, `-n=<name>`, `-p=<host:container>`, `-v=<host:container>` |
| `ds` | Stop container | — | — |
| `de` | Exec into container | — | `-it` |
| `dl` | Logs | — | `-f` |
| `di` | List images | — | — |
| `dp` | List containers | — | `-a` |
| `drm` | Remove container | — | `-f` |
| `drmi` | Remove image | — | `-f` |

### Package (`pi`/`pu`/`pud`/`pb`/`pt`/`pr` — auto-detects npm/cargo/pip by manifest file at the resolved location)

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `pi` | Install dependency (or all) | @r · @m · CWD | `-D` dev dep, `-g` global |
| `pu` | Uninstall dependency | @r · @m · CWD | `-g` global |
| `pud` | Update dependencies | @r · @m · CWD | — |
| `pb` | Build project | @r · @m · CWD | `-release` |
| `pt` | Run tests | @r · @m · CWD | `-w=<pattern>` |
| `pr` | Run a named script/bin | @r · @m · CWD | — |

### Archive

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `az` | Create zip | @r · @m · CWD | — |
| `uz` | Extract zip | @r · @m · CWD | `-o=<dir>` |
| `at` | Create tar(.gz) | @r · @m · CWD | `-gz` |
| `ut` | Extract tar | @r · @m · CWD | `-o=<dir>` |

`zip`/`unzip` aren't bundled with Windows by default (unlike `tar`, which ships on Windows 10+, macOS, and Linux) — those two commands will surface a clear "not found on PATH" error there unless installed separately.

### Text

| Glyph | Command | Locations | Flags |
|-------|---------|-----------|-------|
| `ct` | Print file contents | @r · @m · CWD | `-n` line numbers |
| `ap` | Append text to file | @r · @m · CWD | `-p` |
| `fr` | Find & replace in file | @r · @m · CWD | `-all` |
| `se` | Search text across files | @r · @m · CWD | `-i`, `-shallow` |
| `ln` | Create symlink | @r · @m · CWD | `-p` |

These run directly through `std::fs` rather than shelling out to `grep`/`ln`, since neither ships on every platform SCCE targets. `se` is depth-guarded (32 levels) as a safety net against pathological directory structures.

**A known limitation:** every command in this reference that wraps an external tool (git/docker/npm/cargo/pip/zip/tar) inherits the engine's stdio, so output streams live rather than being buffered — fast, and lets you see progress bars/prompts. Running one from the TUI blocks the interface until the process exits, though, since chain execution is synchronous; a command that prompts for credentials (e.g. `gp` over HTTPS without cached creds) will wait for input same as it would in a plain terminal. This is fine for the one-shot CLI; it's a rough edge in the TUI worth revisiting later (background execution + a status spinner).

---

## 📖 Usage Examples

### Example 1: Create a Rust Project Structure
```bash
scce "cf@r -e=toml Cargo; cf@r -e=rs main; cd@r src; cf lib; cd@r tests"
```

### Example 2: Git Workflow
```bash
scce "ga; gc \"-m=Add feature X\"; gp -r=origin -b=main"
```

### Example 3: Docker Build & Run
```bash
scce "db -t=myapp; dr -p=8080:3000 -n=app1 myapp"
```

### Example 4: Package Install & Test (auto-detects npm/cargo/pip)
```bash
scce "pi; pt"
```

### Example 5: Template Script with Placeholders
Scripts are flat `key: value` files under `scripts/`, picked up automatically at
startup and invoked by glyph like any built-in command.

**Script file (`scripts/rust-init.scce`):**
```
name: Rust Init
glyph: rinit
description: Create a Rust project skeleton
body: cf@r -e=toml "Cargo"; cf@r -e=rs "{{MAIN_FILE}}"; cd@r "src"
MAIN_FILE: Entry point name, without extension
```

**Execution:**
```bash
scce "rinit"
```

> Placeholder definitions are loaded and available as metadata, but
> `{{...}}` substitution is not implemented yet — bodies currently run
> verbatim, so this example is illustrative of the file format only.

### Example 6: IDE Integration (Conceptual)
```python
# Inside VS Code extension
from scce import ScceEngine, EngineContext

engine = ScceEngine()
ctx = EngineContext()

# Query available commands
commands = engine.commands.list()  # → [{action, desc, locations, flags}]

# Execute with IDE context
result = engine.execute("cf@r main", ctx)
if result.success:
    ide.notify(f"Created {result.output.created_files[0]}")
else:
    ide.error(result.error.message)
```

---

## 🛠️ Contributing

We welcome contributions! SCCE is designed to be modular and extensible.

### Development Setup

```bash
# Install development dependencies
cargo build

# Run tests (when available)
cargo test

# Format code
cargo fmt

# Lint
cargo clippy
```

### Adding a New Command

1. **Define the handler** in `src/commands/{category}.rs`:
```rust
pub fn handle_my_command(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    // Implementation
}
```

2. **Register in `src/commands/{category}.rs`'s own `register()` function** (each file registers its own commands under a single `const CATEGORY: &str = "...";`, then `commands/mod.rs::register_all()` calls every module in turn):
```rust
const CATEGORY: &str = "Misc";

reg.register(
    "mc",
    handle_my_command,
    "Description of my command",
    CATEGORY,
    vec![
        LocationDefinition { glyph: "r", description: "Root" },
    ],
    vec![
        FlagDefinition { glyph: "f", description: "Force" },
    ],
);
```

3. **Add tests** in `src/commands/{category}_tests.rs`

4. **Update README** with command in the table

### Adding a New Feature

**For TUI work:**
- Create branch: `feature/tui-<what-youre-adding>`
- The builder's state machine lives in `src/tui/app.rs`; rendering lives in `src/tui/ui.rs` — keep the two separate (no ratatui calls in `app.rs`, no state mutation in `ui.rs`)
- Submit PR with a runnable demo

**For command integrations:**
- Start with the registry pattern
- Add full metadata (locations, flags, description)
- Include dry-run support

### Guidelines

- **Speed over perfection**: Ship working code, refactor later
- **Clean code**: Modular, well-commented, follows Rust idioms
- **Tests matter**: Add unit tests for handlers
- **Documentation**: Update README, add examples
- **Backwards compatibility**: Don't break the parsing syntax

---

## 📊 Project Status

| Component | Status | Owner | Notes |
|-----------|--------|-------|-------|
| Core engine | ✅ Stable | @current | Parsing, execution, logging |
| IO commands | ✅ Stable | @current | cf, cd, rm, mv, cp all working |
| TUI script builder | ✅ Stable | @current | Mode menu, command/location/flag/arg flow, chain execution & save |
| Command categories | ✅ Stable | @current | 46 commands across IO/Git/Docker/Package/Archive/Text, grouped in the TUI's command list |
| Git commands | ✅ Stable | @current | 15 commands, `--no-pager` guarded |
| Docker integration | ✅ Stable | @current | 11 commands, daemon- and directory-scoped |
| Package management | ✅ Stable | @current | Auto-detects cargo/npm/pip |
| Archive commands | ✅ Stable | @current | zip/unzip/tar wrappers |
| Text commands | ✅ Stable | @current | Native `std::fs`, no external deps |
| Placeholder system | 🔶 Partial | — | Definitions parsed from `.scce` files; substitution not implemented |
| Script loading | ✅ Stable | @current | `scripts/*.scce` scanned at startup, invoked by glyph in a chain |
| Tests | ❌ Missing | — | High priority for v0.4.0 |

---

## 🤔 FAQ

**Q: How is SCCE different from shell scripts?**  
A: Shell scripts are text. SCCE scripts are data—structured, queryable, IDE-aware. You can introspect, template, and compose them programmatically.

**Q: Can I export SCCE scripts as shell scripts?**  
A: Yes, that's planned for v0.4.0. Transpilation to bash/zsh/fish will make scripts runnable anywhere.

**Q: What about conditional logic?**  
A: Planned for v0.4.0. For now, chains are linear (command A → B → C).

**Q: Is this a replacement for Make/Task/Just?**  
A: It's complementary. Those tools focus on build systems; SCCE focuses on CLI automation and IDE integration.

**Q: Can I run SCCE inside Docker, GitHub Actions, etc.?**  
A: Yes. SCCE is a standalone binary—ship it anywhere, execute it remotely.

---

## 📝 License

This project is licensed under the **MIT License**. See [LICENSE](LICENSE) for details.

---

## 🔗 Links

- **GitHub Issues**: [Report bugs, request features](https://github.com/yourusername/scce/issues)
- **Discussions**: [Ideas, architecture feedback](https://github.com/yourusername/scce/discussions)
- **Documentation**: [Full API reference (planned)](./docs)

---

## 💡 Acknowledgments

SCCE draws inspiration from:
- **Unix philosophy** — do one thing well, compose via pipes
- **Nix expressions** — dense, composable language
- **Make** — dependency-driven task execution
- **Lua** — lightweight, embeddable scripting

---

**Built with ❤️ for developers who value their time.**
