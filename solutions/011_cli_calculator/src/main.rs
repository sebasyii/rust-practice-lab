use std::env;
use std::process::ExitCode;

use p011_cli_calculator::{calculate, parse_expression};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();

    match parse_expression(&arg_refs)
        .and_then(|(left, operator, right)| calculate(left, operator, right))
    {
        Ok(value) => {
            println!("{value}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
