use crate::{
    ast::{CommandChain, parse_chain},
    context::EngineContext,
    errors::ScceError,
    registry::{CommandRegistry, ScriptRegistry},
};

pub struct ScceEngine {
    pub commands: CommandRegistry,
    pub scripts: ScriptRegistry,
}

impl ScceEngine {
    pub fn new() -> Self {
        let mut commands = CommandRegistry::new();
        let mut scripts = ScriptRegistry::new();

        crate::commands::register_all(&mut commands);
        crate::scripts::register_all(&mut scripts);

        Self { commands, scripts }
    }

    pub fn execute_chain(
        &self,
        ctx: &EngineContext,
        chain: &CommandChain,
    ) -> Result<(), ScceError> {
        self.execute_chain_recursive(ctx, chain, 0)
    }

    pub fn execute_chain_recursive(
        &self,
        ctx: &EngineContext,
        chain: &CommandChain,
        depth: usize,
    ) -> Result<(), ScceError> {
        if depth > 10 {
            return Err(ScceError::ExecutionFailed(
                "Max script recursion depth exceeded".into(),
            ));
        }

        for cmd in &chain.commands {
            if let Some(def) = self.commands.get(cmd.action) {
                (def.handler)(ctx, cmd)?;
                continue;
            }

            if let Some(script) = self.scripts.get(cmd.action) {
                let sub_chain = parse_chain(&script.body)?;

                self.execute_chain_recursive(ctx, &sub_chain, depth + 1)?;
                continue;
            }

            return Err(ScceError::UnknownAction(cmd.action.to_string()));
        }

        Ok(())
    }

    pub fn print_help(&self) {
        println!("Ray IDE's SCCE");
        self.commands.print_list();
        println!();
        self.scripts.print_list();
        println!();
    }
}
