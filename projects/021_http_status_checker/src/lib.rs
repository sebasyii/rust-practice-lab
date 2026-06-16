use reqwest::StatusCode;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusClass {
    Informational,
    Success,
    Redirection,
    ClientError,
    ServerError,
    Unknown,
}

pub fn classify_status(_status: StatusCode) -> StatusClass {
    todo!("classify the HTTP status code")
}

pub fn fetch_status(_url: &str) -> Result<StatusCode, reqwest::Error> {
    todo!("fetch a URL and return its status code")
}
