use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParsePortError {
    Empty,
    NotNumber,
    OutOfRange,
}

impl fmt::Display for ParsePortError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(formatter, "port is empty"),
            Self::NotNumber => write!(formatter, "port is not a number"),
            Self::OutOfRange => write!(formatter, "port is outside the u16 range"),
        }
    }
}

impl Error for ParsePortError {}

pub fn parse_port(input: &str) -> Result<u16, ParsePortError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParsePortError::Empty);
    }

    let parsed = trimmed
        .parse::<u32>()
        .map_err(|_| ParsePortError::NotNumber)?;

    u16::try_from(parsed).map_err(|_| ParsePortError::OutOfRange)
}
