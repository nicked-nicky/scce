//! Loads `.scce` script files from disk instead of hardcoding them at
//! compile time — scripts are meant to be as data-driven as commands, and
//! this is what lets the TUI's "save as permanent script" flow (and a
//! user or IDE hand-authoring their own files) actually be read back in.
//!
//! File format is the same flat `key: value` shape the TUI already writes
//! (see `tui::app::save_script`): four reserved keys (`name`, `glyph`,
//! `description`, `body`), plus any other key is treated as a description
//! for a `{{placeholder}}` used in `body` — e.g. a line
//! `planet: Insert a planet name` documents what `{{planet}}` means. Which
//! placeholders a script *has* is always derived by scanning `body`
//! itself (that's the substitution engine's job, not this loader's), so a
//! missing or stale description line can never desync from what actually
//! executes — it just means a less helpful prompt.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    ast::{PlaceholderDefinition, ScceScript},
    context::EngineContext,
    log_debug, log_warn,
    logger::Logger,
    registry::ScriptRegistry,
};

const SCRIPT_EXTENSION: &str = "scce";

/// Scans every folder in `ctx.scripts_folders` for `.scce` files and
/// registers whatever parses successfully.
pub fn load_all(reg: &mut ScriptRegistry, ctx: &EngineContext) {
    for folder in &ctx.scripts_folders {
        let dir = resolve_scripts_dir(&ctx.project_root, folder);
        load_folder(reg, &dir, &ctx.logger);
    }
}

/// Folders may be absolute (an IDE pointing at some fixed location) or
/// relative (the common case — resolved against the project root, same
/// convention as the `@r` location glyph commands already use).
fn resolve_scripts_dir(project_root: &str, folder: &str) -> PathBuf {
    let path = Path::new(folder);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        PathBuf::from(project_root).join(path)
    }
}

/// A configured folder not existing is normal (the default `scripts`
/// folder won't exist in a fresh project) so it's logged at debug level,
/// not a warning. A file that fails to parse is skipped with a warning
/// rather than aborting the whole scan — one malformed script shouldn't
/// take every other script down with it.
fn load_folder(reg: &mut ScriptRegistry, dir: &Path, logger: &Logger) {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => {
            log_debug!(logger, 1, "Scripts folder {:?} not found, skipping", dir);
            return;
        }
    };

    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if path.extension().and_then(|e| e.to_str()) != Some(SCRIPT_EXTENSION) {
            continue;
        }

        match fs::read_to_string(&path) {
            Ok(contents) => match parse_script(&contents) {
                Ok(script) => {
                    log_debug!(logger, 1, "Loaded script '{}' from {:?}", script.glyph, path);
                    reg.register(script);
                }
                Err(e) => log_warn!(logger, 1, "Skipping {:?}: {}", path, e),
            },
            Err(e) => log_warn!(logger, 1, "Failed to read {:?}: {}", path, e),
        }
    }
}

/// Parses a single `.scce` file's contents into a `ScceScript`. Every
/// non-empty line is `key: value`, split on the *first* colon only, so
/// colons inside a value (a body's own syntax, a description's examples,
/// whatever) are preserved intact rather than truncated.
fn parse_script(contents: &str) -> Result<ScceScript, String> {
    let mut name: Option<String> = None;
    let mut glyph: Option<String> = None;
    let mut description: Option<String> = None;
    let mut body: Option<String> = None;
    let mut placeholders: Vec<PlaceholderDefinition> = Vec::new();

    for line in contents.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim().to_string();

        match key {
            "name" => name = Some(value),
            "glyph" => glyph = Some(value),
            "description" => description = Some(value),
            "body" => body = Some(value),
            _ => {
                if let Some(existing) = placeholders.iter_mut().find(|p| p.name == key) {
                    existing.description = value;
                } else {
                    placeholders.push(PlaceholderDefinition {
                        name: key.to_string(),
                        description: value,
                    });
                }
            }
        }
    }

    let glyph = glyph
        .filter(|g| !g.is_empty())
        .ok_or("missing required 'glyph' field")?;
    let body = body
        .filter(|b| !b.is_empty())
        .ok_or("missing required 'body' field")?;
    let name = name.filter(|n| !n.is_empty()).unwrap_or_else(|| glyph.clone());
    let description = description.unwrap_or_default();

    Ok(ScceScript {
        name,
        glyph,
        description,
        body,
        placeholders,
    })
}
