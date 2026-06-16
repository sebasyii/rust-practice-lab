use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub email: String,
    pub age: u8,
}

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RegistrationError {
    #[error("email must not be empty")]
    EmptyEmail,
    #[error("email is not valid")]
    InvalidEmail,
    #[error("user must be at least 13")]
    Underage,
}

pub fn register_user(_email: impl Into<String>, _age: u8) -> Result<User, RegistrationError> {
    todo!("validate and register a user")
}
