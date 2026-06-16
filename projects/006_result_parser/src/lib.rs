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
        write!(formatter, "{self:?}")
    }
}

impl Error for ParsePortError {}

pub fn parse_port(_input: &str) -> Result<u16, ParsePortError> {
    todo!("parse a u16 port from text")
}
