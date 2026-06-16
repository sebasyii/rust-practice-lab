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

pub fn register_user(
    email: impl Into<String>,
    age: u8,
) -> Result<User, RegistrationError> {
    let email = email.into().trim().to_string();
    if email.is_empty() {
        return Err(RegistrationError::EmptyEmail);
    }
    if !looks_like_email(&email) {
        return Err(RegistrationError::InvalidEmail);
    }
    if age < 13 {
        return Err(RegistrationError::Underage);
    }

    Ok(User { email, age })
}

fn looks_like_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty() && domain.contains('.') && !domain.ends_with('.')
}
