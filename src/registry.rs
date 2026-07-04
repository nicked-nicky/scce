use std::collections::HashMap;

use crate::{
    ast::{Command, ScceScript},
    context::EngineContext,
    errors::ScceError,
};

pub type CommandHandler = fn(&EngineContext, &Command) -> Result<(), ScceError>;

pub struct CommandDefinition {
    pub handler: CommandHandler,
    pub description: &'static str,
}

pub struct CommandRegistry {
    handlers: HashMap<&'static str, CommandDefinition>,
}

impl CommandRegistry {
    pub fn new() -> Self {
        Self {
            handlers: HashMap::new(),
        }
    }

    pub fn register(&mut self, action: &'static str, handler: CommandHandler, desc: &'static str) {
        self.handlers.insert(
            action,
            CommandDefinition {
                handler,
                description: desc,
            },
        );
    }

    pub fn get(&self, action: &str) -> Option<&CommandDefinition> {
        self.handlers.get(action)
    }

    pub fn print_list(&self) {
        if self.handlers.len() == 0 {
            println!("No commands available");
            return;
        }
        println!("\n--- Available Commands ---");
        for (glyph, def) in &self.handlers {
            println!("  {:<5} : {}", glyph, def.description);
        }
    }
}

pub struct ScriptRegistry {
    scripts: HashMap<&'static str, ScceScript>,
}

impl ScriptRegistry {
    pub fn new() -> Self {
        Self {
            scripts: HashMap::new(),
        }
    }

    pub fn register(&mut self, script: ScceScript) {
        self.scripts.insert(script.glyph, script);
    }

    pub fn get(&self, glyph: &str) -> Option<&ScceScript> {
        self.scripts.get(glyph)
    }

    pub fn print_list(&self) {
        if self.scripts.len() == 0 {
            println!("No scripts available");
            return;
        }
        println!("\n--- Available Scripts ---");
        for (_, script) in &self.scripts {
            println!(
                "  {:<5} : {} ({})",
                script.glyph, script.name, script.description
            );
        }
    }
}
