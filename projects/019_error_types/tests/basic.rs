use p019_error_types::{register_user, RegistrationError};

#[test]
fn registers_valid_users() {
    let user = register_user(" ada@example.com ", 36).expect("valid user");
    assert_eq!(user.email, "ada@example.com");
    assert_eq!(user.age, 36);
}

#[test]
fn rejects_invalid_users() {
    assert_eq!(register_user("", 20), Err(RegistrationError::EmptyEmail));
    assert_eq!(
        register_user("ada", 20),
        Err(RegistrationError::InvalidEmail)
    );
    assert_eq!(
        register_user("ada@example.com", 12),
        Err(RegistrationError::Underage)
    );
}
