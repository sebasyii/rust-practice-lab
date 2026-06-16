use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use p012_todo_list_file::{add_task, load_tasks, save_tasks};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 || args[0] != "add" {
        eprintln!("usage: todo add <task title>");
        return ExitCode::FAILURE;
    }

    let path = PathBuf::from("todo.txt");
    let mut tasks = match load_tasks(&path) {
        Ok(tasks) => tasks,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    add_task(&mut tasks, args[1..].join(" "));
    match save_tasks(path, &tasks) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
