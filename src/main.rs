use crate::{context::EngineContext, engine::ScceEngine};

mod ast;
mod cli;
mod commands;
mod context;
mod engine;
mod errors;
mod logger;
mod registry;
mod scripts;
mod tui;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let ctx = EngineContext::new();
    let engine = ScceEngine::new(&ctx);

    if args.len() > 1 {
        let input = args[1..].join(" ");

        cli::run(&engine, &ctx, &input);
    } else if let Err(e) = tui::run(&engine, &ctx) {
        eprintln!("[SCCE Error] Interactive CLI failed: {}", e);
        std::process::exit(1);
    }
}
