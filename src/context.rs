use crate::logger::Logger;

pub struct EngineContext {
    pub project_root: String,
    pub logger: Logger,
}

impl EngineContext {
    pub fn new() -> Self {
        Self {
            project_root: "".to_string(),
            logger: Logger::new(),
        }
    }
}
