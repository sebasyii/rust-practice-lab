use std::env;
use std::process::ExitCode;

use p013_mini_grep::search_file;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: mini-grep <query> <path> [--ignore-case]");
        return ExitCode::FAILURE;
    }

    let case_sensitive = !args.iter().any(|arg| arg == "--ignore-case");
    match search_file(&args[1], &args[0], case_sensitive) {
        Ok(lines) => {
            for line in lines {
                println!("{line}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
