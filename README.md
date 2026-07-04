# SCCE (Short-Chaining Command Engine)

> A hyper-compact script compiler for rapid file-system and project automation.

![Rust](https://shields.io/badge/Rust-v.1.96.0-c52022?labelColor=8e181a&logo=rust&logoColor=ffffff)

## Overview

SCCE is a Rust-based command engine designed to replace verbose shell scripts with dense, chainable micro-primitives. It allows developers to execute complex operational phases—such as file creation, directory management, and context-aware path resolution—using macro-expressions under 50 characters.

## Core Concepts

### 1. Micro-Primitives
Core commands are mapped to 1–5 character glyphs to minimize keystrokes:
*   `cf`: Create File
*   `cd`: Create Directory
*   `rm`: Remove File/Directory
*   `mv`: Move/Rename
*   `cp`: Copy

### 2. Chain Reactions
Primitives are strung together sequentially using `;`. The engine executes them in order, allowing for multi-step workflows in a single line.
*   **Example:** `cf@r -e=rs "main"; cd@r "src"` 
    *(Creates a Rust file in the root, then creates a src directory in the root)*

### 3. Contextual Resolution
The engine uses "Location Blobs" to resolve paths without typing full directories:
*   `@r`: Resolves to the Project Root.
*   `@m`: Resolves to a Manual path provided in arguments.
*   **(Default)**: Resolves to the Current Working Directory (CWD).

## Usage

Run the engine by passing your command string as an argument:

```bash
./scce-linux-x86_64 "cf@r -e=rs main; cd@r src"
```

To see all available commands and scripts:
```bash
./scce-linux-x86_64 help
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.