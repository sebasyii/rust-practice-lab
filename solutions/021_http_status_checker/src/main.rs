use std::env;
use std::process::ExitCode;

use p021_http_status_checker::{classify_status, fetch_status};

fn main() -> ExitCode {
    let Some(url) = env::args().nth(1) else {
        eprintln!("usage: http-status-checker <url>");
        return ExitCode::FAILURE;
    };

    match fetch_status(&url) {
        Ok(status) => {
            println!("{} {:?}", status.as_u16(), classify_status(status));
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
