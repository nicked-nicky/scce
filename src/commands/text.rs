//! Text and file-content operations. Unlike git/docker/package, these
//! don't wrap an external CLI tool — they go straight through `std::fs`.
//! That's a deliberate choice: `grep`/`ln` aren't guaranteed to exist on
//! every platform SCCE might run on (Windows ships neither by default),
//! so implementing search/symlink natively keeps these commands portable
//! and avoids a process-spawn for what's fundamentally a few lines of I/O.

use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use crate::{
    ast::Command,
    commands::shared::{common_locations, ensure_parents, resolve_base_dir},
    context::EngineContext,
    errors::ScceError,
    log_error, log_info, log_warn,
    logger::Logger,
};

const CATEGORY: &str = "Text";

/// Recursive search is depth-guarded rather than unbounded — a safety net
/// against pathological directory structures (very deep nesting, or a
/// symlink loop) turning a search into a stack-exhausting runaway.
const MAX_SEARCH_DEPTH: usize = 32;

// Handlers

fn handle_cat(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let filename = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing file to print".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let base_dir = resolve_base_dir(ctx, cmd);
    let path = base_dir.join(filename);

    let contents = fs::read_to_string(&path).map_err(|e| {
        let msg = format!("Failed to read {:?}: {}", path, e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    if cmd.has_flag("n") {
        for (i, line) in contents.lines().enumerate() {
            println!("{:>4}  {}", i + 1, line);
        }
    } else {
        print!("{}", contents);
    }

    Ok(())
}

fn handle_append(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() < 2 {
        let msg = "Usage: ap <file> <text...>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let filename = cmd.args[0];
    let text = cmd.args[1..].join(" ");

    let base_dir = resolve_base_dir(ctx, cmd);
    let path = base_dir.join(filename);

    ensure_parents(&path, cmd, &ctx.logger)?;

    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| {
            let msg = format!("Failed to open {:?}: {}", path, e);
            log_error!(ctx.logger, 1, "{}", msg);
            ScceError::ExecutionFailed(msg)
        })?;

    writeln!(file, "{}", text).map_err(|e| {
        let msg = format!("Failed to append to {:?}: {}", path, e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 1, "Appended to {:?}", path);
    Ok(())
}

fn handle_find_replace(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() < 3 {
        let msg = "Usage: fr <file> <find> <replace>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let filename = cmd.args[0];
    let find = cmd.args[1];
    let replace = cmd.args[2];

    let base_dir = resolve_base_dir(ctx, cmd);
    let path = base_dir.join(filename);

    let contents = fs::read_to_string(&path).map_err(|e| {
        let msg = format!("Failed to read {:?}: {}", path, e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let updated = if cmd.has_flag("all") {
        contents.replace(find, replace)
    } else {
        contents.replacen(find, replace, 1)
    };

    fs::write(&path, updated).map_err(|e| {
        let msg = format!("Failed to write {:?}: {}", path, e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 1, "Updated {:?}", path);
    Ok(())
}

fn handle_search(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let query = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing search text".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let base_dir = resolve_base_dir(ctx, cmd);
    let case_insensitive = cmd.has_flag("i");
    let recursive = !cmd.has_flag("shallow");

    // Lowercase the query once up front rather than on every line compared
    // against it — search_dir is recursive and may scan many files.
    let query_lower = if case_insensitive {
        Some(query.to_lowercase())
    } else {
        None
    };

    let mut matches = 0usize;
    search_dir(
        &base_dir,
        query,
        query_lower.as_deref(),
        recursive,
        0,
        &mut matches,
        &ctx.logger,
    )?;

    log_info!(ctx.logger, 1, "Found {} matching line(s)", matches);
    Ok(())
}

fn search_dir(
    dir: &Path,
    query: &str,
    query_lower: Option<&str>,
    recursive: bool,
    depth: usize,
    matches: &mut usize,
    logger: &Logger,
) -> Result<(), ScceError> {
    if depth > MAX_SEARCH_DEPTH {
        log_warn!(logger, 1, "Search stopped at max depth ({})", MAX_SEARCH_DEPTH);
        return Ok(());
    }

    let entries = fs::read_dir(dir).map_err(|e| {
        let msg = format!("Failed to read directory {:?}: {}", dir, e);
        log_error!(logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    for entry in entries {
        let Ok(entry) = entry else { continue };
        let path = entry.path();

        if path.is_dir() {
            if recursive {
                search_dir(
                    &path,
                    query,
                    query_lower,
                    recursive,
                    depth + 1,
                    matches,
                    logger,
                )?;
            }
            continue;
        }

        // Skip unreadable/binary files rather than failing the whole search.
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };

        for (i, line) in contents.lines().enumerate() {
            let found = match query_lower {
                Some(ql) => line.to_lowercase().contains(ql),
                None => line.contains(query),
            };
            if found {
                println!("{}:{}: {}", path.display(), i + 1, line.trim());
                *matches += 1;
            }
        }
    }

    Ok(())
}

fn handle_symlink(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() < 2 {
        let msg = "Usage: ln <target> <link_name>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let target_name = cmd.args[0];
    let link_name = cmd.args[1];

    let base_dir = resolve_base_dir(ctx, cmd);
    let target = base_dir.join(target_name);
    let link = base_dir.join(link_name);

    ensure_parents(&link, cmd, &ctx.logger)?;

    create_symlink(&target, &link).map_err(|e| {
        let msg = format!("Failed to create symlink {:?} -> {:?}: {}", link, target, e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 1, "Created symlink {:?} -> {:?}", link, target);
    Ok(())
}

#[cfg(unix)]
fn create_symlink(target: &PathBuf, link: &PathBuf) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn create_symlink(target: &PathBuf, link: &PathBuf) -> std::io::Result<()> {
    if target.is_dir() {
        std::os::windows::fs::symlink_dir(target, link)
    } else {
        std::os::windows::fs::symlink_file(target, link)
    }
}

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    reg.register(
        "ct",
        handle_cat,
        "Print a file's contents",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "n",
            description: "Show line numbers",
        }],
    );

    reg.register(
        "ap",
        handle_append,
        "Append text to a file",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "p",
            description: "Create parent directories if they don't exist",
        }],
    );

    reg.register(
        "fr",
        handle_find_replace,
        "Find and replace text in a file",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "all",
            description: "Replace all occurrences (default: first only)",
        }],
    );

    reg.register(
        "se",
        handle_search,
        "Search for text across files",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "i",
                description: "Case-insensitive search",
            },
            FlagDefinition {
                glyph: "shallow",
                description: "Don't recurse into subdirectories",
            },
        ],
    );

    reg.register(
        "ln",
        handle_symlink,
        "Create a symlink",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "p",
            description: "Create parent directories if they don't exist",
        }],
    );
}
