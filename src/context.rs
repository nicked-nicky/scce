use crate::logger::Logger;

pub struct EngineContext {
    pub project_root: String,
    pub logger: Logger,
    /// Folders scanned for `.scce` script files at startup, each resolved
    /// relative to `project_root` unless already absolute. Defaults to
    /// just `"scripts"` — matching where the TUI's "save as permanent
    /// script" flow already writes files — but is a plain public `Vec` so
    /// an embedding IDE, or a project with its own layout, can point it at
    /// additional folders before constructing the engine.
    pub scripts_folders: Vec<String>,
}

impl EngineContext {
    pub fn new() -> Self {
        Self {
            project_root: "".to_string(),
            logger: Logger::new(),
            scripts_folders: vec!["scripts".to_string()],
        }
    }
}
