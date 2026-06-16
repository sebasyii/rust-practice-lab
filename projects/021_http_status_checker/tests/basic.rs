use p021_http_status_checker::{classify_status, StatusClass};
use reqwest::StatusCode;

#[test]
fn classifies_status_codes() {
    assert_eq!(classify_status(StatusCode::OK), StatusClass::Success);
    assert_eq!(classify_status(StatusCode::FOUND), StatusClass::Redirection);
    assert_eq!(
        classify_status(StatusCode::NOT_FOUND),
        StatusClass::ClientError
    );
    assert_eq!(
        classify_status(StatusCode::BAD_GATEWAY),
        StatusClass::ServerError
    );
}
