use crate::{ast::parse_chain, context::EngineContext, engine::ScceEngine, log_error, log_info};

pub const SPLASH: &'static str = r"
 .|'''.|    ..|'''.|   ..|'''.| '||''''|  
 ||..  '  .|'     '  .|'     '   ||  .    
  ''|||.  ||         ||          ||''|    
.     '|| '|.      . '|.      .  ||       
|'....|'   ''|....'   ''|....'  .||.....| 
        Short-Chain Command Engine        ";

pub fn run(engine: &ScceEngine, ctx: &EngineContext, input: &str) {
    if !ctx.logger.silent {
        print!("{SPLASH}\n\n");
    }

    log_info!(ctx.logger, 0, "Executing script '{}'", input);

    match parse_chain(input) {
        Ok(chain) => match engine.execute_chain(ctx, &chain) {
            Ok(_) => log_info!(ctx.logger, 0, "Execution finished successfully."),
            Err(e) => {
                let msg = format!("Execution Error: {:?}", e);
                log_error!(ctx.logger, 0, "{}", msg);
            }
        },
        Err(e) => {
            let msg = format!("Parse Error: {:?}", e);
            log_error!(ctx.logger, 0, "{}", msg);
        }
    }
}
