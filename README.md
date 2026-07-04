# Ray IDE

> High-velocity development environment focused on zero-friction workflow efficiency.

![Rust](https://shields.io/badge/Rust-v.1.96.0-c52022?labelColor=8e181a&logo=rust&logoColor=ffffff)

## Overview

Ray IDE is a minimalist, keyboard-centric development environment built in Rust. The architecture enforces a strict separation of concerns, eliminating standard sidebar layouts to optimize visual real estate and cognitive focus. Controls and data streams are delivered directly to the active cursor context.

## Core Concepts

### 1. OMNI (Overlay-Modal Navigation Interface)
OMNI completely replaces the traditional sidebar file tree with an elegant, transient overlay system. Instead of hunting through nested folders at the edges of the screen, developers interact with project architecture exactly where their cursor focus is.
*   **Keyboard Flow:** A swift, centered modal overlay triggered by hotkeys. It uses fuzzy matching, recent history, and contextual wildcards to open, move, or delete files without leaving the home row.
*   **Mouse Flow:** A context-aware pie menu overlay that appears at the cursor location. Swiping in a geometric direction triggers rapid file manipulation, utilizing muscle memory rather than precise clicking.

### 2. SCCE (Short-Chaining Command Engine)
The SCCE is a hyper-compact script compiler embedded directly into the IDE's command architecture. It allows developers to construct massive system, Git, and project automation scenarios using macro-expressions under 50 characters.
*   **Micro-Primitives:** Core commands are mapped to dense 1–5 character glyphs (e.g., `cf` for Create File, `rm` for Remove).
*   **Chain Reactions:** Primitives are strung together sequentially using `;`. A single short sequence can execute multiple complex operational phases back-to-back.
*   **Contextual Blobs:** The engine automatically parses current buffer context, active selections, and smart wildcards. This eliminates the need to manually type out long, static file paths.

### 3. Core Philosophy: The Zero-Friction Workspace
1.  **Eyes in the Center:** Information and controls come to the user's cursor; the user never hunts for UI elements at the screen borders.
2.  **Dense, Not Complex:** Power users can execute complex DevOps and file-system workflows faster than writing a standard shell script.
3.  **Visual Elegance:** When idle, the UI overlays disappear completely, leaving a clean, zero-distraction view of the codebase.

## Roadmap

| Phase / Milestone                  | Status     | Priority   | Description                                                                                    |
| :--------------------------------- | :--------- | :--------- | :--------------------------------------------------------------------------------------------- |
| **Phase 1: Core Engine**           | ✅ Complete | 🔴 Critical | Implementation of runtime primitives, SCCE core foundation, and base IO commands.              |
| **Phase 2: UI & Base Editor**      | 🗓️ Planned  | 🟠 High     | Initialization of the OMNI rendering layer and standard text buffer manipulation.              |
| **Phase 3: Subsystem Integration** | 🗓️ Planned  | 🟡 Medium   | Embedding LSP client infrastructure, native Git bindings, and terminal emulation.              |
| **Phase 4: Utility Optimization**  | 🗓️ Planned  | 🟡 Medium   | Refinement and performance profiling of integrated LSP, terminal, and Git utilities.           |
| **Phase 5: Diagnostics**           | 🗓️ Planned  | 🟡 Medium   | Implementation of native debugging abstractions and protocol integration.                      |
| **Phase 6: Contextual Indexing**   | 🗓️ Planned  | 🟢 Low      | Implementation of project-wide analysis engines for symbols, dependencies, and automated docs. |

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.