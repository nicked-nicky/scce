//! Git integration. Every command here is directory-scoped (it operates on
//! whatever repo lives at the resolved location), so they all take the
//! standard `@r`/`@m`/CWD location set, same as the IO commands.

use std::path::Path;

use crate::{
    ast::Command,
    commands::shared::{common_locations, resolve_base_dir, run_external},
    context::EngineContext,
    errors::ScceError,
    log_error,
    logger::Logger,
};

const CATEGORY: &str = "Git";

/// Runs git with `--no-pager` prefixed globally, so subcommands that would
/// otherwise invoke `less` (log, diff, branch -v, ...) can't hang waiting
/// for pager input — this matters a lot when git is being driven from the
/// TUI or a non-interactive script, where nobody's there to press `q`.
fn run_git(logger: &Logger, args: &[&str], cwd: &Path) -> Result<(), ScceError> {
    let mut full_args: Vec<&str> = vec!["--no-pager"];
    full_args.extend_from_slice(args);
    run_external(logger, "git", &full_args, Some(cwd))
}

// Handlers

fn handle_init(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    run_git(&ctx.logger, &["init"], &base_dir)
}

fn handle_clone(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let url = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing repository URL to clone".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["clone"];
    if let Some(branch) = cmd.flag("b") {
        args.push("-b");
        args.push(branch);
    }
    args.push(url);

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_add(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["add"];

    if cmd.has_flag("A") {
        args.push("-A");
    } else if cmd.args.is_empty() {
        args.push(".");
    } else {
        args.extend(cmd.args.iter().copied());
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_commit(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["commit"];

    let amend = cmd.has_flag("amend");
    if amend {
        args.push("--amend");
    }

    match cmd.flag("m") {
        Some(msg) => {
            args.push("-m");
            args.push(msg);
        }
        None if !amend => {
            let msg = "Missing commit message (-m=<msg>)".to_string();
            log_error!(ctx.logger, 1, "{}", msg);
            return Err(ScceError::ExecutionFailed(msg));
        }
        None => {}
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_push(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["push"];

    if cmd.has_flag("f") {
        args.push("--force");
    }
    if let Some(remote) = cmd.flag("r") {
        args.push(remote);
        if let Some(branch) = cmd.flag("b") {
            args.push(branch);
        }
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_pull(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["pull"];

    if let Some(remote) = cmd.flag("r") {
        args.push(remote);
        if let Some(branch) = cmd.flag("b") {
            args.push(branch);
        }
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_branch(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["branch"];

    if cmd.has_flag("d") {
        args.push("-d");
    }
    if let Some(name) = cmd.primary_arg() {
        args.push(name);
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_status(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["status"];

    if cmd.has_flag("s") {
        args.push("--short");
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_diff(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["diff"];

    if cmd.has_flag("staged") {
        args.push("--staged");
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_merge(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let branch = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing branch to merge".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["merge"];
    if cmd.has_flag("no-ff") {
        args.push("--no-ff");
    }
    args.push(branch);

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_reset(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["reset"];

    if cmd.has_flag("hard") {
        args.push("--hard");
    } else if cmd.has_flag("soft") {
        args.push("--soft");
    }
    if let Some(target) = cmd.primary_arg() {
        args.push(target);
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_tag(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["tag"];

    if cmd.has_flag("d") {
        args.push("-d");
    }
    if let Some(name) = cmd.primary_arg() {
        args.push(name);
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_checkout(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing branch/commit to checkout".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["checkout"];
    if cmd.has_flag("b") {
        args.push("-b");
    }
    args.push(target);

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_stash(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["stash"];

    if cmd.has_flag("pop") {
        args.push("pop");
    }

    run_git(&ctx.logger, &args, &base_dir)
}

fn handle_log(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["log"];

    if let Some(n) = cmd.flag("n") {
        args.push("-n");
        args.push(n);
    }

    run_git(&ctx.logger, &args, &base_dir)
}

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    reg.register(
        "gi",
        handle_init,
        "Initialize a git repository",
        CATEGORY,
        locs.clone(),
        vec![],
    );

    reg.register(
        "gcl",
        handle_clone,
        "Clone a repository",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "b",
            description: "Clone a specific branch",
        }],
    );

    reg.register(
        "ga",
        handle_add,
        "Stage files for commit",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "A",
            description: "Stage all changes (git add -A)",
        }],
    );

    reg.register(
        "gc",
        handle_commit,
        "Commit staged changes",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "m",
                description: "Commit message (e.g., -m=\"Fix bug\")",
            },
            FlagDefinition {
                glyph: "amend",
                description: "Amend the previous commit",
            },
        ],
    );

    reg.register(
        "gp",
        handle_push,
        "Push commits to a remote",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "r",
                description: "Remote name (e.g., -r=origin)",
            },
            FlagDefinition {
                glyph: "b",
                description: "Branch name",
            },
            FlagDefinition {
                glyph: "f",
                description: "Force push",
            },
        ],
    );

    reg.register(
        "gl",
        handle_pull,
        "Pull commits from a remote",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "r",
                description: "Remote name (e.g., -r=origin)",
            },
            FlagDefinition {
                glyph: "b",
                description: "Branch name",
            },
        ],
    );

    reg.register(
        "gb",
        handle_branch,
        "Create or list branches",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "d",
            description: "Delete the named branch instead of creating it",
        }],
    );

    reg.register(
        "gs",
        handle_status,
        "Show working tree status",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "s",
            description: "Short format",
        }],
    );

    reg.register(
        "gd",
        handle_diff,
        "Show changes between commits/working tree",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "staged",
            description: "Diff staged changes only",
        }],
    );

    reg.register(
        "gm",
        handle_merge,
        "Merge a branch into the current one",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "no-ff",
            description: "Always create a merge commit",
        }],
    );

    reg.register(
        "gr",
        handle_reset,
        "Reset current HEAD to a state",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "hard",
                description: "Discard working tree changes too",
            },
            FlagDefinition {
                glyph: "soft",
                description: "Keep changes staged",
            },
        ],
    );

    reg.register(
        "gt",
        handle_tag,
        "Create or delete a tag",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "d",
            description: "Delete the named tag",
        }],
    );

    reg.register(
        "gco",
        handle_checkout,
        "Switch branches or restore files",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "b",
            description: "Create the branch before switching to it",
        }],
    );

    reg.register(
        "gst",
        handle_stash,
        "Stash working tree changes",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "pop",
            description: "Apply and drop the latest stash instead of saving a new one",
        }],
    );

    reg.register(
        "glo",
        handle_log,
        "Show commit log",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "n",
            description: "Limit to <n> most recent commits",
        }],
    );
}
