use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub title: String,
    pub completed: bool,
}

pub fn load_tasks(path: impl AsRef<Path>) -> io::Result<Vec<Task>> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };

    let tasks = content
        .lines()
        .filter_map(|line| {
            let (flag, title) = line.split_once('\t')?;
            Some(Task {
                title: title.to_string(),
                completed: flag == "1",
            })
        })
        .collect();

    Ok(tasks)
}

pub fn save_tasks(path: impl AsRef<Path>, tasks: &[Task]) -> io::Result<()> {
    let mut content = String::new();
    for task in tasks {
        let flag = if task.completed { "1" } else { "0" };
        content.push_str(flag);
        content.push('\t');
        content.push_str(&task.title);
        content.push('\n');
    }
    fs::write(path, content)
}

pub fn add_task(tasks: &mut Vec<Task>, title: impl Into<String>) {
    tasks.push(Task {
        title: title.into(),
        completed: false,
    });
}

pub fn complete_task(tasks: &mut [Task], index: usize) -> bool {
    if index == 0 || index > tasks.len() {
        return false;
    }

    tasks[index - 1].completed = true;
    true
}
