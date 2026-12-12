# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added
- Disk-backed scripts: `src/scripts.rs` now scans each configured folder for `*.scce` files at startup instead of registering a compiled-in example. Files are flat `key: value` records — four reserved keys (`name`, `glyph`, `description`, `body`), and any other key documents a `{{placeholder}}` used in `body`. Files already written by the TUI's "save as permanent script" flow load unchanged.
- `EngineContext::scripts_folders` (defaults to `["scripts"]`; relative entries resolve against `project_root`, absolute ones are used as-is) so an IDE or a project with its own layout can point the loader at extra folders.
- `ScceScript::placeholders` and `PlaceholderDefinition`, giving every placeholder a human-readable description alongside its name.
- `scripts/` sample scripts: `dbr`, `gpush`, `newmod`, `pft`, `sp`.

### Changed
- `ScceEngine::new` now takes `&EngineContext`, so script loading has somewhere to read its folder configuration from.
- `ScceScript` and `ScriptRegistry` now own `String`s rather than `&'static str`, so runtime-loaded scripts share one type with everything else.
- A malformed `.scce` file is skipped with a warning instead of aborting the whole scan; a missing scripts folder is logged at debug level only.

### Known limitations
- Placeholder substitution is not implemented yet: `{{...}}` in a body is passed through verbatim, and arguments supplied to a script invocation are not forwarded. Loading saved scripts back into the TUI builder is also still pending.

## [0.3.1] - 2026-08-12

### Added
- TUI command list now groups by category (mirrors the registry's `category` field): a non-selectable `── {Category} ──` header row is rendered whenever the category changes, while `↑`/`↓` navigation still moves only across real commands.

### Removed
- `scce help` / `scce h` one-shot CLI command, along with `ScceEngine::print_help()` and `CommandRegistry::print_list()` / `ScriptRegistry::print_list()`. Redundant now that the TUI already lists every command grouped by category — the one-shot CLI surface is now just "run a chain."

## [0.3.0] - 2026-08-12

### Added
- Command categories: `CommandDefinition` now carries a `category: &'static str`, set once per module via a `const CATEGORY` and threaded through every `reg.register(...)` call. `scce help` groups commands by category.
- `src/commands/shared.rs`: extracted `common_locations`, `resolve_base_dir`, `ensure_parents` (moved from `io.rs`) plus a new `run_external` helper that every external-tool wrapper funnels through for consistent, injection-safe process spawning and error handling.
- `src/commands/git.rs`: 15 commands (`gi`, `gcl`, `ga`, `gc`, `gp`, `gl`, `gb`, `gs`, `gd`, `gm`, `gr`, `gt`, `gco`, `gst`, `glo`). All invocations are prefixed with `--no-pager` to prevent hangs when run non-interactively or from the TUI.
- `src/commands/docker.rs`: 11 commands, split between directory-scoped build/compose commands (`db`, `dcu`, `dcd`) and daemon-scoped commands with no location (`dr`, `ds`, `de`, `dl`, `di`, `dp`, `drm`, `drmi`).
- `src/commands/package.rs`: 6 commands (`pi`, `pu`, `pud`, `pb`, `pt`, `pr`) that auto-detect cargo/npm/pip from the manifest file present in the resolved directory and map to each tool's real CLI syntax.
- `src/commands/archive.rs`: 4 commands (`az`, `uz`, `at`, `ut`) wrapping `zip`/`unzip`/`tar`.
- `src/commands/text.rs`: 5 commands (`ct`, `ap`, `fr`, `se`, `ln`) implemented natively via `std::fs`/`std::io` rather than shelling out, for cross-platform portability. Recursive search (`se`) is depth-guarded (`MAX_SEARCH_DEPTH = 32`) against pathological directory structures, and lowercases its query once up front rather than per line.
- 41 new commands total, bringing the registry to 46 across 6 categories, none needing a location unless the operation is genuinely directory-scoped.

### Fixed
- Documented a tokenizer quoting limitation in the README: a `"` appearing mid-token drops everything before it, so a flag value containing spaces must be written as `"-m=value with spaces"` (whole token quoted), not `-m="value with spaces"`. Corrected the existing Flags & Parameters example and the Git Workflow usage example to match.

## [0.2.1] - 2026-08-12

### Added
- Mode menu (the "upper layer" of the TUI): choose between a one-time script (build and run immediately) or a permanent script (build, then save to a file), or exit.
- Permanent scripts: a `SaveMeta` screen collects name, glyph, and description, then writes a `scripts/<glyph>.scce` file (simple `key: value` format mirroring `ScceScript`'s fields).
- Non-exiting navigation model: Esc/q now step back one screen everywhere instead of quitting; the mode menu's "Exit" (or `q` there) is the only way to quit SCCE.
- Auto-reset: after a chain executes successfully or a script is saved, the builder clears itself and returns to the mode menu instead of leaving a stale, already-finished chain on screen.

## [0.2.0] - 2026-08-12

### Added
- Interactive CLI: a Ratatui-based TUI script builder, launched by running the binary with no arguments.
- Guided command construction flow: select a command → select a location (if the command supports one) → add/edit flags (with optional `-name=value` values, or as boolean toggles) → enter arguments.
- Chain review screen: add further commands, delete or clear entries, and execute the assembled chain directly from the TUI.
- `CommandRegistry::all()` and `ScriptRegistry::all()` for stable, sorted iteration over registered commands/scripts (used by the TUI, useful for any future introspection tooling).
- `ratatui` and `crossterm` dependencies.

### Notes
- Placeholder substitution and on-disk script persistence (Phase 2 items) are designed but not yet implemented — tracked for a follow-up release.

## [0.1.0] - 2026-07-03

### Added
- Initial release of the SCCE (Short-Chaining Command Engine) core.
- Implemented Lexer and Parser for the `Action-Location-Flag` syntax with escape sequence support.
- Added `CommandRegistry` and `ScriptRegistry` with unified modular registration pattern.
- Implemented zero-cost hierarchical logging system with macros (`log_info!`, `log_error!`, etc.).
- Added base IO commands: `cf` (create file), `cd` (create folder).
- Added `EngineContext` for state management and dependency injection.
- Added One-Shot execution mode for rapid CLI automation.