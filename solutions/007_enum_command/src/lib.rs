#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Add(String),
    Remove(usize),
    Clear,
    List,
}

pub fn parse_command(input: &str) -> Result<Command, String> {
    let parts: Vec<&str> = input.split_whitespace().collect();
    match parts.as_slice() {
        ["add", rest @ ..] if !rest.is_empty() => Ok(Command::Add(rest.join(" "))),
        ["remove", index] => index
            .parse::<usize>()
            .map(Command::Remove)
            .map_err(|_| "remove needs a numeric index".to_string()),
        ["clear"] => Ok(Command::Clear),
        ["list"] => Ok(Command::List),
        [] => Err("command is empty".to_string()),
        _ => Err("unknown command".to_string()),
    }
}

pub fn apply_command(command: Command, tasks: &mut Vec<String>) -> Vec<String> {
    match command {
        Command::Add(task) => tasks.push(task),
        Command::Remove(index) => {
            if index > 0 && index <= tasks.len() {
                tasks.remove(index - 1);
            }
        }
        Command::Clear => tasks.clear(),
        Command::List => {}
    }

    tasks.clone()
}
