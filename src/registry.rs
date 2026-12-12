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
    /// Which domain this command belongs to (e.g. "IO", "Git", "Docker").
    /// Set once per file at registration time — every `register()` call in
    /// a given `commands/*.rs` module passes the same value — and used to
    /// group the TUI's command list as the command roster grows.
    pub category: &'static str,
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
        category: &'static str,
        locations: Vec<LocationDefinition>,
        flags: Vec<FlagDefinition>,
    ) {
        self.handlers.insert(
            action,
            CommandDefinition {
                handler,
                description: desc,
                category,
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
}

pub struct ScriptRegistry {
    scripts: HashMap<String, ScceScript>,
}

impl ScriptRegistry {
    pub fn new() -> Self {
        Self {
            scripts: HashMap::new(),
        }
    }

    pub fn register(&mut self, script: ScceScript) {
        self.scripts.insert(script.glyph.clone(), script);
    }

    pub fn get(&self, glyph: &str) -> Option<&ScceScript> {
        self.scripts.get(glyph)
    }

    /// Returns all registered scripts sorted alphabetically by glyph.
    pub fn all(&self) -> Vec<(&str, &ScceScript)> {
        let mut entries: Vec<(&str, &ScceScript)> = self
            .scripts
            .iter()
            .map(|(glyph, script)| (glyph.as_str(), script))
            .collect();
        entries.sort_by_key(|(glyph, _)| *glyph);
        entries
    }
}
