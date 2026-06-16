#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Add(String),
    Remove(usize),
    Clear,
    List,
}

pub fn parse_command(_input: &str) -> Result<Command, String> {
    todo!("parse text into a command")
}

pub fn apply_command(_command: Command, _tasks: &mut Vec<String>) -> Vec<String> {
    todo!("apply the command and return the task snapshot")
}
