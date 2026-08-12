# SCCE — Short-Chaining Command Engine

![Rust](https://shields.io/badge/Rust-1.96.0+-c52022?labelColor=8e181a&logo=rust&logoColor=ffffff)
![License](https://shields.io/badge/License-MIT-blue)
![Status](https://shields.io/badge/Status-Alpha-orange)
![Build](https://shields.io/badge/Build-Passing-success)
![Version](https://shields.io/badge/Version-0.2.1-lightgrey)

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
- [Usage Examples](#usage-examples)
- [Contributing](#contributing)
- [License](#license)

---

## 🧠 Core Concepts

### 1. Micro-Primitives
Commands are mapped to **1–5 character glyphs** for minimal keystroke overhead:

| Glyph | Command | Status |
|-------|---------|--------|
| `cf` | Create File | ✅ Done |
| `cd` | Create Directory | ✅ Done |
| `rm` | Remove File/Directory | ✅ Done |
| `mv` | Move/Rename | ✅ Done |
| `cp` | Copy | ✅ Done |
| `ga` | Git Add | ⏳ Planned |
| `gc` | Git Commit | ⏳ Planned |
| `gp` | Git Push/Pull | ⏳ Planned |
| `db` | Docker Build | ⏳ Planned |
| `dr` | Docker Run | ⏳ Planned |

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
| `-m=<msg>` | Message (git, etc.) | `gc -m="Commit message"` |
| `-f` | Force operation | `rm -f protected_file` |

### 5. Placeholders & Templates
Scripts can embed **dynamic placeholders** (prefixed with `$`) to create reusable templates:

```
# Template script with placeholders
cf@r -e=${FILE_EXT} ${FILENAME}; cd@r ${TARGET_DIR}

# Substitution at runtime
{FILE_EXT: "rs", FILENAME: "main", TARGET_DIR: "src"}
↓
cf@r -e=rs main; cd@r src
```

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
- ✅ Help/introspection output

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
- 🔄 Placeholder substitution interface
- 🔄 Loading a saved `.scce` script back into the builder or engine
- 🔄 Execution history & dry-run mode

### Phase 3: Command Expansion (v0.3.0)
- ✅ File operations: `rm`, `mv`, `cp`
- ⏳ Git integration: `ga`, `gc`, `gp`, `gb`
- ⏳ Docker integration: `db`, `dr`, `dps`
- ⏳ Package management: `pm` (npm/cargo/pip auto-detect)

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
└── Logging & help system ✅

v0.2.x (Current)
├── Ratatui TUI script builder ✅
├── Mode menu: one-time vs. permanent script, exit ✅
├── Command/location/flag/argument selection flow ✅
├── Chain review, edit, execution & save ✅
├── Permanent scripts saved as .scce files ✅
├── Non-exiting navigation with auto-reset after run/save ✅
├── Placeholder system (in progress)
└── Loading saved scripts back into the builder (in progress)

v0.3.0 (Q4 2026)
├── Git command suite
├── Docker integration
├── Complete file operations
└── Package manager abstraction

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
│   ├── io.rs        # File/directory operations (cf, cd, rm, mv, cp)
│   ├── git.rs       # Git integration (planned)
│   └── docker.rs    # Docker integration (planned)
├── tui/
│   ├── mod.rs       # Terminal setup/teardown + event loop
│   ├── app.rs       # State machine: command → location → flags → args → chain
│   └── ui.rs        # Ratatui rendering for each screen
├── scripts.rs       # Built-in compiled scripts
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
# See all available commands and scripts
./target/release/SCCE help

# Create a file and directory chain (one-shot mode)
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

## 📖 Usage Examples

### Example 1: Create a Rust Project Structure
```bash
scce "cf@r -e=toml Cargo; cf@r -e=rs main; cd@r src; cf lib; cd@r tests"
```

### Example 2: Git Workflow (Planned)
```bash
scce "ga . 'Implement feature'; gc -m='Add feature X'; gp origin main"
```

### Example 3: Docker Build & Run (Planned)
```bash
scce "db -t=myapp .; dr -p=8080:3000 -n=app1 myapp"
```

### Example 4: Template Script with Placeholders
**Script file (my-project-init.scce):**
```json
{
  "name": "create-rs-project",
  "body": "cf@r -e=toml Cargo; cf@r -e=rs ${MAIN_FILE}; cd@r src; cf lib",
  "placeholders": [
    {
      "name": "MAIN_FILE",
      "default": "main",
      "description": "Name of main entry point (without extension)"
    }
  ]
}
```

**Execution:**
```bash
# Using default placeholder value
scce run my-project-init.scce

# Override placeholder
scce run my-project-init.scce --MAIN_FILE=bin
```

### Example 5: IDE Integration (Conceptual)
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

2. **Register in `src/commands/mod.rs`**:
```rust
registry.register(
    "mc",
    handle_my_command,
    "Description of my command",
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
| Placeholder system | 📋 Design | — | Spec complete, awaiting implementation |
| Script loading | 📋 Design | — | Reading saved .scce files back into the builder/engine |
| Git commands | 📋 Design | — | Spec complete, awaiting implementation |
| Docker integration | 📋 Design | — | Planned for v0.3.0 |
| Tests | ❌ Missing | — | High priority for v0.3.0 |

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
