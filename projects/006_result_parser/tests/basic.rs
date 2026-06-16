use p006_result_parser::{parse_port, ParsePortError};

#[test]
fn parses_valid_ports() {
    assert_eq!(parse_port("8080"), Ok(8080));
    assert_eq!(parse_port(" 443 "), Ok(443));
}

#[test]
fn reports_recoverable_errors() {
    assert_eq!(parse_port(""), Err(ParsePortError::Empty));
    assert_eq!(parse_port("abc"), Err(ParsePortError::NotNumber));
    assert_eq!(parse_port("70000"), Err(ParsePortError::OutOfRange));
}
