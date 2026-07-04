# Changelog

All notable changes to this project will be documented in this file.

## [0.1.0] - 2026-07-03

### Added
- Initial release of the SCCE (Short-Chaining Command Engine) core.
- Implemented Lexer and Parser for the `Action-Location-Flag` syntax with escape sequence support.
- Added `CommandRegistry` and `ScriptRegistry` with unified modular registration pattern.
- Implemented zero-cost hierarchical logging system with macros (`log_info!`, `log_error!`, etc.).
- Added base IO commands: `cf` (create file), `cd` (create folder).
- Added `EngineContext` for state management and dependency injection.
- Added One-Shot execution mode for rapid CLI automation.