//! Package management. Auto-detects npm/cargo/pip by looking for the
//! manifest file each one owns (Cargo.toml, package.json,
//! requirements.txt/pyproject.toml) at the resolved location, then maps
//! the abstract action onto that tool's real CLI syntax. All commands are
//! directory-scoped, since manifest resolution depends on cwd.

use std::path::Path;

use crate::{
    ast::Command,
    commands::shared::{common_locations, resolve_base_dir, run_external},
    context::EngineContext,
    errors::ScceError,
    log_error,
};

const CATEGORY: &str = "Package";

#[derive(Debug, Clone, Copy)]
enum PackageManager {
    Cargo,
    Npm,
    Pip,
}

impl PackageManager {
    fn program(self) -> &'static str {
        match self {
            PackageManager::Cargo => "cargo",
            PackageManager::Npm => "npm",
            PackageManager::Pip => "pip",
        }
    }
}

/// Detects which package manager owns `dir` by looking for its manifest
/// file. Cargo.toml wins over package.json wins over requirements.txt if
/// more than one is present (e.g. a Rust project with a package.json for
/// an embedded docs site).
fn detect_manager(dir: &Path) -> Option<PackageManager> {
    if dir.join("Cargo.toml").is_file() {
        Some(PackageManager::Cargo)
    } else if dir.join("package.json").is_file() {
        Some(PackageManager::Npm)
    } else if dir.join("requirements.txt").is_file() || dir.join("pyproject.toml").is_file() {
        Some(PackageManager::Pip)
    } else {
        None
    }
}

fn require_manager(ctx: &EngineContext, dir: &Path) -> Result<PackageManager, ScceError> {
    detect_manager(dir).ok_or_else(|| {
        let msg = format!(
            "No recognized package manifest (Cargo.toml, package.json, requirements.txt/pyproject.toml) found in {:?}",
            dir
        );
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })
}

// Handlers

fn handle_install(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;
    let pkg = cmd.primary_arg();
    let dev = cmd.has_flag("D");
    let global = cmd.has_flag("g");

    let mut args: Vec<&str> = Vec::new();
    match manager {
        PackageManager::Cargo => {
            if global {
                args.push("install");
                if let Some(pkg) = pkg {
                    args.push(pkg);
                }
            } else if let Some(pkg) = pkg {
                args.push("add");
                args.push(pkg);
                if dev {
                    args.push("--dev");
                }
            } else {
                args.push("build");
            }
        }
        PackageManager::Npm => {
            args.push("install");
            if let Some(pkg) = pkg {
                args.push(pkg);
            }
            if dev {
                args.push("--save-dev");
            }
            if global {
                args.push("-g");
            }
        }
        PackageManager::Pip => {
            args.push("install");
            if let Some(pkg) = pkg {
                args.push(pkg);
            } else {
                args.push("-r");
                args.push("requirements.txt");
            }
        }
    }

    run_external(&ctx.logger, manager.program(), &args, Some(&base_dir))
}

fn handle_uninstall(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;
    let pkg = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing package name to uninstall".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;
    let global = cmd.has_flag("g");

    let mut args: Vec<&str> = Vec::new();
    match manager {
        PackageManager::Cargo => {
            args.push(if global { "uninstall" } else { "remove" });
            args.push(pkg);
        }
        PackageManager::Npm => {
            args.push("uninstall");
            args.push(pkg);
            if global {
                args.push("-g");
            }
        }
        PackageManager::Pip => {
            args.push("uninstall");
            args.push(pkg);
            args.push("-y");
        }
    }

    run_external(&ctx.logger, manager.program(), &args, Some(&base_dir))
}

fn handle_update(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;

    let args: Vec<&str> = match manager {
        PackageManager::Cargo => vec!["update"],
        PackageManager::Npm => vec!["update"],
        PackageManager::Pip => vec!["install", "--upgrade", "-r", "requirements.txt"],
    };

    run_external(&ctx.logger, manager.program(), &args, Some(&base_dir))
}

fn handle_build(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;
    let release = cmd.has_flag("release");

    let args: Vec<&str> = match manager {
        PackageManager::Cargo => {
            if release {
                vec!["build", "--release"]
            } else {
                vec!["build"]
            }
        }
        PackageManager::Npm => vec!["run", "build"],
        PackageManager::Pip => {
            let msg = "pip projects don't have a standard build step".to_string();
            log_error!(ctx.logger, 1, "{}", msg);
            return Err(ScceError::ExecutionFailed(msg));
        }
    };

    run_external(&ctx.logger, manager.program(), &args, Some(&base_dir))
}

fn handle_test(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;
    let filter = cmd.flag("w");

    let mut args: Vec<&str> = match manager {
        PackageManager::Cargo => vec!["test"],
        PackageManager::Npm => vec!["test"],
        PackageManager::Pip => vec!["-m", "pytest"],
    };
    if let Some(pattern) = filter {
        args.push(pattern);
    }

    // pip has no direct "test" subcommand — tests run via `python -m pytest`.
    let program = match manager {
        PackageManager::Pip => "python",
        other => other.program(),
    };

    run_external(&ctx.logger, program, &args, Some(&base_dir))
}

fn handle_run_script(ctx: &EngineContext, cmd: &Command) -> Result<(), ScceError> {
    let base_dir = resolve_base_dir(ctx, cmd);
    let manager = require_manager(ctx, &base_dir)?;
    let script = cmd.primary_arg().ok_or_else(|| {
        let msg = "Missing script/binary name to run".to_string();
        log_error!(ctx.logger, 1, "{}", msg);
        ScceError::ExecutionFailed(msg)
    })?;

    match manager {
        PackageManager::Cargo => {
            run_external(&ctx.logger, "cargo", &["run", "--bin", script], Some(&base_dir))
        }
        PackageManager::Npm => run_external(&ctx.logger, "npm", &["run", script], Some(&base_dir)),
        PackageManager::Pip => run_external(&ctx.logger, "python", &[script], Some(&base_dir)),
    }
}

// Wiring and registering all handlers
pub fn register(reg: &mut crate::registry::CommandRegistry) {
    use crate::registry::FlagDefinition;

    let locs = common_locations();

    reg.register(
        "pi",
        handle_install,
        "Install a dependency (auto-detects npm/cargo/pip)",
        CATEGORY,
        locs.clone(),
        vec![
            FlagDefinition {
                glyph: "D",
                description: "Install as a dev dependency",
            },
            FlagDefinition {
                glyph: "g",
                description: "Install globally",
            },
        ],
    );

    reg.register(
        "pu",
        handle_uninstall,
        "Remove a dependency",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "g",
            description: "Uninstall a global package",
        }],
    );

    reg.register(
        "pud",
        handle_update,
        "Update dependencies to their latest versions",
        CATEGORY,
        locs.clone(),
        vec![],
    );

    reg.register(
        "pb",
        handle_build,
        "Build the project",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "release",
            description: "Build in release/production mode",
        }],
    );

    reg.register(
        "pt",
        handle_test,
        "Run the project's test suite",
        CATEGORY,
        locs.clone(),
        vec![FlagDefinition {
            glyph: "w",
            description: "Filter tests by name/pattern",
        }],
    );

    reg.register(
        "pr",
        handle_run_script,
        "Run a named script or binary",
        CATEGORY,
        locs.clone(),
        vec![],
    );
}
