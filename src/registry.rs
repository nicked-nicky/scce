use std::collections::HashMap;

use crate::{
    ast::{Command, ScceScript},
    context::EngineContext,
    errors::ScceError,
};

pub type CommandHandler = fn(&EngineContext, &Command) -> Result<(), ScceError>;

pub struct FlagDefinition {
    pub glyph: &'static str,
    pub description: &'static str,
}

#[derive(Clone)]
pub struct LocationDefinition {
    pub glyph: &'static str,
    pub description: &'static str,
}

pub struct CommandDefinition {
    pub handler: CommandHandler,
    pub description: &'static str,
    pub locations: Vec<LocationDefinition>,
    pub flags: Vec<FlagDefinition>,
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

    pub fn register(
        &mut self,
        action: &'static str,
        handler: CommandHandler,
        desc: &'static str,
        locations: Vec<LocationDefinition>,
        flags: Vec<FlagDefinition>,
    ) {
        self.handlers.insert(
            action,
            CommandDefinition {
                handler,
                description: desc,
                locations,
                flags,
            },
        );
    }

    pub fn get(&self, action: &str) -> Option<&CommandDefinition> {
        self.handlers.get(action)
    }

    /// Returns all registered commands sorted alphabetically by glyph.
    /// Used by consumers (e.g. the interactive CLI) that need stable ordering
    /// for display, since the underlying map has none.
    pub fn all(&self) -> Vec<(&'static str, &CommandDefinition)> {
        let mut entries: Vec<(&'static str, &CommandDefinition)> =
            self.handlers.iter().map(|(glyph, def)| (*glyph, def)).collect();
        entries.sort_by_key(|(glyph, _)| *glyph);
        entries
    }

    pub fn print_list(&self) {
        if self.handlers.is_empty() {
            println!("No commands available");
            return;
        }

        println!("\n--- Available Commands ---");
        for (glyph, def) in &self.handlers {
            println!("  {:<5} : {}", glyph, def.description);

            // Only print locations if they exist
            if !def.locations.is_empty() {
                println!("        Locations:");
                for loc in &def.locations {
                    println!("          {:<5} : {}", loc.glyph, loc.description);
                }
            }

            // Print the newly added flags!
            if !def.flags.is_empty() {
                println!("        Flags:");
                for flag in &def.flags {
                    println!("          -{:<5} : {}", flag.glyph, flag.description);
                }
            }
            println!(); // Empty line for readability between commands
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

    /// Returns all registered scripts sorted alphabetically by glyph.
    pub fn all(&self) -> Vec<(&'static str, &ScceScript)> {
        let mut entries: Vec<(&'static str, &ScceScript)> =
            self.scripts.iter().map(|(glyph, script)| (*glyph, script)).collect();
        entries.sort_by_key(|(glyph, _)| *glyph);
        entries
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
