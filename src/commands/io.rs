use std::{fs, path::PathBuf};

use crate::{
    ast::Command, context::EngineContext, errors::ScceError, log_debug, log_error, log_info,
    log_warn, logger::Logger,
};

// Common Helpers

fn resolve_base_dir(ctx: &EngineContext, cmd: &Command) -> PathBuf {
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

fn ensure_parents(path: &PathBuf, cmd: &Command, logger: &Logger) -> Result<(), ScceError> {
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

// Handlers

fn handle_create_file(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let filename = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing filename".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 1, "Creating file '{}'", filename);

    let base_dir = resolve_base_dir(ctx, cmd);
    let mut full_path = base_dir.join(filename);

    if let Some(ext) = cmd.flag("e") {
        full_path.set_extension(ext);
    }

    ensure_parents(&full_path, cmd, &ctx.logger)?;

    fs::File::create(&full_path).map_err(|e| {
        let msg = format!("Create file failed: {}", e);
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 1, "Successfully created: {:?}", full_path);
    Ok(())
}

fn handle_create_folder(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let folder_name = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing folder name".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 2, "Creating folder '{}'...", folder_name);

    let base_dir = resolve_base_dir(ctx, cmd);
    let full_path = base_dir.join(folder_name);

    if cmd.has_flag("p") {
        fs::create_dir_all(&full_path)
    } else {
        fs::create_dir(&full_path)
    }
    .map_err(|e| {
        let msg = format!("Creating folder has failed: {}", e);
        log_error!(ctx.logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 2, "[SCCE] Folder created: {:?}", full_path);
    Ok(())
}

fn handle_remove(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing target to remove".to_string();
        log_error!(ctx.logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let base_dir = resolve_base_dir(ctx, cmd);
    let full_path = base_dir.join(target);

    _ = if full_path.is_dir() {
        fs::remove_dir_all(&full_path)
    } else {
        fs::remove_file(&full_path)
    }
    .map_err(|e| {
        let msg = format!("Removing has failed: {:?}", e);
        log_error!(ctx.logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    });

    log_info!(ctx.logger, 2, "Successfully removed: {:?}", target);
    Ok(())
}

fn handle_move(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() != 2 {
        let msg = "Usage: m <source> <dest>".to_string();
        log_error!(ctx.logger, 2, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let src_name = cmd.args[0];
    let dest_name = cmd.args[1];

    log_info!(ctx.logger, 2, "Moving '{}' -> '{}'...", src_name, dest_name);

    let base_dir = resolve_base_dir(ctx, cmd);
    let src = base_dir.join(src_name);
    let dest = base_dir.join(dest_name);

    ensure_parents(&dest, cmd, &ctx.logger)?;

    fs::rename(&src, &dest).map_err(|e| {
        let msg = format!("Move failed: {}", e);
        log_error!(ctx.logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 2, "Successfully moved to: {:?}", dest);
    Ok(())
}

fn handle_copy(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() != 2 {
        let msg = "Usage: cp <source> <dest>".to_string();
        log_error!(ctx.logger, 2, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let src_name = cmd.args[0];
    let dest_name = cmd.args[1];

    log_info!(
        ctx.logger,
        2,
        "Copying '{}' -> '{}'...",
        src_name,
        dest_name
    );

    let base_dir = resolve_base_dir(ctx, cmd);
    let src = base_dir.join(src_name);
    let dest = base_dir.join(dest_name);

    ensure_parents(&dest, cmd, &ctx.logger)?;

    fs::copy(&src, &dest).map_err(|e| {
        let msg = format!("Copy failed: {}", e);
        log_error!(ctx.logger, 2, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    log_info!(ctx.logger, 2, "Successfully copied to: {:?}", dest);
    Ok(())
}

// Wiring and registering all handlers

fn common_locations() -> Vec<crate::registry::LocationDefinition> {
    use crate::registry::LocationDefinition;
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

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    // 1. Create File
    reg.register(
        "cf",
        handle_create_file,
        "Create a new file",
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "e",
                description: "Set file extension (e.g., -e=rs)",
            },
            FlagDefinition {
                glyph: "p",
                description: "Create parent directories if they don't exist",
            },
        ],
    );

    // 2. Create Directory
    reg.register(
        "cd",
        handle_create_folder,
        "Create a new directory",
        locs.clone(),
        vec![FlagDefinition {
            glyph: "p",
            description: "Create parent directories if they don't exist",
        }],
    );

    // 3. Remove
    reg.register(
        "rm",
        handle_remove,
        "Remove a file/directory",
        locs.clone(),
        vec![], // No flags currently implemented for remove
    );

    // 4. Move
    reg.register(
        "mv",
        handle_move,
        "Move a file/directory",
        locs.clone(),
        vec![FlagDefinition {
            glyph: "p",
            description: "Create parent directories for destination",
        }],
    );

    // 5. Copy
    reg.register(
        "cp",
        handle_copy,
        "Copy a file/directory",
        locs.clone(),
        vec![FlagDefinition {
            glyph: "p",
            description: "Create parent directories for destination",
        }],
    );
}
