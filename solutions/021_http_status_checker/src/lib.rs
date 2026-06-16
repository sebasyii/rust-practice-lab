use reqwest::blocking::Client;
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

pub fn classify_status(status: StatusCode) -> StatusClass {
    match status.as_u16() {
        100..=199 => StatusClass::Informational,
        200..=299 => StatusClass::Success,
        300..=399 => StatusClass::Redirection,
        400..=499 => StatusClass::ClientError,
        500..=599 => StatusClass::ServerError,
        _ => StatusClass::Unknown,
    }
}

pub fn fetch_status(url: &str) -> Result<StatusCode, reqwest::Error> {
    let response = Client::new().get(url).send()?;
    Ok(response.status())
}
