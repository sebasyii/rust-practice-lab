use p007_enum_command::{apply_command, parse_command, Command};

#[test]
fn parses_commands() {
    assert_eq!(
        parse_command("add learn ownership"),
        Ok(Command::Add("learn ownership".to_string()))
    );
    assert_eq!(parse_command("remove 2"), Ok(Command::Remove(2)));
    assert!(parse_command("remove nope").is_err());
}

#[test]
fn applies_commands_to_tasks() {
    let mut tasks = vec!["one".to_string(), "two".to_string()];
    assert_eq!(
        apply_command(Command::Add("three".to_string()), &mut tasks),
        vec!["one".to_string(), "two".to_string(), "three".to_string()]
    );
    assert_eq!(
        apply_command(Command::Remove(2), &mut tasks),
        vec!["one".to_string(), "three".to_string()]
    );
    assert!(apply_command(Command::Clear, &mut tasks).is_empty());
}
