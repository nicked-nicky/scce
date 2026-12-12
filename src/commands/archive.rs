//! Archive creation/extraction. Shells out to `zip`/`unzip`/`tar` rather
//! than pulling in a compression crate, consistent with how git/docker/
//! package commands wrap existing CLI tools instead of reimplementing
//! them. `tar` ships on Windows 10+, macOS, and Linux out of the box;
//! `zip`/`unzip` don't ship on Windows by default, so those two will
//! surface a clear "not found on PATH" error there unless installed.

use crate::{
    ast::Command,
    commands::shared::{common_locations, resolve_base_dir, run_external},
    context::EngineContext,
    errors::ScceError,
    log_error,
};

const CATEGORY: &str = "Archive";

// Handlers

fn handle_zip(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    if cmd.args.len() < 2 {
        let msg = "Usage: az <output.zip> <source...>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let mut args: Vec<&str> = vec!["-r"];
    args.extend(cmd.args.iter().copied());

    run_external(&ctx.logger, "zip", &args, Some(&base_dir))
}

fn handle_unzip(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let archive = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing archive to extract".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec![archive];
    if let Some(out) = cmd.flag("o") {
        args.push("-d");
        args.push(out);
    }

    run_external(&ctx.logger, "unzip", &args, Some(&base_dir))
}

fn handle_tar(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    if cmd.args.len() < 2 {
        let msg = "Usage: at <output.tar[.gz]> <source...>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let create_flag = if cmd.has_flag("gz") { "-czf" } else { "-cf" };
    let mut args: Vec<&str> = vec![create_flag];
    args.extend(cmd.args.iter().copied());

    run_external(&ctx.logger, "tar", &args, Some(&base_dir))
}

fn handle_untar(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let archive = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing archive to extract".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["-xf", archive];
    if let Some(out) = cmd.flag("o") {
        args.push("-C");
        args.push(out);
    }

    run_external(&ctx.logger, "tar", &args, Some(&base_dir))
}

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    reg.register(
        "az",
        handle_zip,
        "Create a zip archive",
        CATEGORY,
        locs.clone(),
        vec![],
    );

    reg.register(
        "uz",
        handle_unzip,
        "Extract a zip archive",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "o",
            description: "Output directory (default: current)",
        }],
    );

    reg.register(
        "at",
        handle_tar,
        "Create a tar archive",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "gz",
            description: "Gzip-compress the archive (.tar.gz)",
        }],
    );

    reg.register(
        "ut",
        handle_untar,
        "Extract a tar archive",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "o",
            description: "Output directory (default: current)",
        }],
    );
}
