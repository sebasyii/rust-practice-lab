use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

#[derive(Debug, Clone)]
struct Project {
    id: String,
    title: String,
    package: String,
    dir: String,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        return Ok(());
    };

    let root = workspace_root()?;
    match command.as_str() {
        "list" => list_projects(&root),
        "check-project" => {
            let id = args
                .next()
                .ok_or_else(|| "usage: cargo xtask check-project <id>".to_string())?;
            check_project(&root, &id)
        }
        "validate-structure" => validate_structure(&root),
        "check-all" => check_all(&root),
        "new-project" => {
            let name = args
                .next()
                .ok_or_else(|| "usage: cargo xtask new-project <NNN_slug>".to_string())?;
            new_project(&root, &name)
        }
        _ => {
            print_usage();
            Err(format!("unknown command: {command}"))
        }
    }
}

fn print_usage() {
    eprintln!("usage:");
    eprintln!("  cargo xtask list");
    eprintln!("  cargo xtask check-project <id>");
    eprintln!("  cargo xtask validate-structure");
    eprintln!("  cargo xtask check-all");
    eprintln!("  cargo xtask new-project <NNN_slug>");
}

fn workspace_root() -> Result<PathBuf, String> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "xtask manifest has no parent".to_string())
}

fn list_projects(root: &Path) -> Result<(), String> {
    for project in read_projects(root)? {
        println!("{} {} ({})", project.id, project.title, project.package);
    }
    Ok(())
}

fn check_project(root: &Path, id: &str) -> Result<(), String> {
    let projects = read_projects(root)?;
    let project = projects
        .iter()
        .find(|project| project.id == id || project.package == id)
        .ok_or_else(|| format!("unknown project: {id}"))?;

    validate_project_files(root, project)?;
    run_command(root, "cargo", &["fmt", "--check"])?;
    run_command(
        root,
        "cargo",
        &[
            "clippy",
            "-p",
            &project.package,
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run_command(root, "cargo", &["test", "-p", &project.package])?;
    Ok(())
}

fn check_all(root: &Path) -> Result<(), String> {
    validate_structure(root)?;
    run_command(root, "cargo", &["fmt", "--check"])?;
    run_command(
        root,
        "cargo",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    )?;
    run_command(root, "cargo", &["test", "--workspace"])?;
    Ok(())
}

fn validate_structure(root: &Path) -> Result<(), String> {
    let projects = read_projects(root)?;
    for project in &projects {
        validate_project_files(root, project)?;
    }
    Ok(())
}

fn validate_project_files(root: &Path, project: &Project) -> Result<(), String> {
    let required = [
        "Cargo.toml",
        "README.md",
        "metadata.toml",
        "rubric.md",
        "hints.md",
        "src/lib.rs",
        "tests/basic.rs",
    ];

    for relative in required {
        let path = root.join(&project.dir).join(relative);
        if !path.exists() {
            return Err(format!("missing required file: {}", path.display()));
        }
    }

    Ok(())
}

fn new_project(root: &Path, name: &str) -> Result<(), String> {
    let (id, slug) = name
        .split_once('_')
        .ok_or_else(|| "project name must look like 031_project_name".to_string())?;
    if id.len() != 3 || !id.chars().all(|character| character.is_ascii_digit()) {
        return Err("project id must be three digits".to_string());
    }

    let package = format!("p{id}_{slug}");
    let dir = root.join("projects").join(name);
    if dir.exists() {
        return Err(format!("project already exists: {}", dir.display()));
    }

    fs::create_dir_all(dir.join("src")).map_err(|error| error.to_string())?;
    fs::create_dir_all(dir.join("tests")).map_err(|error| error.to_string())?;
    fs::write(
        dir.join("Cargo.toml"),
        format!(
            "[package]\nname = \"{package}\"\nversion = \"0.1.0\"\nedition = \"2021\"\npublish = false\n\n[dependencies]\n"
        ),
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        dir.join("src/lib.rs"),
        "pub fn placeholder() -> bool {\n    todo!(\"replace this placeholder with the project implementation\")\n}\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        dir.join("tests/basic.rs"),
        format!(
            "#[test]\nfn placeholder_passes() {{\n    assert!({package}::placeholder());\n}}\n"
        ),
    )
    .map_err(|error| error.to_string())?;

    copy_template(root, "project-readme.md", &dir.join("README.md"))?;
    copy_template(root, "metadata.toml", &dir.join("metadata.toml"))?;
    copy_template(root, "rubric.md", &dir.join("rubric.md"))?;
    copy_template(root, "hints.md", &dir.join("hints.md"))?;

    println!("created {}", dir.display());
    println!("next: update curriculum.toml and root Cargo.toml workspace members");
    Ok(())
}

fn copy_template(root: &Path, template: &str, destination: &Path) -> Result<(), String> {
    let source = root.join("templates").join(template);
    fs::copy(&source, destination)
        .map(|_| ())
        .map_err(|error| format!("copy {} failed: {error}", source.display()))
}

fn run_command(root: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    let status = Command::new(program)
        .args(args)
        .current_dir(root)
        .status()
        .map_err(|error| format!("failed to run {program}: {error}"))?;

    if status.success() {
        Ok(())
    } else {
        Err(format!("{program} {} failed", args.join(" ")))
    }
}

fn read_projects(root: &Path) -> Result<Vec<Project>, String> {
    let text = fs::read_to_string(root.join("curriculum.toml"))
        .map_err(|error| format!("read curriculum.toml failed: {error}"))?;
    let mut projects = Vec::new();
    let mut current = Project {
        id: String::new(),
        title: String::new(),
        package: String::new(),
        dir: String::new(),
    };
    let mut in_project = false;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line == "[[projects]]" {
            if in_project {
                push_project(&mut projects, &current)?;
                current = Project {
                    id: String::new(),
                    title: String::new(),
                    package: String::new(),
                    dir: String::new(),
                };
            }
            in_project = true;
            continue;
        }

        if !in_project {
            continue;
        }

        if let Some(value) = parse_string_field(line, "id") {
            current.id = value;
        } else if let Some(value) = parse_string_field(line, "title") {
            current.title = value;
        } else if let Some(value) = parse_string_field(line, "package") {
            current.package = value;
        } else if let Some(value) = parse_string_field(line, "dir") {
            current.dir = value;
        }
    }

    if in_project {
        push_project(&mut projects, &current)?;
    }

    Ok(projects)
}

fn push_project(projects: &mut Vec<Project>, project: &Project) -> Result<(), String> {
    if project.id.is_empty()
        || project.title.is_empty()
        || project.package.is_empty()
        || project.dir.is_empty()
    {
        return Err("curriculum.toml has an incomplete project entry".to_string());
    }
    projects.push(project.clone());
    Ok(())
}

fn parse_string_field(line: &str, key: &str) -> Option<String> {
    let prefix = format!("{key} = ");
    let value = line.strip_prefix(&prefix)?;
    Some(value.trim_matches('"').to_string())
}
