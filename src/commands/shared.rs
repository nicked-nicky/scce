//! Helpers shared by every `commands/*.rs` module: resolving where a
//! command should operate (`resolve_base_dir`, `common_locations`), a
//! couple of small filesystem conveniences, and a single entry point for
//! spawning external CLI tools (`run_external`) that every wrapper command
//! (git, docker, npm/cargo/pip, tar/zip, ...) goes through. Keeping all of
//! this in one place is what lets every new command follow the exact same
//! convention for locations, errors, and process handling instead of each
//! file reinventing it slightly differently.

use std::{
    fs,
    path::{Path, PathBuf},
};

use crate::{
    ast::Command, context::EngineContext, errors::ScceError, log_debug, log_error, log_info,
    log_warn, logger::Logger, registry::LocationDefinition,
};

/// The three location glyphs every directory-scoped command shares:
/// `@r` (project root), `@m` (manual path, taken from the last argument),
/// and the implicit "unset" default of the current working directory.
/// Commands that don't operate on a directory at all (e.g. commands
/// addressing a Docker container by name) should register with `vec![]`
/// instead of this — see `docker.rs` for the daemon-scoped ones.
pub fn common_locations() -> Vec<LocationDefinition> {
    vec![
        LocationDefinition {
            glyph: "@r",
            description: "Project root (from context)",
        },
        LocationDefinition {
            glyph: "@m",
            description: "Manual path (last argument)",
        },
        LocationDefinition {
            glyph: "unset",
            description: "When unset, location is defaulted to CWD",
        },
    ]
}

/// Resolves the directory a command should operate in, based on its
/// location glyph (`@r`, `@m`, or unset/CWD).
pub fn resolve_base_dir(ctx: &EngineContext, cmd: &Command) -> PathBuf {
    log_debug!(ctx.logger, 0, "{:?}", cmd.args);
    log_info!(ctx.logger, 2, "Resolving location flag");
    match cmd.location().unwrap_or("") {
        "r" => {
            log_info!(
                ctx.logger,
                3,
                "Location is set to project root, using path from context"
            );
            PathBuf::from(&ctx.project_root)
        }
        "m" => {
            if let Some(path) = cmd.args.last()
                && cmd.args.len() > 1
            {
                log_info!(
                    ctx.logger,
                    3,
                    "Location is set to manual, using path from argument"
                );
                PathBuf::from(path)
            } else {
                log_warn!(
                    ctx.logger,
                    3,
                    "Location is set to manual, path is not provided, using CWD"
                );
                PathBuf::from(".")
            }
        }
        _ => {
            log_info!(ctx.logger, 3, "Location is unset, using CWD");
            PathBuf::from(".")
        }
    }
}

/// Creates parent directories for `path` when the command carries the `-p`
/// flag. Shared by IO and text commands that write files.
pub fn ensure_parents(path: &PathBuf, cmd: &Command, logger: &Logger) -> Result<(), ScceError> {
    if cmd.has_flag("p") {
        log_info!(logger, 2, "Resolving flag 'p'");
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| {
                let msg = format!("Failed to create parent dirs: {}", e);
                log_error!(logger, 2, "{}", msg);
                ScceError::ExecutionFailed(msg)
            })?;
        }
        log_info!(
            logger,
            2,
            "Flag 'p' resolved, parent directories are ensured."
        );
    }
    Ok(())
}

/// Runs an external program with the given arguments, optionally inside
/// `cwd`, inheriting stdio so output streams straight to the terminal —
/// no buffering overhead, and the user sees exactly what the wrapped tool
/// would normally print (progress bars, prompts, colored output, ...).
///
/// `cwd: None` is for daemon/resource-addressed commands that don't
/// operate on a directory at all (e.g. `docker stop <container>`).
///
/// Every command that wraps a third-party CLI tool goes through this one
/// helper, so they all fail, log, and report status identically: a
/// missing binary produces a clear "not found on PATH" error rather than
/// a raw OS error, and a non-zero exit code is always surfaced as an
/// `ScceError` rather than silently ignored.
pub fn run_external(
    logger: &Logger,
    program: &str,
    args: &[&str],
    cwd: Option<&Path>,
) -> Result<(), ScceError> {
    log_debug!(logger, 2, "Running: {} {:?} (cwd: {:?})", program, args, cwd);

    let mut command = std::process::Command::new(program);
    command.args(args);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }

    let status = command.status().map_err(|e| {
        let msg = if e.kind() == std::io::ErrorKind::NotFound {
            format!("'{}' not found on PATH — is it installed?", program)
        } else {
            format!("Failed to launch '{}': {}", program, e)
        };
        log_error!(logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    if !status.success() {
        let msg = match status.code() {
            Some(code) => format!("'{}' exited with status {}", program, code),
            None => format!("'{}' was terminated by a signal", program),
        };
        log_error!(logger, 2, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    log_info!(logger, 2, "'{}' completed successfully", program);
    Ok(())
}
