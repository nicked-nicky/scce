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

fn main() {
    let args: Vec<String> = std::env::args().collect();

    let engine = ScceEngine::new();
    let ctx = EngineContext::new();

    if args.len() > 1 {
        let input = args[1..].join(" ");

        if input == "h" || input == "help" {
            engine.print_help();
            return;
        }

        cli::run(&engine, &ctx, &input);
    } else {
        println!("Ray IDE SCCE Interactive CLI is not yet implemented.");
        println!("Usage: scce <command_string>");
        println!("       scce help");
    }
}
