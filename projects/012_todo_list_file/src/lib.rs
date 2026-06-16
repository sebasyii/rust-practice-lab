use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub completed: bool,
}

pub fn load_tasks(_path: impl AsRef<Path>) -> io::Result<Vec<Task>> {
    todo!("load tasks from a file")
}

pub fn save_tasks(_path: impl AsRef<Path>, _tasks: &[Task]) -> io::Result<()> {
    todo!("save tasks to a file")
}

pub fn add_task(_tasks: &mut Vec<Task>, _title: impl Into<String>) {
    todo!("append a new incomplete task")
}

pub fn complete_task(_tasks: &mut [Task], _index: usize) -> bool {
    todo!("mark the one-based task index complete")
}
