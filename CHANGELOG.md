# Changelog

All notable changes to this project will be documented in this file.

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