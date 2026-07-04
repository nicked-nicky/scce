#[derive(Debug, PartialEq)]
pub enum ScceError {
    EmptyCommand,
    UnknownAction(String),
    ExecutionFailed(String),
}
