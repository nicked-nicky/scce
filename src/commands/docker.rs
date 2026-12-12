//! Docker integration. Unlike git, most of these commands address a
//! container or image by name/id through the Docker daemon and don't
//! operate on a directory at all — those register with no locations.
//! Only the ones that genuinely need a directory (building an image from
//! a Dockerfile, or running compose against a docker-compose.yml) get the
//! standard `@r`/`@m`/CWD location set.

use crate::{
    ast::Command,
    commands::shared::{common_locations, resolve_base_dir, run_external},
    context::EngineContext,
    errors::ScceError,
    log_error,
};

const CATEGORY: &str = "Docker";

// Handlers — directory-scoped (build context / compose file location)

fn handle_build(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["build"];

    if let Some(tag) = cmd.flag("t") {
        args.push("-t");
        args.push(tag);
    }
    if let Some(dockerfile) = cmd.flag("f") {
        args.push("-f");
        args.push(dockerfile);
    }
    args.push(".");

    run_external(&ctx.logger, "docker", &args, Some(&base_dir))
}

fn handle_compose_up(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["compose", "up"];

    if cmd.has_flag("d") {
        args.push("-d");
    }

    run_external(&ctx.logger, "docker", &args, Some(&base_dir))
}

fn handle_compose_down(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let mut args: Vec<&str> = vec!["compose", "down"];

    if cmd.has_flag("v") {
        args.push("-v");
    }

    run_external(&ctx.logger, "docker", &args, Some(&base_dir))
}

// Handlers — daemon-scoped (no location: addressed by name/id, not a path)

fn handle_run(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let image = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing image name to run".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["run"];
    if cmd.has_flag("d") {
        args.push("-d");
    }
    if let Some(name) = cmd.flag("n") {
        args.push("--name");
        args.push(name);
    }
    if let Some(port) = cmd.flag("p") {
        args.push("-p");
        args.push(port);
    }
    if let Some(vol) = cmd.flag("v") {
        args.push("-v");
        args.push(vol);
    }
    args.push(image);

    run_external(&ctx.logger, "docker", &args, None)
}

fn handle_stop(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing container name/id to stop".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    run_external(&ctx.logger, "docker", &["stop", target], None)
}

fn handle_exec(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    if cmd.args.len() < 2 {
        let msg = "Usage: de <container> <command...>".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        return Err(ScceError::ExecutionFailed(msg));
    }

    let mut args: Vec<&str> = vec!["exec"];
    if cmd.has_flag("it") {
        args.push("-it");
    }
    args.extend(cmd.args.iter().copied());

    run_external(&ctx.logger, "docker", &args, None)
}

fn handle_logs(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing container name/id".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["logs"];
    if cmd.has_flag("f") {
        args.push("-f");
    }
    args.push(target);

    run_external(&ctx.logger, "docker", &args, None)
}

fn handle_images(ctx: &EngineContext, _cmd: &Command) -> Result<(), ScceError> {
    run_external(&ctx.logger, "docker", &["images"], None)
}

fn handle_ps(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let mut args: Vec<&str> = vec!["ps"];
    if cmd.has_flag("a") {
        args.push("-a");
    }

    run_external(&ctx.logger, "docker", &args, None)
}

fn handle_rm_container(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing container name/id to remove".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["rm"];
    if cmd.has_flag("f") {
        args.push("-f");
    }
    args.push(target);

    run_external(&ctx.logger, "docker", &args, None)
}

fn handle_rmi(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let target = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing image name/id to remove".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    let mut args: Vec<&str> = vec!["rmi"];
    if cmd.has_flag("f") {
        args.push("-f");
    }
    args.push(target);

    run_external(&ctx.logger, "docker", &args, None)
}

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    reg.register(
        "db",
        handle_build,
        "Build an image from a Dockerfile",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "t",
                description: "Tag for the built image (e.g., -t=myapp)",
            },
            FlagDefinition {
                glyph: "f",
                description: "Path to a Dockerfile other than the default",
            },
        ],
    );

    reg.register(
        "dcu",
        handle_compose_up,
        "Start services defined in docker-compose.yml",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "d",
            description: "Run detached (in the background)",
        }],
    );

    reg.register(
        "dcd",
        handle_compose_down,
        "Stop services defined in docker-compose.yml",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "v",
            description: "Also remove named volumes",
        }],
    );

    reg.register(
        "dr",
        handle_run,
        "Run a container from an image",
        CATEGORY,
        vec![],
        vec![
            FlagDefinition {
                glyph: "d",
                description: "Run detached (in the background)",
            },
            FlagDefinition {
                glyph: "n",
                description: "Container name",
            },
            FlagDefinition {
                glyph: "p",
                description: "Port mapping (e.g., -p=8080:80)",
            },
            FlagDefinition {
                glyph: "v",
                description: "Volume mount (e.g., -v=/host:/container)",
            },
        ],
    );

    reg.register(
        "ds",
        handle_stop,
        "Stop a running container",
        CATEGORY,
        vec![],
        vec![],
    );

    reg.register(
        "de",
        handle_exec,
        "Run a command inside a running container",
        CATEGORY,
        vec![],
        vec![FlagDefinition {
            glyph: "it",
            description: "Interactive terminal session",
        }],
    );

    reg.register(
        "dl",
        handle_logs,
        "Show a container's logs",
        CATEGORY,
        vec![],
        vec![FlagDefinition {
            glyph: "f",
            description: "Follow log output",
        }],
    );

    reg.register(
        "di",
        handle_images,
        "List local images",
        CATEGORY,
        vec![],
        vec![],
    );

    reg.register(
        "dp",
        handle_ps,
        "List containers",
        CATEGORY,
        vec![],
        vec![FlagDefinition {
            glyph: "a",
            description: "Include stopped containers",
        }],
    );

    reg.register(
        "drm",
        handle_rm_container,
        "Remove a container",
        CATEGORY,
        vec![],
        vec![FlagDefinition {
            glyph: "f",
            description: "Force removal of a running container",
        }],
    );

    reg.register(
        "drmi",
        handle_rmi,
        "Remove an image",
        CATEGORY,
        vec![],
        vec![FlagDefinition {
            glyph: "f",
            description: "Force removal",
        }],
    );
}
