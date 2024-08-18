use crate::regex::{
    PASSWORD_LOWERCASE, PASSWORD_NUMBER, PASSWORD_SPACES, PASSWORD_SPECIAL, PASSWORD_UPPERCASE,
    USERNAME_ALLOWED_CHARACTERS, USERNAME_UNDERSCORE_LIMIT, USERNAME_UNDERSCORE_PLACEMENT,
};
use validator::ValidationError;

pub fn validate_password(password: &str) -> Result<(), ValidationError> {
    if !PASSWORD_SPACES.is_match(password) {
        return Err(ValidationError::new("password-contains-spaces"));
    }

    if !PASSWORD_UPPERCASE.is_match(password) {
        return Err(ValidationError::new("password-uppercase-missing"));
    }

    if !PASSWORD_LOWERCASE.is_match(password) {
        return Err(ValidationError::new("password-lowercase-missing"));
    }

    if !PASSWORD_NUMBER.is_match(password) {
        return Err(ValidationError::new("password-number-missing"));
    }

    if !PASSWORD_SPECIAL.is_match(password) {
        return Err(ValidationError::new("password-special-missing"));
    }

    Ok(())
}

pub fn validate_username(username: &str) -> Result<(), ValidationError> {
    if !USERNAME_ALLOWED_CHARACTERS.is_match(username) {
        return Err(ValidationError::new("username-invalid-characters"));
    }

    if !USERNAME_UNDERSCORE_LIMIT.is_match(username) {
        return Err(ValidationError::new("username-underscore-limit"));
    }

    if !USERNAME_UNDERSCORE_PLACEMENT.is_match(username) {
        return Err(ValidationError::new("username-underscore-placement"));
    }

    Ok(())
}

pub fn validate_email(email: &str) -> Result<(), ValidationError> {
    if !mailchecker::is_valid(email) {
        return Err(ValidationError::new("email-invalid"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    // use super::*;

    use crate::db::models::user::PrivateCreateUser;
    use validator::{Validate, ValidationErrors};

    #[test]
    fn test_valid_user_creation() {
        let valid_user = PrivateCreateUser {
            email: "user@example.com".to_string(),
            username: "valid_user123".to_string(),
            partybux: 0,
            tier: 0,
            email_verified: false,
            email_code_enabled: false,
            key_used: "".to_string(),
            password: "ValidP@ssw0rd".to_string(),
        };

        assert!(valid_user.validate().is_ok());
    }

    #[test]
    fn test_invalid_username() {
        let invalid_user = PrivateCreateUser {
            email: "user@example.com".to_string(),
            username: "invalid user".to_string(), // Contains a space
            partybux: 0,
            tier: 0,
            email_verified: false,
            email_code_enabled: false,
            key_used: "".to_string(),
            password: "ValidP@ssw0rd".to_string(),
        };

        let result = invalid_user.validate();

        assert!(result.is_err());
        assert!(ValidationErrors::has_error(&result, "username"));
    }

    #[test]
    fn test_invalid_password() {
        let invalid_user = PrivateCreateUser {
            email: "user@example.com".to_string(),
            username: "valid_user123".to_string(),
            partybux: 0,
            tier: 0,
            email_verified: false,
            email_code_enabled: false,
            key_used: "".to_string(),
            password: "weakpassword".to_string(), // Doesn't meet complexity requirements
        };

        let result = invalid_user.validate();

        assert!(result.is_err());
        assert!(ValidationErrors::has_error(&result, "password"));
    }

    #[test]
    fn test_invalid_email() {
        let invalid_user = PrivateCreateUser {
            email: "invalid-email".to_string(), // Invalid email format
            username: "valid_user123".to_string(),
            partybux: 0,
            tier: 0,
            email_verified: false,
            email_code_enabled: false,
            key_used: "".to_string(),
            password: "ValidP@ssw0rd".to_string(),
        };

        let result = invalid_user.validate();

        assert!(result.is_err());
        assert!(ValidationErrors::has_error(&result, "email"));
    }
}
