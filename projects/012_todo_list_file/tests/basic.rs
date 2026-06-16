use std::env;
use std::fs;
use std::path::PathBuf;

use p012_todo_list_file::{add_task, complete_task, load_tasks, save_tasks, Task};

fn temp_file(name: &str) -> PathBuf {
    env::temp_dir().join(format!("p012_{name}_{}.txt", std::process::id()))
}

#[test]
fn mutates_tasks_in_memory() {
    let mut tasks = Vec::new();
    add_task(&mut tasks, "learn Result");
    assert_eq!(tasks[0].title, "learn Result");
    assert!(!tasks[0].completed);
    assert!(complete_task(&mut tasks, 1));
    assert!(tasks[0].completed);
    assert!(!complete_task(&mut tasks, 0));
}

#[test]
fn saves_and_loads_tasks() {
    let path = temp_file("roundtrip");
    let tasks = vec![Task {
        title: "write tests".to_string(),
        completed: true,
    }];

    save_tasks(&path, &tasks).expect("save tasks");
    let loaded = load_tasks(&path).expect("load tasks");
    assert_eq!(loaded, tasks);
    let _ = fs::remove_file(path);
}
